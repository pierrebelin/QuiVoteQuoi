use chrono::NaiveDate;

use super::draft_conviction::{
    checked_entry_keeping, same_rulings, DraftConvictionCommand, DraftConvictionError, DraftOutcome,
};
use crate::application::ports::conviction_repository::ConvictionRepository;
use crate::domain::conviction::ConvictionId;
use crate::domain::conviction_record::ConvictionError;

/// CU-02 — Préparer la correction d'une entrée publiée.
pub struct CorrectConviction<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> CorrectConviction<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ConvictionId,
        command: DraftConvictionCommand,
        today: NaiveDate,
    ) -> Result<DraftOutcome, DraftConvictionError> {
        if command.reminder_on.is_some() {
            return Err(ConvictionError::ReminderInCorrection.into());
        }
        let mut conviction = self
            .repository
            .load(id)
            .await?
            .ok_or(DraftConvictionError::NotFound)?;
        let kept = conviction.published().map(|version| &version.person);
        let duplicate_confirmed = command.duplicate_confirmed;
        let entry = checked_entry_keeping(self.repository, command, kept, today).await?;

        let mut duplicates = Vec::new();
        if !duplicate_confirmed {
            duplicates = same_rulings(self.repository, &entry).await?;
            duplicates.retain(|other| *other != id);
        }
        // Les refus de l'agrégat passent avant le signalement d'un doublon.
        conviction.propose_correction(entry)?;
        if !duplicates.is_empty() {
            return Ok(DraftOutcome::PossibleDuplicate(duplicates));
        }
        self.repository.save(&conviction).await?;
        Ok(DraftOutcome::Saved(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::abandon_conviction_draft::AbandonConvictionDraft;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::candidate::CandidateId;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::{
        ConvictionError, ConvictionRecord, OfficialSource, SourceKind,
    };

    const COURT: &str = "Tribunal fictif de Testville";
    const URL: &str = "https://tribunal.exemple.invalid/communique";
    const PUBLISHED_SENTENCE: &str = "Peine fictive";
    const CORRECTED_SENTENCE: &str = "Peine fictive corrigée";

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

    fn person(actor: &str, candidate: Option<&str>, wikidata: &str) -> ConvictedPerson {
        ConvictedPerson::new(
            Some(ActorUid::new(actor.into()).unwrap()),
            candidate.map(|id| CandidateId::new(id.into()).unwrap()),
            WikidataId::parse(wikidata).unwrap(),
        )
        .unwrap()
    }

    fn record(sentence: &str) -> ConvictionRecord {
        ConvictionRecord::restore(
            COURT.into(),
            decision_date(),
            vec!["Infraction fictive".into()],
            sentence.into(),
            vec![OfficialSource::new(SourceKind::CourtStatement, URL.into()).unwrap()],
        )
    }

    fn published_version(person: ConvictedPerson) -> PublishedVersion {
        PublishedVersion {
            person,
            record: record(PUBLISHED_SENTENCE),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: today(),
            verified_on: today(),
        }
    }

    fn published_for(person: ConvictedPerson) -> Conviction {
        Conviction::restore(
            ConvictionId(1),
            Some(published_version(person)),
            None,
            None,
            1,
        )
    }

    fn published_entry() -> Conviction {
        published_for(person("PA000001", None, "Q42"))
    }

    fn drafted_entry(id: i64) -> Conviction {
        let draft = DraftVersion {
            person: person("PA000001", None, "Q42"),
            record: record(PUBLISHED_SENTENCE),
            entered_by: "mainteneur".into(),
            revision: 1,
        };
        Conviction::restore(ConvictionId(id), None, Some(draft), None, 1)
    }

    /// Une députée aussi candidate, et un second député.
    fn holding(entries: Vec<Conviction>) -> InMemoryConvictions {
        InMemoryConvictions {
            entries: entries.into(),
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
            sentence: CORRECTED_SENTENCE.into(),
            sources: vec![("court_statement".into(), URL.into())],
            reminder_on: None,
            author: "mainteneur".into(),
            duplicate_confirmed: false,
        }
    }

    async fn correct(
        repository: &InMemoryConvictions,
        command: DraftConvictionCommand,
    ) -> Result<DraftOutcome, DraftConvictionError> {
        CorrectConviction::new(repository)
            .execute(ConvictionId(1), command, today())
            .await
    }

    fn assert_saved(outcome: &Result<DraftOutcome, DraftConvictionError>) {
        assert!(
            matches!(outcome, Ok(DraftOutcome::Saved(ConvictionId(1)))),
            "{outcome:?}"
        );
    }

    fn correction(person: ConvictedPerson, sentence: &str, revision: u32) -> DraftVersion {
        DraftVersion {
            person,
            record: record(sentence),
            entered_by: "mainteneur".into(),
            revision,
        }
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn keeps_the_published_version_while_a_correction_waits() {
        let repository = holding(vec![published_entry()]);

        let outcome = correct(&repository, command()).await;

        assert_saved(&outcome);
        let stored = repository.stored();
        assert_eq!(stored[0].published(), published_entry().published());
        assert_eq!(
            stored[0].draft_version(),
            Some(&correction(
                person("PA000001", None, "Q42"),
                CORRECTED_SENTENCE,
                2
            ))
        );
        assert!(repository.withdrawals().is_empty());
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn raises_the_revision_when_the_correction_is_changed() {
        let repository = holding(vec![published_entry()]);
        let changed = DraftConvictionCommand {
            sentence: "Peine fictive revue".into(),
            ..command()
        };

        let first = correct(&repository, command()).await;
        let second = correct(&repository, changed).await;

        assert_saved(&first);
        assert_saved(&second);
        let stored = repository.stored();
        assert_eq!(stored[0].published(), published_entry().published());
        assert_eq!(
            stored[0].draft_version(),
            Some(&correction(
                person("PA000001", None, "Q42"),
                "Peine fictive revue",
                3
            ))
        );
        assert_eq!(stored[0].last_revision(), 3);
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn adds_a_missing_fiche_to_the_same_person() {
        let repository = holding(vec![published_entry()]);
        let completed = DraftConvictionCommand {
            candidate_id: Some("personne-fictive".into()),
            ..command()
        };

        let outcome = correct(&repository, completed).await;

        assert_saved(&outcome);
        let stored = repository.stored();
        assert_eq!(stored[0].published(), published_entry().published());
        assert_eq!(
            stored[0].draft_version().map(|draft| &draft.person),
            Some(&person("PA000001", Some("personne-fictive"), "Q42"))
        );
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn never_reuses_the_revision_of_an_abandoned_correction() {
        let repository = holding(vec![published_entry()]);

        let first = correct(&repository, command()).await;
        assert_saved(&first);
        let abandoned = AbandonConvictionDraft::new(&repository)
            .execute(ConvictionId(1))
            .await;
        assert!(abandoned.is_ok(), "{abandoned:?}");
        let second = correct(&repository, command()).await;

        assert_saved(&second);
        assert_eq!(
            repository.stored()[0]
                .draft_version()
                .map(|draft| draft.revision),
            Some(3)
        );
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn allows_a_correction_when_a_designated_fiche_has_disappeared() {
        let both = person("PA000001", Some("personne-fictive"), "Q42");
        let repository = InMemoryConvictions {
            people: vec![vec![fiche(FicheKind::Deputy, "PA000001")]],
            ..holding(vec![published_for(both.clone())])
        };
        let kept = DraftConvictionCommand {
            candidate_id: Some("personne-fictive".into()),
            ..command()
        };

        let outcome = correct(&repository, kept).await;

        assert_saved(&outcome);
        assert_eq!(
            repository.stored()[0].draft_version(),
            Some(&correction(both, CORRECTED_SENTENCE, 2))
        );
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn refuses_an_added_fiche_the_site_does_not_know() {
        let repository = holding(vec![published_entry()]);
        let unknown = DraftConvictionCommand {
            candidate_id: Some("candidature-inconnue".into()),
            ..command()
        };

        let outcome = correct(&repository, unknown).await;

        assert!(
            matches!(outcome, Err(DraftConvictionError::UnknownPerson)),
            "{outcome:?}"
        );
        assert_eq!(repository.stored(), [published_entry()]);
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn refuses_to_move_the_entry_to_another_person() {
        for (actor, wikidata) in [("PA000002", "Q42"), ("PA000001", "Q7")] {
            let repository = holding(vec![published_entry()]);
            let other = DraftConvictionCommand {
                actor_uid: Some(actor.into()),
                wikidata_id: wikidata.into(),
                ..command()
            };

            let outcome = correct(&repository, other).await;

            assert!(
                matches!(
                    outcome,
                    Err(DraftConvictionError::Domain(
                        ConvictionError::DifferentPerson
                    ))
                ),
                "{outcome:?}"
            );
            assert_eq!(repository.stored(), [published_entry()]);
        }
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn refuses_a_reminder_date_in_a_correction() {
        let repository = holding(vec![published_entry()]);
        let reminded = DraftConvictionCommand {
            reminder_on: NaiveDate::from_ymd_opt(2026, 9, 1),
            ..command()
        };

        let outcome = correct(&repository, reminded).await;

        assert!(
            matches!(
                &outcome,
                Err(DraftConvictionError::Domain(error)) if error.field() == Some("reminder_on")
            ),
            "{outcome:?}"
        );
        assert_eq!(repository.stored(), [published_entry()]);
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn reports_another_entry_for_the_same_ruling() {
        let repository = holding(vec![published_entry(), drafted_entry(2)]);

        let outcome = correct(&repository, command()).await;

        assert!(
            matches!(
                &outcome,
                Ok(DraftOutcome::PossibleDuplicate(ids)) if ids == &[ConvictionId(2)]
            ),
            "{outcome:?}"
        );
        assert_eq!(repository.stored(), [published_entry(), drafted_entry(2)]);
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn refuses_an_entry_never_published() {
        let repository = holding(vec![drafted_entry(1)]);

        let outcome = correct(&repository, command()).await;

        assert!(
            matches!(
                outcome,
                Err(DraftConvictionError::Domain(ConvictionError::NotPublished))
            ),
            "{outcome:?}"
        );
        assert_eq!(repository.stored(), [drafted_entry(1)]);
    }
}
