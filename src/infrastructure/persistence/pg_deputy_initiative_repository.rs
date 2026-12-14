use async_trait::async_trait;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

use super::{db, invalid_row};
use crate::application::ports::deputy_initiative_repository::{
    AmendmentAuthorView, DeputyAmendment, DeputyDossier, DeputyExplanation,
    DeputyInitiativeRepository, InitiativePage, InitiativePageRequest, RepositoryError,
};
use crate::domain::actor::{ActorUid, GroupUid};
use crate::domain::amendment::{GroupOrigin, SignatoryRole};
use crate::domain::deputy::PublishedGroup;
use crate::domain::sitting_record::{SittingRecordUid, SpeechAnchor};

pub struct PgDeputyInitiativeRepository {
    pool: PgPool,
}

impl PgDeputyInitiativeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Un groupe inconnu vaut `Unpublished` : rien n'est deviné.
fn group(row: &PgRow, uid: &str, label: &str) -> Result<PublishedGroup, RepositoryError> {
    match row.get::<Option<String>, _>(uid) {
        Some(raw) => Ok(PublishedGroup::Known {
            uid: GroupUid::new(raw).map_err(invalid_row)?,
            label: row.get(label),
        }),
        None => Ok(PublishedGroup::Unpublished),
    }
}

fn origin(raw: &str) -> Result<GroupOrigin, RepositoryError> {
    match raw {
        "published" => Ok(GroupOrigin::Published),
        "resolved_at_deposit" => Ok(GroupOrigin::ResolvedAtDeposit),
        "unknown" => Ok(GroupOrigin::Unknown),
        other => Err(invalid_row(format!("group origin {other}"))),
    }
}

fn role(raw: &str) -> Result<SignatoryRole, RepositoryError> {
    match raw {
        "author" => Ok(SignatoryRole::Author),
        "cosignatory" => Ok(SignatoryRole::Cosignatory),
        other => Err(invalid_row(format!("signatory role {other}"))),
    }
}

#[async_trait]
impl DeputyInitiativeRepository for PgDeputyInitiativeRepository {
    async fn dossiers_of(
        &self,
        uid: &ActorUid,
        page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyDossier>, RepositoryError> {
        let offset = (page.page() - 1) * page.per_page();
        let rows = sqlx::query(
            "SELECT d.uid, d.title, d.deposit_date, i.group_uid,
                    COALESCE(g.label, i.group_label) AS group_label,
                    i.reference_date, i.official_url
             FROM legislative_dossiers d
             JOIN LATERAL (
                 SELECT group_uid, group_label, reference_date, official_url
                 FROM dossier_initiators
                 WHERE dossier_uid = d.uid AND actor_uid = $1
                 ORDER BY id LIMIT 1) i ON TRUE
             LEFT JOIN parliamentary_groups g ON g.uid = i.group_uid
             WHERE d.legislature = $2
             ORDER BY d.deposit_date DESC NULLS LAST, d.uid
             LIMIT $3 OFFSET $4",
        )
        .bind(uid.as_str())
        .bind(page.legislature() as i16)
        .bind(page.per_page())
        .bind(offset)
        .persistent(false)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let items = rows
            .iter()
            .map(|row| {
                Ok(DeputyDossier {
                    dossier_uid: row.get("uid"),
                    title: row.get("title"),
                    deposited_on: row.get("deposit_date"),
                    group: group(row, "group_uid", "group_label")?,
                    reference_date: row.get("reference_date"),
                    official_url: row.get("official_url"),
                })
            })
            .collect::<Result<Vec<_>, RepositoryError>>()?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM legislative_dossiers d
             WHERE d.legislature = $2
               AND EXISTS (SELECT 1 FROM dossier_initiators i
                           WHERE i.dossier_uid = d.uid AND i.actor_uid = $1)",
        )
        .bind(uid.as_str())
        .bind(page.legislature() as i16)
        .persistent(false)
        .fetch_one(&self.pool)
        .await
        .map_err(db)?;

        Ok(InitiativePage { items, total })
    }

    async fn amendments_of(
        &self,
        uid: &ActorUid,
        page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyAmendment>, RepositoryError> {
        let offset = (page.page() - 1) * page.per_page();
        let rows = sqlx::query(
            "SELECT a.uid, a.number, a.deposited_on, a.target_title, a.fate_label,
                    s.role, s.group_uid, g.label AS group_label, s.group_origin,
                    au.uid AS author_uid, au.first_name, au.last_name,
                    a.author_group_uid, ag.label AS author_group_label
             FROM amendment_signatories s
             JOIN amendments a ON a.uid = s.amendment_uid
             LEFT JOIN parliamentary_groups g ON g.uid = s.group_uid
             LEFT JOIN actors au ON au.uid = a.author_actor_uid AND s.role = 'cosignatory'
             LEFT JOIN parliamentary_groups ag ON ag.uid = a.author_group_uid
             WHERE s.actor_uid = $1 AND a.legislature = $2
             ORDER BY a.deposited_on DESC NULLS LAST, a.uid
             LIMIT $3 OFFSET $4",
        )
        .bind(uid.as_str())
        .bind(page.legislature() as i16)
        .bind(page.per_page())
        .bind(offset)
        .persistent(false)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let items = rows
            .iter()
            .map(|row| {
                let author = match row.get::<Option<String>, _>("author_uid") {
                    Some(author_uid) => Some(AmendmentAuthorView {
                        uid: author_uid,
                        name: format!(
                            "{} {}",
                            row.get::<String, _>("first_name"),
                            row.get::<String, _>("last_name")
                        ),
                        group: group(row, "author_group_uid", "author_group_label")?,
                    }),
                    None => None,
                };
                Ok(DeputyAmendment {
                    amendment_uid: row.get("uid"),
                    number: row.get("number"),
                    deposited_on: row.get("deposited_on"),
                    role: role(&row.get::<String, _>("role"))?,
                    target_title: row.get("target_title"),
                    fate_label: row.get("fate_label"),
                    deputy_group: group(row, "group_uid", "group_label")?,
                    deputy_group_origin: origin(&row.get::<String, _>("group_origin"))?,
                    author,
                })
            })
            .collect::<Result<Vec<_>, RepositoryError>>()?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM amendment_signatories s
             JOIN amendments a ON a.uid = s.amendment_uid
             WHERE s.actor_uid = $1 AND a.legislature = $2",
        )
        .bind(uid.as_str())
        .bind(page.legislature() as i16)
        .persistent(false)
        .fetch_one(&self.pool)
        .await
        .map_err(db)?;

        Ok(InitiativePage { items, total })
    }

    async fn explanations_of(
        &self,
        uid: &ActorUid,
        page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyExplanation>, RepositoryError> {
        let offset = (page.page() - 1) * page.per_page();
        let rows = sqlx::query(
            "SELECT e.sitting_record_uid, r.sitting_date, e.scrutin_uid, sc.number AS scrutin_number,
                    e.heading, e.text, e.group_uid, g.label AS group_label, e.group_basis, e.anchor
             FROM vote_explanations e
             JOIN sitting_records r ON r.uid = e.sitting_record_uid
             LEFT JOIN scrutins sc ON sc.uid = e.scrutin_uid
             LEFT JOIN parliamentary_groups g ON g.uid = e.group_uid
             WHERE e.speaker_uid = $1
             ORDER BY r.sitting_date DESC, e.sitting_record_uid, e.scrutin_uid, e.rank
             LIMIT $2 OFFSET $3",
        )
        .bind(uid.as_str())
        .bind(page.per_page())
        .bind(offset)
        .persistent(false)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let items = rows
            .iter()
            .map(|row| {
                let raw_record: String = row.get("sitting_record_uid");
                let record = SittingRecordUid::new(raw_record.clone()).map_err(invalid_row)?;
                let anchor = SpeechAnchor::new(row.get("anchor")).map_err(invalid_row)?;
                Ok(DeputyExplanation {
                    official_url: record.official_url(Some(&anchor)),
                    sitting_record_uid: raw_record,
                    sitting_date: row.get("sitting_date"),
                    scrutin_uid: row.get("scrutin_uid"),
                    scrutin_number: row.get("scrutin_number"),
                    heading: row.get("heading"),
                    text: row.get("text"),
                    group: group(row, "group_uid", "group_label")?,
                    group_basis: row.get("group_basis"),
                })
            })
            .collect::<Result<Vec<_>, RepositoryError>>()?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM vote_explanations e
             JOIN sitting_records r ON r.uid = e.sitting_record_uid
             WHERE e.speaker_uid = $1",
        )
        .bind(uid.as_str())
        .persistent(false)
        .fetch_one(&self.pool)
        .await
        .map_err(db)?;

        Ok(InitiativePage { items, total })
    }
}
