use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;

use crate::domain::interest_declaration::{
    DeclarantRecord, DeclarationState, DeclaredEntry, DeclaredSection, Holding,
    InterestDeclaration, Remuneration, SectionContent, SectionKind, YearlyAmount,
};

const HATVP_SITE: &str = "https://www.hatvp.fr";

#[derive(Debug, Serialize)]
pub struct DeclarationsResponse {
    pub declarations: Vec<DeclarantRecordDto>,
}

#[derive(Debug, Serialize)]
pub struct DeclarantRecordDto {
    pub capacity: &'static str,
    pub state: &'static str,
    pub pending_since: Option<NaiveDate>,
    pub declaration: Option<DeclarationDto>,
}

#[derive(Debug, Serialize)]
pub struct DeclarationDto {
    pub kind: &'static str,
    pub deposited_on: Option<NaiveDate>,
    pub published_on: Option<NaiveDate>,
    pub source_url: String,
    pub read_at: DateTime<Utc>,
    pub sections: Vec<SectionDto>,
}

#[derive(Debug, Serialize)]
pub struct SectionDto {
    pub kind: &'static str,
    pub state: &'static str,
    pub notice: Option<&'static str>,
    pub entries: Vec<EntryDto>,
}

#[derive(Debug, Serialize)]
pub struct EntryDto {
    pub title: Option<String>,
    pub detail: Option<String>,
    pub comment: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub kept: Option<bool>,
    pub remuneration: Option<RemunerationDto>,
    pub holding: Option<HoldingDto>,
}

#[derive(Debug, Serialize)]
pub struct RemunerationDto {
    pub basis: Option<String>,
    pub years: Vec<YearlyAmountDto>,
}

#[derive(Debug, Serialize)]
pub struct YearlyAmountDto {
    pub year: String,
    pub amount: String,
}

#[derive(Debug, Serialize)]
pub struct HoldingDto {
    pub valuation: Option<String>,
    pub income: Option<String>,
    pub capital_share: Option<String>,
    pub shares: Option<String>,
    pub consulting: Option<String>,
    pub consulting_body: Option<String>,
}

fn kind_and_notice(kind: SectionKind) -> (&'static str, Option<&'static str>) {
    match kind {
        SectionKind::ProfessionalActivities => ("professional_activities", None),
        SectionKind::ConsultingActivities => ("consulting_activities", None),
        SectionKind::GoverningBodies => ("governing_bodies", None),
        SectionKind::FinancialHoldings => ("financial_holdings", None),
        SectionKind::SpouseActivity => (
            "spouse_activity",
            Some("La HATVP ne publie pas le nom du conjoint."),
        ),
        SectionKind::VolunteerRoles => ("volunteer_roles", None),
        SectionKind::ElectiveMandates => ("elective_mandates", None),
        SectionKind::Collaborators => (
            "collaborators",
            Some("Les noms des collaborateurs ne sont pas repris."),
        ),
        SectionKind::Observations => ("observations", None),
    }
}

impl From<Vec<DeclarantRecord>> for DeclarationsResponse {
    fn from(records: Vec<DeclarantRecord>) -> Self {
        Self {
            declarations: records.into_iter().map(DeclarantRecordDto::from).collect(),
        }
    }
}

impl From<DeclarantRecord> for DeclarantRecordDto {
    fn from(record: DeclarantRecord) -> Self {
        let (state, pending_since, declaration) = match record.state {
            DeclarationState::Published {
                declaration,
                pending_since,
            } => (
                "published",
                pending_since,
                Some(DeclarationDto::from(declaration)),
            ),
            DeclarationState::NothingPublished { pending_since } => {
                ("nothing_published", pending_since, None)
            }
            DeclarationState::NotCarried => ("not_carried", None, None),
        };
        Self {
            capacity: record.capacity.as_str(),
            state,
            pending_since,
            declaration,
        }
    }
}

impl From<InterestDeclaration> for DeclarationDto {
    fn from(declaration: InterestDeclaration) -> Self {
        Self {
            kind: declaration.kind().as_str(),
            deposited_on: declaration.deposited_on(),
            published_on: declaration.published_on(),
            source_url: format!("{HATVP_SITE}{}", declaration.page_path()),
            read_at: declaration.read_at(),
            sections: declaration
                .sections()
                .iter()
                .cloned()
                .map(SectionDto::from)
                .collect(),
        }
    }
}

impl From<DeclaredSection> for SectionDto {
    fn from(section: DeclaredSection) -> Self {
        let (kind, notice) = kind_and_notice(section.kind);
        let (state, entries) = match section.content {
            SectionContent::DeclaredNothing => ("declared_nothing", Vec::new()),
            SectionContent::LeftBlank => ("left_blank", Vec::new()),
            SectionContent::Entries(entries) => ("entries", entries),
        };
        Self {
            kind,
            state,
            notice,
            entries: entries.into_iter().map(EntryDto::from).collect(),
        }
    }
}

impl From<DeclaredEntry> for EntryDto {
    fn from(entry: DeclaredEntry) -> Self {
        Self {
            title: entry.title,
            detail: entry.detail,
            comment: entry.comment,
            start: entry.start,
            end: entry.end,
            kept: entry.kept,
            remuneration: entry.remuneration.map(RemunerationDto::from),
            holding: entry.holding.map(HoldingDto::from),
        }
    }
}

impl From<Remuneration> for RemunerationDto {
    fn from(remuneration: Remuneration) -> Self {
        Self {
            basis: remuneration.basis,
            years: remuneration
                .years
                .into_iter()
                .map(YearlyAmountDto::from)
                .collect(),
        }
    }
}

impl From<YearlyAmount> for YearlyAmountDto {
    fn from(yearly: YearlyAmount) -> Self {
        Self {
            year: yearly.year,
            amount: yearly.amount,
        }
    }
}

impl From<Holding> for HoldingDto {
    fn from(holding: Holding) -> Self {
        Self {
            valuation: holding.valuation,
            income: holding.income,
            capital_share: holding.capital_share,
            shares: holding.shares,
            consulting: holding.consulting,
            consulting_body: holding.consulting_body,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, TimeZone, Utc};
    use serde_json::{json, Value};

    use super::*;
    use crate::domain::actor::ActorUid;
    use crate::domain::declaration_listing::{DeclarantCapacity, DeclarationKind, DocumentName};
    use crate::domain::interest_declaration::StoredDeclaration;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn declaration(sections: Vec<DeclaredSection>) -> InterestDeclaration {
        InterestDeclaration::restore(StoredDeclaration {
            document: DocumentName::parse("a.xml"),
            kind: DeclarationKind::Amended,
            deposited_on: Some(day(2024, 9, 1)),
            published_on: Some(day(2024, 10, 2)),
            page_path: "/pages_nominatives/martin-jeanne".into(),
            read_at: Utc.with_ymd_and_hms(2025, 6, 1, 8, 0, 0).unwrap(),
            sections,
        })
    }

    fn record(state: DeclarationState) -> DeclarantRecord {
        DeclarantRecord {
            actor_uid: ActorUid::new("PA1".into()).unwrap(),
            capacity: DeclarantCapacity::Deputy,
            state,
        }
    }

    fn published(
        sections: Vec<DeclaredSection>,
        pending_since: Option<NaiveDate>,
    ) -> DeclarantRecord {
        record(DeclarationState::Published {
            declaration: declaration(sections),
            pending_since,
        })
    }

    fn section(kind: SectionKind, content: SectionContent) -> DeclaredSection {
        DeclaredSection { kind, content }
    }

    fn all_sections() -> Vec<DeclaredSection> {
        SectionKind::ALL
            .into_iter()
            .map(|kind| {
                let content = match kind {
                    SectionKind::ProfessionalActivities => {
                        SectionContent::Entries(vec![DeclaredEntry::default()])
                    }
                    SectionKind::ConsultingActivities => SectionContent::LeftBlank,
                    _ => SectionContent::DeclaredNothing,
                };
                section(kind, content)
            })
            .collect()
    }

    fn rendered(records: Vec<DeclarantRecord>) -> Value {
        serde_json::to_value(DeclarationsResponse::from(records)).unwrap()
    }

    fn sections_of(response: &Value) -> Vec<Value> {
        response["declarations"][0]["declaration"]["sections"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    fn notices_of(response: &Value) -> Vec<(Value, Value)> {
        sections_of(response)
            .into_iter()
            .filter(|section| !section["notice"].is_null())
            .map(|section| (section["kind"].clone(), section["notice"].clone()))
            .collect()
    }

    fn keys(value: &Value) -> Vec<&str> {
        let mut keys: Vec<&str> = value
            .as_object()
            .map(|object| object.keys().map(String::as_str).collect())
            .unwrap_or_default();
        keys.sort_unstable();
        keys
    }

    #[test]
    fn should_give_the_deposit_date_the_kind_and_the_hatvp_link() {
        let response = rendered(vec![published(vec![], None)]);

        let declaration = &response["declarations"][0]["declaration"];
        assert_eq!(
            (
                &declaration["deposited_on"],
                &declaration["published_on"],
                &declaration["kind"],
                &declaration["source_url"],
            ),
            (
                &json!("2024-09-01"),
                &json!("2024-10-02"),
                &json!("dim"),
                &json!("https://www.hatvp.fr/pages_nominatives/martin-jeanne"),
            )
        );
    }

    #[test]
    fn should_list_the_nine_sections_in_order_with_their_state() {
        let response = rendered(vec![published(all_sections(), None)]);

        let states: Vec<(Value, Value)> = sections_of(&response)
            .into_iter()
            .map(|section| (section["kind"].clone(), section["state"].clone()))
            .collect();
        let expected: Vec<(Value, Value)> = [
            ("professional_activities", "entries"),
            ("consulting_activities", "left_blank"),
            ("governing_bodies", "declared_nothing"),
            ("financial_holdings", "declared_nothing"),
            ("spouse_activity", "declared_nothing"),
            ("volunteer_roles", "declared_nothing"),
            ("elective_mandates", "declared_nothing"),
            ("collaborators", "declared_nothing"),
            ("observations", "declared_nothing"),
        ]
        .into_iter()
        .map(|(kind, state)| (json!(kind), json!(state)))
        .collect();
        assert_eq!(states, expected);
    }

    #[test]
    fn should_say_that_collaborator_names_are_not_carried() {
        let response = rendered(vec![published(
            vec![
                section(SectionKind::Collaborators, SectionContent::DeclaredNothing),
                section(SectionKind::Observations, SectionContent::DeclaredNothing),
            ],
            None,
        )]);

        assert_eq!(
            notices_of(&response),
            vec![(
                json!("collaborators"),
                json!("Les noms des collaborateurs ne sont pas repris.")
            )]
        );
    }

    #[test]
    fn should_give_the_waiting_deposit_date() {
        let pending_since = Some(day(2025, 3, 4));

        let response = rendered(vec![
            published(vec![], pending_since),
            record(DeclarationState::NothingPublished { pending_since }),
        ]);

        assert_eq!(
            (
                &response["declarations"][0]["pending_since"],
                &response["declarations"][1]["pending_since"],
            ),
            (&json!("2025-03-04"), &json!("2025-03-04"))
        );
    }

    #[test]
    fn should_tell_nothing_published_from_not_carried() {
        let response = rendered(vec![
            record(DeclarationState::NothingPublished {
                pending_since: None,
            }),
            record(DeclarationState::NotCarried),
        ]);

        assert_eq!(
            response,
            json!({"declarations": [
                {
                    "capacity": "deputy",
                    "state": "nothing_published",
                    "pending_since": null,
                    "declaration": null,
                },
                {
                    "capacity": "deputy",
                    "state": "not_carried",
                    "pending_since": null,
                    "declaration": null,
                },
            ]})
        );
    }

    #[test]
    fn should_hold_no_count_total_nor_rank() {
        let entry = DeclaredEntry {
            remuneration: Some(Remuneration {
                basis: None,
                years: vec![YearlyAmount {
                    year: "2023".into(),
                    amount: "1 000".into(),
                }],
            }),
            holding: Some(Holding::default()),
            ..DeclaredEntry::default()
        };

        let response = rendered(vec![published(
            vec![section(
                SectionKind::FinancialHoldings,
                SectionContent::Entries(vec![entry]),
            )],
            None,
        )]);

        let record = &response["declarations"][0];
        let declaration = &record["declaration"];
        let section = &declaration["sections"][0];
        let entry = &section["entries"][0];
        assert_eq!(
            [
                keys(&response),
                keys(record),
                keys(declaration),
                keys(section),
                keys(entry),
                keys(&entry["remuneration"]),
                keys(&entry["remuneration"]["years"][0]),
                keys(&entry["holding"]),
            ],
            [
                vec!["declarations"],
                vec!["capacity", "declaration", "pending_since", "state"],
                vec![
                    "deposited_on",
                    "kind",
                    "published_on",
                    "read_at",
                    "sections",
                    "source_url"
                ],
                vec!["entries", "kind", "notice", "state"],
                vec![
                    "comment",
                    "detail",
                    "end",
                    "holding",
                    "kept",
                    "remuneration",
                    "start",
                    "title"
                ],
                vec!["basis", "years"],
                vec!["amount", "year"],
                vec![
                    "capital_share",
                    "consulting",
                    "consulting_body",
                    "income",
                    "shares",
                    "valuation"
                ],
            ]
        );
    }

    #[test]
    fn should_carry_each_entry_as_declared() {
        let text = |value: &str| Some(value.to_string());
        let entry = DeclaredEntry {
            title: text("Consultante"),
            detail: text("Cabinet X"),
            comment: text("  à temps partiel  "),
            start: text("01/2020"),
            end: text("12/2022"),
            kept: Some(false),
            remuneration: Some(Remuneration {
                basis: text("Net"),
                years: vec![YearlyAmount {
                    year: "2021".into(),
                    amount: "12 500".into(),
                }],
            }),
            holding: Some(Holding {
                valuation: text("3 000"),
                income: text("150"),
                capital_share: text("2 %"),
                shares: text("40"),
                consulting: text("Non"),
                consulting_body: text("Société Y"),
            }),
        };

        let response = rendered(vec![published(
            vec![section(
                SectionKind::FinancialHoldings,
                SectionContent::Entries(vec![entry]),
            )],
            None,
        )]);

        assert_eq!(
            response["declarations"][0]["declaration"]["sections"][0]["entries"],
            json!([{
                "title": "Consultante",
                "detail": "Cabinet X",
                "comment": "  à temps partiel  ",
                "start": "01/2020",
                "end": "12/2022",
                "kept": false,
                "remuneration": {
                    "basis": "Net",
                    "years": [{"year": "2021", "amount": "12 500"}],
                },
                "holding": {
                    "valuation": "3 000",
                    "income": "150",
                    "capital_share": "2 %",
                    "shares": "40",
                    "consulting": "Non",
                    "consulting_body": "Société Y",
                },
            }])
        );
    }

    #[test]
    fn should_say_that_the_hatvp_withholds_the_spouse_name() {
        let response = rendered(vec![published(
            vec![
                section(SectionKind::SpouseActivity, SectionContent::DeclaredNothing),
                section(SectionKind::Observations, SectionContent::DeclaredNothing),
            ],
            None,
        )]);

        assert_eq!(
            notices_of(&response),
            vec![(
                json!("spouse_activity"),
                json!("La HATVP ne publie pas le nom du conjoint.")
            )]
        );
    }
}
