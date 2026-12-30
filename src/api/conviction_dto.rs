use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::application::use_cases::draft_conviction::{DraftConvictionCommand, DraftOutcome};
use crate::application::use_cases::list_convictions::ListedConviction;
use crate::domain::convicted_person::{ConvictedPerson, Fiche};
use crate::domain::conviction::{DraftVersion, PublishedVersion, Review};
use crate::domain::conviction_record::{ConvictionError, ConvictionRecord, OfficialSource};
use crate::domain::conviction_trace::WithdrawalReason;

#[derive(Debug, Serialize, Deserialize)]
pub struct OfficialSourceDto {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub url: String,
}

/// Les champs absents arrivent vides, pour que le domaine les refuse en les nommant.
#[derive(Debug, Deserialize)]
pub struct DraftConvictionRequest {
    #[serde(default)]
    pub actor_uid: Option<String>,
    #[serde(default)]
    pub candidate_id: Option<String>,
    #[serde(default)]
    pub wikidata_id: String,
    #[serde(default)]
    pub court: String,
    #[serde(default)]
    pub decided_on: String,
    #[serde(default)]
    pub offences: Vec<String>,
    #[serde(default)]
    pub sentence: String,
    #[serde(default)]
    pub sources: Vec<OfficialSourceDto>,
    #[serde(default)]
    pub reminder_on: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub duplicate_confirmed: bool,
}

/// Une confirmation absente vaut « non confirmé ».
#[derive(Debug, Deserialize)]
pub struct PublishConvictionRequest {
    #[serde(default)]
    pub definitive: bool,
    #[serde(default)]
    pub sources_name_person: bool,
    #[serde(default)]
    pub right_person: bool,
    #[serde(default)]
    pub revision: u32,
    #[serde(default)]
    pub reviewer: String,
}

#[derive(Debug, Deserialize)]
pub struct WithdrawConvictionRequest {
    #[serde(default)]
    pub reason: String,
}

impl From<PublishConvictionRequest> for Review {
    fn from(request: PublishConvictionRequest) -> Self {
        Self {
            definitive: request.definitive,
            sources_name_person: request.sources_name_person,
            right_person: request.right_person,
            revision: request.revision,
            reviewer: request.reviewer,
        }
    }
}

impl TryFrom<WithdrawConvictionRequest> for WithdrawalReason {
    type Error = ConvictionError;

    fn try_from(request: WithdrawConvictionRequest) -> Result<Self, ConvictionError> {
        WithdrawalReason::parse(&request.reason).ok_or(ConvictionError::InadmissibleReason)
    }
}

/// Le champ est exigé : son absence n'est pas une demande de retrait.
#[derive(Debug, Deserialize)]
pub struct ScheduleReminderRequest {
    #[serde(deserialize_with = "Option::deserialize")]
    pub reminder_on: Option<String>,
}

impl ScheduleReminderRequest {
    /// `None` retire le rappel : `null` ou un texte blanc.
    pub fn reminder_on(&self) -> Result<Option<NaiveDate>, ConvictionError> {
        entered_date(
            self.reminder_on.as_deref().unwrap_or_default(),
            "reminder_on",
        )
    }
}

#[derive(Debug, Serialize)]
pub struct PublicConvictionsResponse {
    pub convictions: Vec<PublicConvictionDto>,
}

/// Ce que la fiche d'une personne montre : ni identifiants, ni relecteurs, ni correction.
#[derive(Debug, Serialize)]
pub struct PublicConvictionDto {
    pub offences: Vec<String>,
    pub court: String,
    pub decided_on: NaiveDate,
    pub sentence: String,
    pub sources: Vec<OfficialSourceDto>,
    pub verified_on: NaiveDate,
}

impl From<Vec<PublishedVersion>> for PublicConvictionsResponse {
    fn from(versions: Vec<PublishedVersion>) -> Self {
        Self {
            convictions: versions.iter().map(PublicConvictionDto::from).collect(),
        }
    }
}

impl From<&PublishedVersion> for PublicConvictionDto {
    fn from(version: &PublishedVersion) -> Self {
        let record = &version.record;
        Self {
            offences: record.offences().to_vec(),
            court: record.court().to_string(),
            decided_on: record.decided_on(),
            sentence: record.sentence().to_string(),
            sources: record.sources().iter().map(OfficialSourceDto::from).collect(),
            verified_on: version.verified_on,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DraftOutcomeResponse {
    pub saved_id: Option<i64>,
    pub possible_duplicates: Vec<i64>,
}

#[derive(Debug, Serialize)]
pub struct AdminConvictionsResponse {
    pub entries: Vec<AdminConvictionDto>,
}

#[derive(Debug, Serialize)]
pub struct AdminConvictionDto {
    pub id: i64,
    pub fiches: Vec<FicheDto>,
    pub draft: Option<DraftVersionDto>,
    pub published: Option<PublishedVersionDto>,
    pub reminder_on: Option<NaiveDate>,
    pub verification_due: bool,
    pub reminder_due: bool,
    pub without_fiche: bool,
}

#[derive(Debug, Serialize)]
pub struct FicheDto {
    pub kind: &'static str,
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct ConvictionContentDto {
    pub actor_uid: Option<String>,
    pub candidate_id: Option<String>,
    pub wikidata_id: String,
    pub court: String,
    pub decided_on: NaiveDate,
    pub offences: Vec<String>,
    pub sentence: String,
    pub sources: Vec<OfficialSourceDto>,
}

#[derive(Debug, Serialize)]
pub struct DraftVersionDto {
    #[serde(flatten)]
    pub content: ConvictionContentDto,
    pub entered_by: String,
    pub revision: u32,
}

#[derive(Debug, Serialize)]
pub struct PublishedVersionDto {
    #[serde(flatten)]
    pub content: ConvictionContentDto,
    pub entered_by: String,
    pub reviewed_by: String,
    pub first_published_on: NaiveDate,
    pub verified_on: NaiveDate,
}

impl TryFrom<DraftConvictionRequest> for DraftConvictionCommand {
    type Error = ConvictionError;

    fn try_from(request: DraftConvictionRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            actor_uid: request.actor_uid,
            candidate_id: request.candidate_id,
            wikidata_id: request.wikidata_id,
            court: request.court,
            decided_on: entered_date(&request.decided_on, "decided_on")?,
            offences: request.offences,
            sentence: request.sentence,
            sources: request
                .sources
                .into_iter()
                .map(|source| (source.kind, source.url))
                .collect(),
            reminder_on: entered_date(&request.reminder_on, "reminder_on")?,
            author: request.author,
            duplicate_confirmed: request.duplicate_confirmed,
        })
    }
}

/// Date saisie au format `AAAA-MM-JJ` ; un texte blanc vaut absence.
fn entered_date(raw: &str, field: &'static str) -> Result<Option<NaiveDate>, ConvictionError> {
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| ConvictionError::InvalidDate(field))
}

impl From<DraftOutcome> for DraftOutcomeResponse {
    fn from(outcome: DraftOutcome) -> Self {
        let (saved_id, duplicates) = match outcome {
            DraftOutcome::Saved(id) => (Some(id.0), Vec::new()),
            DraftOutcome::PossibleDuplicate(duplicates) => (None, duplicates),
        };
        Self {
            saved_id,
            possible_duplicates: duplicates.into_iter().map(|id| id.0).collect(),
        }
    }
}

impl From<Vec<ListedConviction>> for AdminConvictionsResponse {
    fn from(listed: Vec<ListedConviction>) -> Self {
        Self {
            entries: listed.into_iter().map(AdminConvictionDto::from).collect(),
        }
    }
}

impl From<ListedConviction> for AdminConvictionDto {
    fn from(listed: ListedConviction) -> Self {
        let listing = listed.listing;
        let conviction = listing.conviction;
        Self {
            id: conviction.id().0,
            fiches: listing.fiches.into_iter().map(FicheDto::from).collect(),
            draft: conviction.draft_version().map(DraftVersionDto::from),
            published: conviction.published().map(PublishedVersionDto::from),
            reminder_on: conviction.reminder_on(),
            verification_due: listed.verification_due,
            reminder_due: listed.reminder_due,
            without_fiche: listed.without_fiche,
        }
    }
}

impl From<Fiche> for FicheDto {
    fn from(fiche: Fiche) -> Self {
        Self {
            kind: fiche.kind.as_str(),
            id: fiche.id,
            name: fiche.name,
        }
    }
}

impl ConvictionContentDto {
    fn new(person: &ConvictedPerson, record: &ConvictionRecord) -> Self {
        Self {
            actor_uid: person.actor().map(|uid| uid.as_str().to_string()),
            candidate_id: person.candidate().map(|id| id.as_str().to_string()),
            wikidata_id: person.wikidata().as_str().to_string(),
            court: record.court().to_string(),
            decided_on: record.decided_on(),
            offences: record.offences().to_vec(),
            sentence: record.sentence().to_string(),
            sources: record
                .sources()
                .iter()
                .map(OfficialSourceDto::from)
                .collect(),
        }
    }
}

impl From<&OfficialSource> for OfficialSourceDto {
    fn from(source: &OfficialSource) -> Self {
        Self {
            kind: source.kind().as_str().to_string(),
            url: source.url().to_string(),
        }
    }
}

impl From<&DraftVersion> for DraftVersionDto {
    fn from(version: &DraftVersion) -> Self {
        Self {
            content: ConvictionContentDto::new(&version.person, &version.record),
            entered_by: version.entered_by.clone(),
            revision: version.revision,
        }
    }
}

impl From<&PublishedVersion> for PublishedVersionDto {
    fn from(version: &PublishedVersion) -> Self {
        Self {
            content: ConvictionContentDto::new(&version.person, &version.record),
            entered_by: version.entered_by.clone(),
            reviewed_by: version.reviewed_by.clone(),
            first_published_on: version.first_published_on,
            verified_on: version.verified_on,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;
    use crate::application::ports::conviction_repository::ConvictionListing;
    use crate::domain::actor::ActorUid;
    use crate::domain::candidate::CandidateId;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, ConvictionId, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::{ConvictionRecord, OfficialSource, SourceKind};

    const COURT: &str = "Tribunal fictif de Testville";
    const URL: &str = "https://tribunal.exemple.invalid/communique";

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn person() -> ConvictedPerson {
        ConvictedPerson::new(
            Some(ActorUid::new("PA000001".into()).unwrap()),
            Some(CandidateId::new("personne-fictive".into()).unwrap()),
            WikidataId::parse("Q42").unwrap(),
        )
        .unwrap()
    }

    fn record() -> ConvictionRecord {
        ConvictionRecord::restore(
            COURT.into(),
            day(2025, 3, 4),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            vec![OfficialSource::new(SourceKind::CourtStatement, URL.into()).unwrap()],
        )
    }

    fn fiches() -> Vec<Fiche> {
        [
            (FicheKind::Deputy, "PA000001"),
            (FicheKind::Candidate, "personne-fictive"),
        ]
        .into_iter()
        .map(|(kind, id)| Fiche {
            kind,
            id: id.into(),
            name: "Personne Fictive".into(),
        })
        .collect()
    }

    fn listed(conviction: Conviction) -> ListedConviction {
        ListedConviction {
            listing: ConvictionListing {
                conviction,
                fiches: fiches(),
            },
            verification_due: false,
            reminder_due: false,
            without_fiche: false,
        }
    }

    fn rendered(conviction: Conviction) -> Value {
        serde_json::to_value(AdminConvictionsResponse::from(vec![listed(conviction)])).unwrap()
    }

    fn outcome_rendered(outcome: DraftOutcome) -> Value {
        serde_json::to_value(DraftOutcomeResponse::from(outcome)).unwrap()
    }

    fn command_from(body: Value) -> Result<DraftConvictionCommand, ConvictionError> {
        serde_json::from_value::<DraftConvictionRequest>(body)
            .unwrap()
            .try_into()
    }

    // [RM CONDAMNATIONS/RM-11]
    #[test]
    fn maps_a_draft_with_its_revision_fiches_and_sources() {
        let draft = DraftVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            revision: 3,
        };

        let response = rendered(Conviction::restore(
            ConvictionId(5),
            None,
            Some(draft),
            Some(day(2026, 9, 1)),
            3,
        ));

        assert_eq!(
            response,
            json!({
                "entries": [{
                    "id": 5,
                    "fiches": [
                        { "kind": "deputy", "id": "PA000001", "name": "Personne Fictive" },
                        { "kind": "candidate", "id": "personne-fictive", "name": "Personne Fictive" }
                    ],
                    "draft": {
                        "actor_uid": "PA000001",
                        "candidate_id": "personne-fictive",
                        "wikidata_id": "Q42",
                        "court": COURT,
                        "decided_on": "2025-03-04",
                        "offences": ["Infraction fictive"],
                        "sentence": "Peine fictive",
                        "sources": [{ "kind": "court_statement", "url": URL }],
                        "entered_by": "mainteneur",
                        "revision": 3
                    },
                    "published": null,
                    "reminder_on": "2026-09-01",
                    "verification_due": false,
                    "reminder_due": false,
                    "without_fiche": false
                }]
            })
        );
    }

    // [RM CONDAMNATIONS/RM-08]
    // [RM CONDAMNATIONS/RM-12]
    // [RM CONDAMNATIONS/RM-13]
    #[test]
    fn maps_the_review_flags_of_an_entry() {
        for raised in ["verification_due", "reminder_due", "without_fiche"] {
            let mut entry = listed(Conviction::restore(ConvictionId(5), None, None, None, 1));
            entry.verification_due = raised == "verification_due";
            entry.reminder_due = raised == "reminder_due";
            entry.without_fiche = raised == "without_fiche";

            let response =
                serde_json::to_value(AdminConvictionsResponse::from(vec![entry])).unwrap();

            for flag in ["verification_due", "reminder_due", "without_fiche"] {
                assert_eq!(
                    response["entries"][0][flag],
                    Value::Bool(flag == raised),
                    "{flag}"
                );
            }
        }
    }

    // [RM CONDAMNATIONS/RM-06]
    #[test]
    fn maps_a_saved_draft_to_its_identifier() {
        let response = outcome_rendered(DraftOutcome::Saved(ConvictionId(5)));

        assert_eq!(
            response,
            json!({ "saved_id": 5, "possible_duplicates": [] })
        );
    }

    // [RM CONDAMNATIONS/RM-06]
    #[test]
    fn maps_possible_duplicates_without_a_saved_identifier() {
        let response = outcome_rendered(DraftOutcome::PossibleDuplicate(vec![
            ConvictionId(2),
            ConvictionId(4),
        ]));

        assert_eq!(
            response,
            json!({ "saved_id": null, "possible_duplicates": [2, 4] })
        );
    }

    // [RM CONDAMNATIONS/RM-11]
    #[test]
    fn reads_a_request_with_missing_fields_as_empty_values() {
        let command = command_from(json!({}));

        assert!(
            matches!(
                &command,
                Ok(DraftConvictionCommand {
                    actor_uid: None,
                    candidate_id: None,
                    wikidata_id,
                    court,
                    decided_on: None,
                    offences,
                    sentence,
                    sources,
                    reminder_on: None,
                    author,
                    duplicate_confirmed: false,
                }) if wikidata_id.is_empty()
                    && court.is_empty()
                    && offences.is_empty()
                    && sentence.is_empty()
                    && sources.is_empty()
                    && author.is_empty()
            ),
            "{command:?}"
        );
    }

    // [RM CONDAMNATIONS/RM-11]
    #[test]
    fn maps_a_published_version() {
        let published = PublishedVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: day(2026, 6, 15),
            verified_on: day(2026, 7, 1),
        };

        let response = rendered(Conviction::restore(
            ConvictionId(5),
            Some(published),
            None,
            None,
            1,
        ));

        assert_eq!(
            response["entries"][0]["published"],
            json!({
                "actor_uid": "PA000001",
                "candidate_id": "personne-fictive",
                "wikidata_id": "Q42",
                "court": COURT,
                "decided_on": "2025-03-04",
                "offences": ["Infraction fictive"],
                "sentence": "Peine fictive",
                "sources": [{ "kind": "court_statement", "url": URL }],
                "entered_by": "mainteneur",
                "reviewed_by": "relecteur",
                "first_published_on": "2026-06-15",
                "verified_on": "2026-07-01"
            })
        );
        assert_eq!(response["entries"][0]["draft"], Value::Null);
        assert_eq!(response["entries"][0]["reminder_on"], Value::Null);
    }

    // [RM CONDAMNATIONS/RM-11]
    #[test]
    fn names_the_field_of_an_unreadable_date() {
        for (body, field) in [
            (json!({ "decided_on": "04/03/2025" }), "decided_on"),
            (json!({ "reminder_on": "2026-02-30" }), "reminder_on"),
        ] {
            let command = command_from(body);

            assert_eq!(
                command.err().and_then(|error| error.field()),
                Some(field)
            );
        }
    }

    // [RM CONDAMNATIONS/RM-11]
    #[test]
    fn reads_a_blank_date_as_missing() {
        let command = command_from(json!({
            "actor_uid": "PA000001",
            "candidate_id": "personne-fictive",
            "wikidata_id": "Q42",
            "court": COURT,
            "decided_on": "  ",
            "offences": ["Infraction fictive"],
            "sentence": "Peine fictive",
            "sources": [{ "kind": "court_statement", "url": URL }],
            "reminder_on": "",
            "author": "mainteneur",
            "duplicate_confirmed": true
        }));

        assert!(
            matches!(
                &command,
                Ok(DraftConvictionCommand {
                    actor_uid: Some(actor_uid),
                    candidate_id: Some(candidate_id),
                    wikidata_id,
                    court,
                    decided_on: None,
                    offences,
                    sentence,
                    sources,
                    reminder_on: None,
                    author,
                    duplicate_confirmed: true,
                }) if actor_uid == "PA000001"
                    && candidate_id == "personne-fictive"
                    && wikidata_id == "Q42"
                    && court == COURT
                    && offences == &["Infraction fictive"]
                    && sentence == "Peine fictive"
                    && sources == &[("court_statement".to_string(), URL.to_string())]
                    && author == "mainteneur"
            ),
            "{command:?}"
        );
    }
}
