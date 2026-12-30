use async_trait::async_trait;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use super::{db, invalid_row};
use crate::application::ports::conviction_repository::{
    ConvictionListing, ConvictionRepository, RepositoryError,
};
use crate::domain::actor::ActorUid;
use crate::domain::candidate::CandidateId;
use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, FicheRef, WikidataId};
use crate::domain::conviction::{Conviction, ConvictionId, DraftVersion, PublishedVersion};
use crate::domain::conviction_record::{ConvictionRecord, OfficialSource, SourceKind};
use crate::domain::conviction_trace::ConvictionTrace;

const DRAFT: &str = "draft";
const PUBLISHED: &str = "published";

/// Toutes les fiches existantes : députés de la 17e législature, membres d'un
/// Gouvernement et candidatures.
macro_rules! fiche_directory {
    () => {
        "SELECT 'deputy' AS kind, a.uid AS id, a.first_name || ' ' || a.last_name AS name
         FROM actors a
         WHERE EXISTS (SELECT 1 FROM deputy_mandates m
                       WHERE m.actor_uid = a.uid AND m.legislature = 17)
         UNION ALL
         SELECT 'government_member', a.uid, a.first_name || ' ' || a.last_name
         FROM actors a
         WHERE EXISTS (SELECT 1 FROM government_memberships g WHERE g.actor_uid = a.uid)
         UNION ALL
         SELECT 'candidate', id, display_name FROM presidential_candidates"
    };
}

/// La fiche `f` est désignée par l'acteur et la candidature de `d`, député lié à
/// la candidature compris.
macro_rules! fiche_is_designated {
    () => {
        "(f.kind = 'candidate' AND f.id = d.candidate_id)
         OR (f.kind <> 'candidate'
             AND (f.id = d.actor_uid
                  OR f.id IN (SELECT p.deputy_uid FROM presidential_candidates p
                              WHERE p.id = d.candidate_id)))"
    };
}

pub struct PgConvictionRepository {
    pool: PgPool,
}

impl PgConvictionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Sans filtre, le registre entier. Les fiches de chaque version ne sont
    /// lues que sur demande.
    async fn read(
        &self,
        id: Option<ConvictionId>,
        decided_on: Option<NaiveDate>,
        with_fiches: bool,
    ) -> Result<Vec<ConvictionListing>, RepositoryError> {
        let rows = sqlx::query_as::<_, VersionRow>(concat!(
            "WITH directory AS (",
            fiche_directory!(),
            ")
             SELECT c.id, c.last_revision, c.reminder_on, c.first_published_on, c.verified_on,
                    c.reviewed_by, d.status, d.actor_uid, d.candidate_id, d.wikidata_id, d.court,
                    d.decided_on, d.offences, d.sentence, d.sources::TEXT AS sources,
                    d.entered_by, d.revision,
                    CASE WHEN $3 THEN
                        (SELECT jsonb_agg(jsonb_build_object(
                                    'kind', f.kind, 'id', f.id, 'name', f.name))::TEXT
                         FROM directory f
                         WHERE ",
            fiche_is_designated!(),
            ")
                    END AS fiches
             FROM convictions c
             JOIN conviction_versions d ON d.conviction_id = c.id
             WHERE ($1::BIGINT IS NULL OR c.id = $1)
               AND ($2::DATE IS NULL OR c.id IN
                        (SELECT conviction_id FROM conviction_versions WHERE decided_on = $2))
             ORDER BY c.id, d.status"
        ))
        .bind(id.map(|id| id.0))
        .bind(decided_on)
        .bind(with_fiches)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        rows.chunk_by(|a, b| a.id == b.id).map(listing).collect()
    }

    /// `sql` écrit une date (`$2`) sur l'entrée publiée `$1`.
    async fn write_published_date(
        &self,
        sql: &'static str,
        id: ConvictionId,
        date: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        let updated = sqlx::query(sql)
            .bind(id.0)
            .bind(date)
            .execute(&self.pool)
            .await
            .map_err(db)?;
        if updated.rows_affected() == 0 {
            return Err(RepositoryError::Database(
                "conviction not found".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct VersionRow {
    id: i64,
    last_revision: i32,
    reminder_on: Option<NaiveDate>,
    first_published_on: Option<NaiveDate>,
    verified_on: Option<NaiveDate>,
    reviewed_by: Option<String>,
    status: String,
    actor_uid: Option<String>,
    candidate_id: Option<String>,
    wikidata_id: String,
    court: String,
    decided_on: NaiveDate,
    offences: Vec<String>,
    sentence: String,
    sources: String,
    entered_by: String,
    revision: i32,
    fiches: Option<String>,
}

impl VersionRow {
    fn person(&self) -> Result<ConvictedPerson, RepositoryError> {
        let actor = self
            .actor_uid
            .clone()
            .map(ActorUid::new)
            .transpose()
            .map_err(invalid_row)?;
        let candidate = self
            .candidate_id
            .clone()
            .map(CandidateId::new)
            .transpose()
            .map_err(invalid_row)?;
        let wikidata = WikidataId::parse(&self.wikidata_id).map_err(invalid_row)?;
        ConvictedPerson::new(actor, candidate, wikidata).map_err(invalid_row)
    }

    fn record(&self) -> Result<ConvictionRecord, RepositoryError> {
        let sources = serde_json::from_str::<Vec<SourceForm>>(&self.sources)
            .map_err(invalid_row)?
            .into_iter()
            .map(|form| {
                SourceKind::parse(&form.kind)
                    .and_then(|kind| OfficialSource::new(kind, form.url))
                    .map_err(invalid_row)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ConvictionRecord::restore(
            self.court.clone(),
            self.decided_on,
            self.offences.clone(),
            self.sentence.clone(),
            sources,
        ))
    }
}

/// Une entrée à partir de ses lignes de version ; ses fiches sont celles de la
/// version publiée, à défaut du brouillon.
fn listing(rows: &[VersionRow]) -> Result<ConvictionListing, RepositoryError> {
    let entry = &rows[0];
    let published_row = rows.iter().find(|row| row.status == PUBLISHED);
    let draft_row = rows.iter().find(|row| row.status == DRAFT);

    let published = published_row
        .map(|row| {
            Ok::<_, RepositoryError>(PublishedVersion {
                person: row.person()?,
                record: row.record()?,
                entered_by: row.entered_by.clone(),
                reviewed_by: row
                    .reviewed_by
                    .clone()
                    .ok_or_else(|| invalid_row("published entry without reviewer"))?,
                first_published_on: row
                    .first_published_on
                    .ok_or_else(|| invalid_row("published entry without publication date"))?,
                verified_on: row
                    .verified_on
                    .ok_or_else(|| invalid_row("published entry without verification date"))?,
            })
        })
        .transpose()?;
    let draft = draft_row
        .map(|row| {
            Ok::<_, RepositoryError>(DraftVersion {
                person: row.person()?,
                record: row.record()?,
                entered_by: row.entered_by.clone(),
                revision: u32::try_from(row.revision).map_err(invalid_row)?,
            })
        })
        .transpose()?;
    let fiches = match published_row
        .or(draft_row)
        .and_then(|row| row.fiches.as_deref())
    {
        Some(json) => serde_json::from_str::<Vec<FicheRow>>(json)
            .map_err(invalid_row)?
            .into_iter()
            .map(FicheRow::read)
            .collect::<Result<_, _>>()?,
        None => Vec::new(),
    };

    Ok(ConvictionListing {
        conviction: Conviction::restore(
            ConvictionId(entry.id),
            published,
            draft,
            entry.reminder_on,
            u32::try_from(entry.last_revision).map_err(invalid_row)?,
        ),
        fiches,
    })
}

#[derive(Serialize, Deserialize)]
struct SourceForm {
    kind: String,
    url: String,
}

/// Fiche lue en ligne SQL ou dans le JSON de la liste.
#[derive(sqlx::FromRow, Deserialize)]
struct FicheRow {
    kind: String,
    id: String,
    name: String,
}

impl FicheRow {
    fn read(self) -> Result<Fiche, RepositoryError> {
        let kind = [
            FicheKind::Deputy,
            FicheKind::GovernmentMember,
            FicheKind::Candidate,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == self.kind)
        .ok_or_else(|| invalid_row("unknown fiche kind"))?;
        Ok(Fiche {
            kind,
            id: self.id,
            name: self.name,
        })
    }
}

async fn insert_versions(
    connection: &mut PgConnection,
    conviction: &Conviction,
) -> Result<(), RepositoryError> {
    if let Some(version) = conviction.published() {
        insert_version(
            connection,
            conviction.id(),
            PUBLISHED,
            &version.person,
            &version.record,
            &version.entered_by,
            conviction.last_revision(),
        )
        .await?;
    }
    if let Some(version) = conviction.draft_version() {
        insert_version(
            connection,
            conviction.id(),
            DRAFT,
            &version.person,
            &version.record,
            &version.entered_by,
            version.revision,
        )
        .await?;
    }
    Ok(())
}

async fn insert_version(
    connection: &mut PgConnection,
    id: ConvictionId,
    status: &str,
    person: &ConvictedPerson,
    record: &ConvictionRecord,
    entered_by: &str,
    revision: u32,
) -> Result<(), RepositoryError> {
    let sources: Vec<SourceForm> = record
        .sources()
        .iter()
        .map(|source| SourceForm {
            kind: source.kind().as_str().to_string(),
            url: source.url().to_string(),
        })
        .collect();
    sqlx::query(
        "INSERT INTO conviction_versions
             (conviction_id, status, actor_uid, candidate_id, wikidata_id, court, decided_on,
              offences, sentence, sources, entered_by, revision)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::JSONB, $11, $12)",
    )
    .bind(id.0)
    .bind(status)
    .bind(person.actor().map(ActorUid::as_str))
    .bind(person.candidate().map(CandidateId::as_str))
    .bind(person.wikidata().as_str())
    .bind(record.court())
    .bind(record.decided_on())
    .bind(record.offences())
    .bind(record.sentence())
    .bind(serde_json::to_string(&sources).map_err(invalid_row)?)
    .bind(entered_by)
    .bind(i32::try_from(revision).map_err(invalid_row)?)
    .execute(connection)
    .await
    .map_err(db)?;
    Ok(())
}

#[async_trait]
impl ConvictionRepository for PgConvictionRepository {
    async fn next_id(&self) -> Result<ConvictionId, RepositoryError> {
        sqlx::query_scalar("SELECT nextval('conviction_id_seq')")
            .fetch_one(&self.pool)
            .await
            .map(ConvictionId)
            .map_err(db)
    }

    async fn add(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        let published = conviction.published();
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query(
            "INSERT INTO convictions
                 (id, last_revision, reminder_on, first_published_on, verified_on, reviewed_by)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(conviction.id().0)
        .bind(i32::try_from(conviction.last_revision()).map_err(invalid_row)?)
        .bind(conviction.reminder_on())
        .bind(published.map(|version| version.first_published_on))
        .bind(published.map(|version| version.verified_on))
        .bind(published.map(|version| version.reviewed_by.as_str()))
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        insert_versions(&mut tx, conviction).await?;
        tx.commit().await.map_err(db)
    }

    async fn load(&self, id: ConvictionId) -> Result<Option<Conviction>, RepositoryError> {
        let found = self.read(Some(id), None, false).await?;
        Ok(found.into_iter().next().map(|entry| entry.conviction))
    }

    async fn save(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        let published = conviction.published();
        let mut tx = self.pool.begin().await.map_err(db)?;
        // Une entrée publiée ne reçoit ici qu'une correction : la version publiée et ses dates
        // lues avant la publication d'une autre correction ne sont jamais réécrites.
        if published.is_some() {
            let corrected = sqlx::query(
                "UPDATE convictions SET last_revision = $2
                 WHERE id = $1 AND first_published_on IS NOT NULL AND last_revision < $2",
            )
            .bind(conviction.id().0)
            .bind(i32::try_from(conviction.last_revision()).map_err(invalid_row)?)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
            if corrected.rows_affected() > 0 {
                sqlx::query(
                    "DELETE FROM conviction_versions WHERE conviction_id = $1 AND status = $2",
                )
                .bind(conviction.id().0)
                .bind(DRAFT)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                if let Some(version) = conviction.draft_version() {
                    insert_version(
                        &mut tx,
                        conviction.id(),
                        DRAFT,
                        &version.person,
                        &version.record,
                        &version.entered_by,
                        version.revision,
                    )
                    .await?;
                }
                return tx.commit().await.map_err(db);
            }
        }
        // La mise à jour verrouille l'entrée : un second enregistrement de la même révision
        // est refusé, hors première publication. Une entrée publiée n'est plus touchée.
        let updated = sqlx::query(
            "UPDATE convictions
                SET last_revision = $2, reminder_on = $3, first_published_on = $4,
                    verified_on = $5, reviewed_by = $6
              WHERE id = $1 AND first_published_on IS NULL
                AND (last_revision < $2
                     OR (last_revision = $2 AND $4::DATE IS NOT NULL))",
        )
        .bind(conviction.id().0)
        .bind(i32::try_from(conviction.last_revision()).map_err(invalid_row)?)
        .bind(conviction.reminder_on())
        .bind(published.map(|version| version.first_published_on))
        .bind(published.map(|version| version.verified_on))
        .bind(published.map(|version| version.reviewed_by.as_str()))
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        if updated.rows_affected() == 0 {
            return Err(RepositoryError::Database(
                "conviction not found or already revised".to_string(),
            ));
        }
        sqlx::query("DELETE FROM conviction_versions WHERE conviction_id = $1")
            .bind(conviction.id().0)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        insert_versions(&mut tx, conviction).await?;
        tx.commit().await.map_err(db)
    }

    async fn erase_draft(&self, id: ConvictionId) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM convictions WHERE id = $1 AND first_published_on IS NULL")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(db)?;
        Ok(())
    }

    async fn erase_correction(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        let erased = sqlx::query(
            "DELETE FROM conviction_versions v USING convictions c
             WHERE c.id = v.conviction_id AND c.id = $1 AND c.last_revision = $2
               AND c.first_published_on IS NOT NULL AND v.status = $3",
        )
        .bind(conviction.id().0)
        .bind(i32::try_from(conviction.last_revision()).map_err(invalid_row)?)
        .bind(DRAFT)
        .execute(&self.pool)
        .await
        .map_err(db)?;
        if erased.rows_affected() == 0 {
            return Err(RepositoryError::Database(
                "conviction not found or already revised".to_string(),
            ));
        }
        Ok(())
    }

    async fn publish_correction(
        &self,
        conviction: &Conviction,
        trace: &ConvictionTrace,
    ) -> Result<(), RepositoryError> {
        let (&ConvictionTrace::Corrected { on }, Some(version)) = (trace, conviction.published())
        else {
            return Err(RepositoryError::Database("not a correction".to_string()));
        };
        let mut tx = self.pool.begin().await.map_err(db)?;
        // La mise à jour verrouille l'entrée. La date de rappel n'est pas réécrite : elle
        // change sans révision.
        let updated = sqlx::query(
            "UPDATE convictions SET verified_on = $3, reviewed_by = $4
             WHERE id = $1 AND last_revision = $2 AND first_published_on IS NOT NULL",
        )
        .bind(conviction.id().0)
        .bind(i32::try_from(conviction.last_revision()).map_err(invalid_row)?)
        .bind(version.verified_on)
        .bind(version.reviewed_by.as_str())
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        // Sans correction en attente, elle est déjà publiée : pas de seconde trace.
        let replaced: Vec<String> = sqlx::query_scalar(
            "DELETE FROM conviction_versions WHERE conviction_id = $1 RETURNING status",
        )
        .bind(conviction.id().0)
        .fetch_all(&mut *tx)
        .await
        .map_err(db)?;
        if updated.rows_affected() == 0 || !replaced.iter().any(|status| status == DRAFT) {
            return Err(RepositoryError::Database(
                "conviction not found or correction no longer pending".to_string(),
            ));
        }
        insert_versions(&mut tx, conviction).await?;
        sqlx::query("INSERT INTO conviction_traces (kind, recorded_on) VALUES ('corrected', $1)")
            .bind(on)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)
    }

    async fn record_verification(
        &self,
        id: ConvictionId,
        verified_on: NaiveDate,
    ) -> Result<(), RepositoryError> {
        self.write_published_date(
            "UPDATE convictions SET verified_on = $2
             WHERE id = $1 AND first_published_on IS NOT NULL",
            id,
            Some(verified_on),
        )
        .await
    }

    async fn record_reminder(
        &self,
        id: ConvictionId,
        reminder_on: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        self.write_published_date(
            "UPDATE convictions SET reminder_on = $2
             WHERE id = $1 AND first_published_on IS NOT NULL",
            id,
            reminder_on,
        )
        .await
    }

    async fn withdraw(
        &self,
        id: ConvictionId,
        trace: &ConvictionTrace,
    ) -> Result<(), RepositoryError> {
        let ConvictionTrace::Withdrawn { reason, on } = *trace else {
            return Err(RepositoryError::Database(
                "not a withdrawal trace".to_string(),
            ));
        };
        let mut tx = self.pool.begin().await.map_err(db)?;
        // Les versions partent en cascade. La suppression verrouille l'entrée : un second
        // retrait concurrent ne trouve plus rien et n'écrit pas de trace.
        let deleted = sqlx::query("DELETE FROM convictions WHERE id = $1")
            .bind(id.0)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        if deleted.rows_affected() == 0 {
            return Err(RepositoryError::Database(
                "conviction not found".to_string(),
            ));
        }
        sqlx::query(
            "INSERT INTO conviction_traces (kind, reason, recorded_on)
             VALUES ('withdrawn', $1, $2)",
        )
        .bind(reason.as_str())
        .bind(on)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)
    }

    async fn decided_on(&self, date: NaiveDate) -> Result<Vec<Conviction>, RepositoryError> {
        let found = self.read(None, Some(date), false).await?;
        Ok(found.into_iter().map(|entry| entry.conviction).collect())
    }

    async fn fiches_of(&self, person: &ConvictedPerson) -> Result<Vec<Fiche>, RepositoryError> {
        // Les entrées publiées de la même personne ajoutent leurs fiches.
        let rows = sqlx::query_as::<_, FicheRow>(concat!(
            "WITH directory AS (",
            fiche_directory!(),
            "), designated AS (
                 SELECT $1::TEXT AS actor_uid, $2::TEXT AS candidate_id
                 UNION ALL
                 SELECT actor_uid, candidate_id FROM conviction_versions
                 WHERE status = 'published'
                   AND (wikidata_id = $3 OR actor_uid = $1 OR candidate_id = $2)
             )
             SELECT f.kind, f.id, f.name FROM directory f
             WHERE EXISTS (SELECT 1 FROM designated d WHERE ",
            fiche_is_designated!(),
            ")"
        ))
        .bind(person.actor().map(ActorUid::as_str))
        .bind(person.candidate().map(CandidateId::as_str))
        .bind(person.wikidata().as_str())
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        rows.into_iter().map(FicheRow::read).collect()
    }

    async fn linked_deputy(
        &self,
        candidate: &CandidateId,
    ) -> Result<Option<Fiche>, RepositoryError> {
        sqlx::query_as::<_, FicheRow>(concat!(
            "WITH directory AS (",
            fiche_directory!(),
            ")
             SELECT f.kind, f.id, f.name FROM directory f
             JOIN presidential_candidates p ON p.deputy_uid = f.id
             WHERE p.id = $1 AND f.kind = 'deputy'"
        ))
        .bind(candidate.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(db)?
        .map(FicheRow::read)
        .transpose()
    }

    async fn list(&self) -> Result<Vec<ConvictionListing>, RepositoryError> {
        self.read(None, None, true).await
    }

    async fn published_for(&self, fiche: &FicheRef) -> Result<Vec<Conviction>, RepositoryError> {
        let (actor, candidate) = match fiche {
            FicheRef::Actor(uid) => (Some(uid.as_str()), None),
            FicheRef::Candidate(id) => (None, Some(id.as_str())),
        };
        // `identities` : personnes que désigne la fiche ou une fiche liée ; toutes leurs
        // entrées publiées sortent. La correction en attente n'est jamais lue.
        let rows = sqlx::query_as::<_, VersionRow>(concat!(
            "WITH directory AS (",
            fiche_directory!(),
            "), identities AS (
                 SELECT v.wikidata_id FROM conviction_versions v
                 WHERE v.status = 'published'
                   AND EXISTS (SELECT 1 FROM directory f
                               WHERE (f.kind = 'candidate' AND f.id = $2)
                                  OR (f.kind <> 'candidate' AND f.id = $1))
                   AND (v.actor_uid = $1
                        OR v.candidate_id = $2
                        OR v.actor_uid IN (SELECT p.deputy_uid FROM presidential_candidates p
                                           WHERE p.id = $2)
                        OR v.candidate_id IN (SELECT p.id FROM presidential_candidates p
                                              WHERE p.deputy_uid = $1))
             )
             SELECT c.id, c.last_revision, c.reminder_on, c.first_published_on, c.verified_on,
                    c.reviewed_by, d.status, d.actor_uid, d.candidate_id, d.wikidata_id, d.court,
                    d.decided_on, d.offences, d.sentence, d.sources::TEXT AS sources,
                    d.entered_by, d.revision, NULL::TEXT AS fiches
             FROM convictions c
             JOIN conviction_versions d ON d.conviction_id = c.id
             WHERE d.status = 'published'
               AND d.wikidata_id IN (SELECT wikidata_id FROM identities)
             ORDER BY c.id"
        ))
        .bind(actor)
        .bind(candidate)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        rows.chunk_by(|a, b| a.id == b.id)
            .map(|rows| listing(rows).map(|entry| entry.conviction))
            .collect()
    }
}
