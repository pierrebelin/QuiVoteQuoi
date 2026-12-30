use chrono::NaiveDate;

use crate::application::ports::conviction_repository::{ConvictionRepository, RepositoryError};
use crate::domain::actor::ActorUid;
use crate::domain::candidate::CandidateId;
use crate::domain::convicted_person::{ConvictedPerson, WikidataId};
use crate::domain::conviction::{Conviction, ConvictionId, DraftEntry};
use crate::domain::conviction_record::{
    ConvictionError, ConvictionRecord, OfficialSource, SourceKind,
};

#[derive(Debug, thiserror::Error)]
pub enum DraftConvictionError {
    #[error(transparent)]
    Domain(#[from] ConvictionError),
    #[error("person: unknown fiche")]
    UnknownPerson,
    #[error("entry: not found")]
    NotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Saisie du mainteneur ; les sources sont des couples nature et lien.
#[derive(Debug, Clone)]
pub struct DraftConvictionCommand {
    pub actor_uid: Option<String>,
    pub candidate_id: Option<String>,
    pub wikidata_id: String,
    pub court: String,
    pub decided_on: Option<NaiveDate>,
    pub offences: Vec<String>,
    pub sentence: String,
    pub sources: Vec<(String, String)>,
    pub reminder_on: Option<NaiveDate>,
    pub author: String,
    pub duplicate_confirmed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftOutcome {
    Saved(ConvictionId),
    PossibleDuplicate(Vec<ConvictionId>),
}

/// CU-01 — Saisir une condamnation en brouillon.
pub struct DraftConviction<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> DraftConviction<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        command: DraftConvictionCommand,
        today: NaiveDate,
    ) -> Result<DraftOutcome, DraftConvictionError> {
        let reminder_on = command.reminder_on;
        let duplicate_confirmed = command.duplicate_confirmed;
        let entry = checked_entry(self.repository, command, today).await?;

        if !duplicate_confirmed {
            let duplicates = same_rulings(self.repository, &entry).await?;
            if !duplicates.is_empty() {
                return Ok(DraftOutcome::PossibleDuplicate(duplicates));
            }
        }

        let id = self.repository.next_id().await?;
        let conviction = Conviction::draft(id, entry, reminder_on, today)?;
        self.repository.add(&conviction).await?;
        Ok(DraftOutcome::Saved(id))
    }
}

/// Contenu validé et personne connue, communs à la saisie et à la modification.
pub(super) async fn checked_entry(
    repository: &dyn ConvictionRepository,
    command: DraftConvictionCommand,
    today: NaiveDate,
) -> Result<DraftEntry, DraftConvictionError> {
    checked_entry_keeping(repository, command, None, today).await
}

/// Comme `checked_entry`, sans exiger que les fiches déjà désignées par `kept` existent encore.
pub(super) async fn checked_entry_keeping(
    repository: &dyn ConvictionRepository,
    command: DraftConvictionCommand,
    kept: Option<&ConvictedPerson>,
    today: NaiveDate,
) -> Result<DraftEntry, DraftConvictionError> {
    let person = designated_person(
        command.actor_uid,
        command.candidate_id,
        &command.wikidata_id,
    )?;
    let record = ConvictionRecord::new(
        command.court,
        command.decided_on,
        command.offences,
        command.sentence,
        official_sources(command.sources)?,
        today,
    )?;

    let fiches = repository.fiches_of(&person).await?;
    if !person.is_known_beyond(kept, &fiches) {
        return Err(DraftConvictionError::UnknownPerson);
    }

    let linked = match person.candidate() {
        Some(candidate) => repository.linked_deputy(candidate).await?,
        None => None,
    };

    Ok(DraftEntry {
        person: person.completed_with(linked.as_slice())?,
        record,
        author: command.author,
    })
}

/// Entrées portant déjà la même décision.
pub(super) async fn same_rulings(
    repository: &dyn ConvictionRepository,
    entry: &DraftEntry,
) -> Result<Vec<ConvictionId>, RepositoryError> {
    let same_day = repository.decided_on(entry.record.decided_on()).await?;
    Ok(same_day
        .iter()
        .filter(|known| known.is_same_ruling_as(&entry.person, &entry.record))
        .map(Conviction::id)
        .collect())
}

fn designated_person(
    actor_uid: Option<String>,
    candidate_id: Option<String>,
    wikidata_id: &str,
) -> Result<ConvictedPerson, ConvictionError> {
    let actor = actor_uid
        .map(ActorUid::new)
        .transpose()
        .map_err(|_| ConvictionError::InvalidFiche)?;
    let candidate = candidate_id
        .map(CandidateId::new)
        .transpose()
        .map_err(|_| ConvictionError::InvalidFiche)?;
    ConvictedPerson::new(actor, candidate, WikidataId::parse(wikidata_id)?)
}

fn official_sources(
    sources: Vec<(String, String)>,
) -> Result<Vec<OfficialSource>, ConvictionError> {
    sources
        .into_iter()
        .map(|(kind, url)| OfficialSource::new(SourceKind::parse(&kind)?, url))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::convicted_person::{Fiche, FicheKind};
    use crate::domain::conviction::{DraftVersion, PublishedVersion};

    const COURT: &str = "Tribunal fictif de Testville";
    const URL: &str = "https://tribunal.exemple.invalid/communique";

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    }

    fn decision_date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2025, 3, 4).unwrap()
    }

    fn fiche(kind: FicheKind, id: &str) -> Fiche {
        Fiche {
            kind,
            id: id.into(),
            name: "Personne Fictive".into(),
        }
    }

    /// Une députée aussi candidate, et un second député.
    fn register() -> InMemoryConvictions {
        InMemoryConvictions {
            people: vec![
                vec![
                    fiche(FicheKind::Deputy, "PA000001"),
                    fiche(FicheKind::Candidate, "personne-fictive"),
                ],
                vec![fiche(FicheKind::Deputy, "PA000002")],
            ],
            ..InMemoryConvictions::default()
        }
    }

    fn command() -> DraftConvictionCommand {
        DraftConvictionCommand {
            actor_uid: Some("PA000001".into()),
            candidate_id: None,
            wikidata_id: "Q42".into(),
            court: COURT.into(),
            decided_on: Some(decision_date()),
            offences: vec!["Infraction fictive".into()],
            sentence: "Peine fictive".into(),
            sources: vec![("court_statement".into(), URL.into())],
            reminder_on: None,
            author: "mainteneur".into(),
            duplicate_confirmed: false,
        }
    }

    fn person(actor: Option<&str>, candidate: Option<&str>, wikidata: &str) -> ConvictedPerson {
        ConvictedPerson::new(
            actor.map(|uid| ActorUid::new(uid.into()).unwrap()),
            candidate.map(|id| CandidateId::new(id.into()).unwrap()),
            WikidataId::parse(wikidata).unwrap(),
        )
        .unwrap()
    }

    fn record() -> ConvictionRecord {
        ConvictionRecord::restore(
            COURT.into(),
            decision_date(),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            vec![OfficialSource::new(SourceKind::CourtStatement, URL.into()).unwrap()],
        )
    }

    fn drafted_entry() -> Conviction {
        let draft = DraftVersion {
            person: person(Some("PA000001"), None, "Q42"),
            record: record(),
            entered_by: "mainteneur".into(),
            revision: 1,
        };
        Conviction::restore(ConvictionId(1), None, Some(draft), None, 1)
    }

    fn published_entry() -> Conviction {
        let published = PublishedVersion {
            person: person(Some("PA000001"), None, "Q42"),
            record: record(),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: today(),
            verified_on: today(),
        };
        Conviction::restore(ConvictionId(1), Some(published), None, None, 1)
    }

    fn holding(entry: Conviction) -> InMemoryConvictions {
        let repository = register();
        repository.entries.lock().unwrap().push(entry);
        repository
    }

    async fn draft(
        repository: &InMemoryConvictions,
        command: DraftConvictionCommand,
    ) -> Result<DraftOutcome, DraftConvictionError> {
        DraftConviction::new(repository)
            .execute(command, today())
            .await
    }

    fn refused_field(
        result: &Result<DraftOutcome, DraftConvictionError>,
    ) -> Option<&'static str> {
        match result {
            Err(DraftConvictionError::Domain(error)) => error.field(),
            _ => None,
        }
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn a_complete_entry_is_saved_as_a_draft() {
        let repository = register();

        let outcome = draft(&repository, command()).await;

        let stored = repository.stored();
        let ids: Vec<_> = stored.iter().map(Conviction::id).collect();
        assert!(
            matches!(&outcome, Ok(DraftOutcome::Saved(id)) if ids == [*id]),
            "{outcome:?} {ids:?}"
        );
        assert_eq!(
            stored[0].draft_version(),
            Some(&DraftVersion {
                person: person(Some("PA000001"), None, "Q42"),
                record: record(),
                entered_by: "mainteneur".into(),
                revision: 1,
            })
        );
        assert_eq!(stored[0].published(), None);
        assert_eq!(stored[0].last_revision(), 1);
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn an_incomplete_entry_is_refused_on_the_field_at_fault() {
        let cases: Vec<(&str, fn(&mut DraftConvictionCommand))> = vec![
            ("person", |c| c.actor_uid = None),
            ("person", |c| c.actor_uid = Some("  ".into())),
            ("person", |c| c.candidate_id = Some("Personne Fictive".into())),
            ("wikidata_id", |c| c.wikidata_id = "42".into()),
            ("court", |c| c.court = "  ".into()),
            ("decided_on", |c| c.decided_on = None),
            ("offences", |c| c.offences = vec![]),
            ("sentence", |c| c.sentence = String::new()),
            ("sources", |c| c.sources = vec![]),
            ("sources", |c| c.sources = vec![("press".into(), URL.into())]),
            ("sources", |c| {
                c.sources = vec![(
                    "court_statement".into(),
                    "http://tribunal.exemple.invalid".into(),
                )]
            }),
            ("author", |c| c.author = "  ".into()),
        ];

        for (field, spoil) in cases {
            let repository = register();
            let mut entered = command();
            spoil(&mut entered);

            let result = draft(&repository, entered).await;

            assert_eq!(refused_field(&result), Some(field), "{result:?}");
            assert!(repository.stored().is_empty(), "{field}");
        }
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn a_fiche_that_does_not_exist_is_refused() {
        let repository = register();
        let entered = DraftConvictionCommand {
            actor_uid: Some("PA999999".into()),
            ..command()
        };

        let result = draft(&repository, entered).await;

        assert!(
            matches!(result, Err(DraftConvictionError::UnknownPerson)),
            "{result:?}"
        );
        assert!(repository.stored().is_empty());
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn a_candidacy_is_saved_with_its_linked_deputy() {
        let repository = register();
        let entered = DraftConvictionCommand {
            actor_uid: None,
            candidate_id: Some("personne-fictive".into()),
            ..command()
        };

        let result = draft(&repository, entered).await;

        assert!(matches!(result, Ok(DraftOutcome::Saved(_))), "{result:?}");
        assert_eq!(
            repository.stored()[0]
                .draft_version()
                .map(|version| &version.person),
            Some(&person(Some("PA000001"), Some("personne-fictive"), "Q42"))
        );
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn a_candidacy_without_linked_deputy_receives_no_actor_from_another_entry() {
        let mut repository = holding(published_entry());
        repository
            .people
            .push(vec![fiche(FicheKind::Candidate, "autre-personne")]);
        // Identifiant Wikidata d'une autre personne, saisi par erreur.
        let entered = DraftConvictionCommand {
            actor_uid: None,
            candidate_id: Some("autre-personne".into()),
            court: "Cour fictive d'appel".into(),
            ..command()
        };

        let result = draft(&repository, entered).await;

        assert!(matches!(result, Ok(DraftOutcome::Saved(_))), "{result:?}");
        assert_eq!(
            repository.stored()[1]
                .draft_version()
                .map(|version| &version.person),
            Some(&person(None, Some("autre-personne"), "Q42"))
        );
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn a_ruling_already_in_draft_awaits_confirmation() {
        let repository = holding(drafted_entry());

        let result = draft(&repository, command()).await;

        assert!(
            matches!(&result, Ok(DraftOutcome::PossibleDuplicate(ids)) if ids == &[ConvictionId(1)]),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [drafted_entry()]);
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn the_same_court_in_other_case_and_spaces_awaits_confirmation() {
        let drafted_in = |court: &str| {
            let draft = DraftVersion {
                person: person(Some("PA000001"), None, "Q42"),
                record: ConvictionRecord::restore(
                    court.into(),
                    decision_date(),
                    vec!["Infraction fictive".into()],
                    "Peine fictive".into(),
                    vec![],
                ),
                entered_by: "mainteneur".into(),
                revision: 1,
            };
            holding(Conviction::restore(
                ConvictionId(1),
                None,
                Some(draft),
                None,
                1,
            ))
        };
        let entered = || DraftConvictionCommand {
            court: "tribunal  FICTIF\u{a0}d'évry".into(),
            ..command()
        };

        let same = draft(&drafted_in("Tribunal fictif d'Évry"), entered()).await;
        let other = draft(&drafted_in("Tribunal fictif d'Évreux"), entered()).await;

        assert!(
            matches!(&same, Ok(DraftOutcome::PossibleDuplicate(ids)) if ids == &[ConvictionId(1)]),
            "{same:?}"
        );
        assert!(matches!(other, Ok(DraftOutcome::Saved(_))), "{other:?}");
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn a_ruling_already_published_awaits_confirmation() {
        let repository = holding(published_entry());
        let entered = DraftConvictionCommand {
            actor_uid: None,
            candidate_id: Some("personne-fictive".into()),
            wikidata_id: "Q7".into(),
            ..command()
        };

        let result = draft(&repository, entered).await;

        assert!(
            matches!(&result, Ok(DraftOutcome::PossibleDuplicate(ids)) if ids == &[ConvictionId(1)]),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [published_entry()]);
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn a_confirmed_duplicate_is_saved_as_another_entry() {
        let repository = holding(drafted_entry());
        let entered = DraftConvictionCommand {
            duplicate_confirmed: true,
            ..command()
        };

        let result = draft(&repository, entered).await;

        assert!(
            matches!(&result, Ok(DraftOutcome::Saved(id)) if *id != ConvictionId(1)),
            "{result:?}"
        );
        assert_eq!(repository.stored().len(), 2);
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn another_person_court_or_date_needs_no_confirmation() {
        let cases: [fn(&mut DraftConvictionCommand); 3] = [
            |c| {
                c.actor_uid = Some("PA000002".into());
                c.wikidata_id = "Q7".into();
            },
            |c| c.court = "Cour fictive d'appel".into(),
            |c| c.decided_on = NaiveDate::from_ymd_opt(2025, 3, 5),
        ];

        for differ in cases {
            let repository = holding(drafted_entry());
            let mut entered = command();
            differ(&mut entered);

            let result = draft(&repository, entered).await;

            assert!(matches!(result, Ok(DraftOutcome::Saved(_))), "{result:?}");
            assert_eq!(repository.stored().len(), 2);
        }
    }

    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn a_past_reminder_date_is_refused() {
        let repository = register();
        let entered = DraftConvictionCommand {
            reminder_on: today().pred_opt(),
            ..command()
        };

        let result = draft(&repository, entered).await;

        assert_eq!(refused_field(&result), Some("reminder_on"), "{result:?}");
        assert!(repository.stored().is_empty());
    }

    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn a_reminder_date_from_today_on_is_kept() {
        for reminder_on in [Some(today()), NaiveDate::from_ymd_opt(2031, 1, 1)] {
            let repository = register();
            let entered = DraftConvictionCommand {
                reminder_on,
                ..command()
            };

            let result = draft(&repository, entered).await;

            assert!(matches!(result, Ok(DraftOutcome::Saved(_))), "{result:?}");
            assert_eq!(repository.stored()[0].reminder_on(), reminder_on);
        }
    }
}
