use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::{db, invalid_row};
use crate::application::ports::interest_declaration_repository::{
    InterestDeclarationRepository, RepositoryError,
};
use crate::domain::actor::ActorUid;
use crate::domain::declaration_listing::{DeclarantCapacity, DeclarationKind, DocumentName};
use crate::domain::interest_declaration::{
    DeclarantRecord, DeclarationState, DeclaredEntry, DeclaredSection, Holding,
    InterestDeclaration, Remuneration, SectionContent, SectionKind, StoredDeclaration,
    YearlyAmount,
};

const PUBLISHED: &str = "published";
const NOTHING_PUBLISHED: &str = "nothing_published";
const NOT_CARRIED: &str = "not_carried";

pub struct PgInterestDeclarationRepository {
    pool: PgPool,
}

impl PgInterestDeclarationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Sans personne, l'instantane entier.
    async fn load(&self, uid: Option<&str>) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        let rows = sqlx::query_as::<_, DeclarationRow>(
            "SELECT actor_uid, capacity, state, document_name, kind, deposited_on,
                    published_on, page_path, pending_since, read_at, sections::TEXT AS sections
             FROM interest_declarations
             WHERE $1::TEXT IS NULL OR actor_uid = $1
             ORDER BY actor_uid, capacity",
        )
        .bind(uid)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        Ok(rows.into_iter().filter_map(DeclarationRow::read).collect())
    }
}

#[derive(sqlx::FromRow)]
struct DeclarationRow {
    actor_uid: String,
    capacity: String,
    state: String,
    document_name: Option<String>,
    kind: Option<String>,
    deposited_on: Option<NaiveDate>,
    published_on: Option<NaiveDate>,
    page_path: Option<String>,
    pending_since: Option<NaiveDate>,
    read_at: Option<DateTime<Utc>>,
    sections: Option<String>,
}

impl DeclarationRow {
    /// Une ligne illisible est ecartee et journalisee par son seul
    /// identifiant : son contenu n'atteint aucun journal (RM-07).
    fn read(self) -> Option<DeclarantRecord> {
        let actor_uid = self.actor_uid.clone();
        let record = self.into_record();
        if record.is_none() {
            tracing::warn!("Skipping an unreadable stored interest declaration of {actor_uid}");
        }
        record
    }

    fn into_record(self) -> Option<DeclarantRecord> {
        let pending_since = self.pending_since;
        let state = match self.state.as_str() {
            PUBLISHED => DeclarationState::Published {
                declaration: InterestDeclaration::restore(StoredDeclaration {
                    document: match self.document_name {
                        Some(name) => Some(DocumentName::parse(&name)?),
                        None => None,
                    },
                    kind: DeclarationKind::parse(&self.kind?)?,
                    deposited_on: self.deposited_on,
                    published_on: self.published_on,
                    page_path: self.page_path?,
                    read_at: self.read_at?,
                    sections: serde_json::from_str::<Vec<SectionForm>>(&self.sections?)
                        .ok()?
                        .into_iter()
                        .map(DeclaredSection::from)
                        .collect(),
                }),
                pending_since,
            },
            NOTHING_PUBLISHED => DeclarationState::NothingPublished { pending_since },
            NOT_CARRIED => DeclarationState::NotCarried,
            _ => return None,
        };
        Some(DeclarantRecord {
            actor_uid: ActorUid::new(self.actor_uid).ok()?,
            capacity: DeclarantCapacity::parse(&self.capacity)?,
            state,
        })
    }
}

/// Les lignes a ecrire, colonne par colonne.
#[derive(Default)]
struct DeclarationColumns<'a> {
    actor_uid: Vec<&'a str>,
    capacity: Vec<&'static str>,
    state: Vec<&'static str>,
    document_name: Vec<Option<&'a str>>,
    kind: Vec<Option<&'static str>>,
    deposited_on: Vec<Option<NaiveDate>>,
    published_on: Vec<Option<NaiveDate>>,
    page_path: Vec<Option<&'a str>>,
    pending_since: Vec<Option<NaiveDate>>,
    read_at: Vec<Option<DateTime<Utc>>>,
    sections: Vec<Option<String>>,
}

impl<'a> DeclarationColumns<'a> {
    fn of(records: &'a [DeclarantRecord]) -> Result<Self, RepositoryError> {
        let mut columns = Self::default();
        for record in records {
            let (state, declaration, pending_since) = match &record.state {
                DeclarationState::Published {
                    declaration,
                    pending_since,
                } => (PUBLISHED, Some(declaration), *pending_since),
                DeclarationState::NothingPublished { pending_since } => {
                    (NOTHING_PUBLISHED, None, *pending_since)
                }
                DeclarationState::NotCarried => (NOT_CARRIED, None, None),
            };
            let sections = declaration
                .map(|d| {
                    let forms: Vec<SectionForm> =
                        d.sections().iter().map(SectionForm::from).collect();
                    serde_json::to_string(&forms).map_err(invalid_row)
                })
                .transpose()?;

            columns.actor_uid.push(record.actor_uid.as_str());
            columns.capacity.push(record.capacity.as_str());
            columns.state.push(state);
            columns
                .document_name
                .push(declaration.and_then(|d| d.document().map(DocumentName::as_str)));
            columns.kind.push(declaration.map(|d| d.kind().as_str()));
            columns
                .deposited_on
                .push(declaration.and_then(InterestDeclaration::deposited_on));
            columns
                .published_on
                .push(declaration.and_then(InterestDeclaration::published_on));
            columns
                .page_path
                .push(declaration.map(InterestDeclaration::page_path));
            columns.pending_since.push(pending_since);
            columns
                .read_at
                .push(declaration.map(InterestDeclaration::read_at));
            columns.sections.push(sections);
        }
        Ok(columns)
    }
}

#[derive(Serialize, Deserialize)]
struct SectionForm {
    kind: SectionKindForm,
    content: ContentForm,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SectionKindForm {
    ProfessionalActivities,
    ConsultingActivities,
    GoverningBodies,
    FinancialHoldings,
    SpouseActivity,
    VolunteerRoles,
    ElectiveMandates,
    Collaborators,
    Observations,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ContentForm {
    DeclaredNothing,
    LeftBlank,
    Entries(Vec<EntryForm>),
}

#[derive(Serialize, Deserialize)]
struct EntryForm {
    title: Option<String>,
    detail: Option<String>,
    comment: Option<String>,
    start: Option<String>,
    end: Option<String>,
    kept: Option<bool>,
    remuneration: Option<RemunerationForm>,
    holding: Option<HoldingForm>,
}

#[derive(Serialize, Deserialize)]
struct RemunerationForm {
    basis: Option<String>,
    years: Vec<YearlyAmountForm>,
}

#[derive(Serialize, Deserialize)]
struct YearlyAmountForm {
    year: String,
    amount: String,
}

#[derive(Serialize, Deserialize)]
struct HoldingForm {
    valuation: Option<String>,
    income: Option<String>,
    capital_share: Option<String>,
    shares: Option<String>,
    consulting: Option<String>,
    consulting_body: Option<String>,
}

impl From<&DeclaredSection> for SectionForm {
    fn from(section: &DeclaredSection) -> Self {
        Self {
            kind: match section.kind {
                SectionKind::ProfessionalActivities => SectionKindForm::ProfessionalActivities,
                SectionKind::ConsultingActivities => SectionKindForm::ConsultingActivities,
                SectionKind::GoverningBodies => SectionKindForm::GoverningBodies,
                SectionKind::FinancialHoldings => SectionKindForm::FinancialHoldings,
                SectionKind::SpouseActivity => SectionKindForm::SpouseActivity,
                SectionKind::VolunteerRoles => SectionKindForm::VolunteerRoles,
                SectionKind::ElectiveMandates => SectionKindForm::ElectiveMandates,
                SectionKind::Collaborators => SectionKindForm::Collaborators,
                SectionKind::Observations => SectionKindForm::Observations,
            },
            content: match &section.content {
                SectionContent::DeclaredNothing => ContentForm::DeclaredNothing,
                SectionContent::LeftBlank => ContentForm::LeftBlank,
                SectionContent::Entries(entries) => {
                    ContentForm::Entries(entries.iter().map(EntryForm::from).collect())
                }
            },
        }
    }
}

impl From<SectionForm> for DeclaredSection {
    fn from(form: SectionForm) -> Self {
        Self {
            kind: match form.kind {
                SectionKindForm::ProfessionalActivities => SectionKind::ProfessionalActivities,
                SectionKindForm::ConsultingActivities => SectionKind::ConsultingActivities,
                SectionKindForm::GoverningBodies => SectionKind::GoverningBodies,
                SectionKindForm::FinancialHoldings => SectionKind::FinancialHoldings,
                SectionKindForm::SpouseActivity => SectionKind::SpouseActivity,
                SectionKindForm::VolunteerRoles => SectionKind::VolunteerRoles,
                SectionKindForm::ElectiveMandates => SectionKind::ElectiveMandates,
                SectionKindForm::Collaborators => SectionKind::Collaborators,
                SectionKindForm::Observations => SectionKind::Observations,
            },
            content: match form.content {
                ContentForm::DeclaredNothing => SectionContent::DeclaredNothing,
                ContentForm::LeftBlank => SectionContent::LeftBlank,
                ContentForm::Entries(entries) => {
                    SectionContent::Entries(entries.into_iter().map(DeclaredEntry::from).collect())
                }
            },
        }
    }
}

impl From<&DeclaredEntry> for EntryForm {
    fn from(entry: &DeclaredEntry) -> Self {
        Self {
            title: entry.title.clone(),
            detail: entry.detail.clone(),
            comment: entry.comment.clone(),
            start: entry.start.clone(),
            end: entry.end.clone(),
            kept: entry.kept,
            remuneration: entry.remuneration.as_ref().map(|r| RemunerationForm {
                basis: r.basis.clone(),
                years: r
                    .years
                    .iter()
                    .map(|y| YearlyAmountForm {
                        year: y.year.clone(),
                        amount: y.amount.clone(),
                    })
                    .collect(),
            }),
            holding: entry.holding.as_ref().map(|h| HoldingForm {
                valuation: h.valuation.clone(),
                income: h.income.clone(),
                capital_share: h.capital_share.clone(),
                shares: h.shares.clone(),
                consulting: h.consulting.clone(),
                consulting_body: h.consulting_body.clone(),
            }),
        }
    }
}

impl From<EntryForm> for DeclaredEntry {
    fn from(form: EntryForm) -> Self {
        Self {
            title: form.title,
            detail: form.detail,
            comment: form.comment,
            start: form.start,
            end: form.end,
            kept: form.kept,
            remuneration: form.remuneration.map(|r| Remuneration {
                basis: r.basis,
                years: r
                    .years
                    .into_iter()
                    .map(|y| YearlyAmount {
                        year: y.year,
                        amount: y.amount,
                    })
                    .collect(),
            }),
            holding: form.holding.map(|h| Holding {
                valuation: h.valuation,
                income: h.income,
                capital_share: h.capital_share,
                shares: h.shares,
                consulting: h.consulting,
                consulting_body: h.consulting_body,
            }),
        }
    }
}

#[async_trait]
impl InterestDeclarationRepository for PgInterestDeclarationRepository {
    async fn load_all(&self) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        self.load(None).await
    }

    async fn load_for(&self, uid: &ActorUid) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        self.load(Some(uid.as_str())).await
    }

    async fn replace_all(&self, records: &[DeclarantRecord]) -> Result<(), RepositoryError> {
        let columns = DeclarationColumns::of(records)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("DELETE FROM interest_declarations")
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        sqlx::query(
            "INSERT INTO interest_declarations
                (actor_uid, capacity, state, document_name, kind, deposited_on,
                 published_on, page_path, pending_since, read_at, sections)
             SELECT actor_uid, capacity, state, document_name, kind, deposited_on,
                    published_on, page_path, pending_since, read_at, sections::JSONB
             FROM UNNEST($1::TEXT[], $2::TEXT[], $3::TEXT[], $4::TEXT[], $5::TEXT[],
                         $6::DATE[], $7::DATE[], $8::TEXT[], $9::DATE[],
                         $10::TIMESTAMPTZ[], $11::TEXT[])
                  AS incoming(actor_uid, capacity, state, document_name, kind, deposited_on,
                         published_on, page_path, pending_since, read_at, sections)",
        )
        .bind(columns.actor_uid)
        .bind(columns.capacity)
        .bind(columns.state)
        .bind(columns.document_name)
        .bind(columns.kind)
        .bind(columns.deposited_on)
        .bind(columns.published_on)
        .bind(columns.page_path)
        .bind(columns.pending_since)
        .bind(columns.read_at)
        .bind(columns.sections)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)
    }
}
