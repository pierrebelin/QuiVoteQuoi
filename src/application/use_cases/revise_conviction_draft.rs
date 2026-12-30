use chrono::NaiveDate;

use super::draft_conviction::{
    checked_entry, same_rulings, DraftConvictionCommand, DraftConvictionError, DraftOutcome,
};
use crate::application::ports::conviction_repository::ConvictionRepository;
use crate::domain::conviction::ConvictionId;

/// CU-01 — Modifier un brouillon.
pub struct ReviseConvictionDraft<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> ReviseConvictionDraft<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ConvictionId,
        command: DraftConvictionCommand,
        today: NaiveDate,
    ) -> Result<DraftOutcome, DraftConvictionError> {
        let mut conviction = self
            .repository
            .load(id)
            .await?
            .ok_or(DraftConvictionError::NotFound)?;
        let reminder_on = command.reminder_on;
        let duplicate_confirmed = command.duplicate_confirmed;
        let entry = checked_entry(self.repository, command, today).await?;
        conviction.revise_draft(entry.clone(), reminder_on, today)?;

        if !duplicate_confirmed {
            let mut duplicates = same_rulings(self.repository, &entry).await?;
            duplicates.retain(|other| *other != id);
            if !duplicates.is_empty() {
                return Ok(DraftOutcome::PossibleDuplicate(duplicates));
            }
        }

        self.repository.save(&conviction).await?;
        Ok(DraftOutcome::Saved(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::{
        ConvictionError, ConvictionRecord, OfficialSource, SourceKind,
    };

    const COURT: &str = "Tribunal fictif de Testville";
    const OTHER_COURT: &str = "Cour fictive d'appel";
    const URL: &str = "https://tribunal.exemple.invalid/communique";

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    }

    fn decision_date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2025, 3, 4).unwrap()
    }

    fn command(court: &str) -> DraftConvictionCommand {
        DraftConvictionCommand {
            actor_uid: Some("PA000001".into()),
            candidate_id: None,
            wikidata_id: "Q42".into(),
            court: court.into(),
            decided_on: Some(decision_date()),
            offences: vec!["Infraction fictive".into()],
            sentence: "Peine fictive".into(),
            sources: vec![("court_statement".into(), URL.into())],
            reminder_on: None,
            author: "mainteneur".into(),
            duplicate_confirmed: false,
        }
    }

    fn person() -> ConvictedPerson {
        ConvictedPerson::new(
            Some(ActorUid::new("PA000001".into()).unwrap()),
            None,
            WikidataId::parse("Q42").unwrap(),
        )
        .unwrap()
    }

    fn record(court: &str) -> ConvictionRecord {
        ConvictionRecord::restore(
            court.into(),
            decision_date(),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            vec![OfficialSource::new(SourceKind::CourtStatement, URL.into()).unwrap()],
        )
    }

    fn draft_version(court: &str, revision: u32) -> DraftVersion {
        DraftVersion {
            person: person(),
            record: record(court),
            entered_by: "mainteneur".into(),
            revision,
        }
    }

    fn drafted_entry(id: i64, court: &str) -> Conviction {
        Conviction::restore(
            ConvictionId(id),
            None,
            Some(draft_version(court, 1)),
            None,
            1,
        )
    }

    fn published_entry() -> Conviction {
        let published = PublishedVersion {
            person: person(),
            record: record(COURT),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: today(),
            verified_on: today(),
        };
        Conviction::restore(ConvictionId(1), Some(published), None, None, 1)
    }

    fn holding(entries: Vec<Conviction>) -> InMemoryConvictions {
        InMemoryConvictions {
            entries: entries.into(),
            people: vec![vec![Fiche {
                kind: FicheKind::Deputy,
                id: "PA000001".into(),
                name: "Personne Fictive".into(),
            }]],
            ..InMemoryConvictions::default()
        }
    }

    async fn revise(
        repository: &InMemoryConvictions,
        command: DraftConvictionCommand,
    ) -> Result<DraftOutcome, DraftConvictionError> {
        ReviseConvictionDraft::new(repository)
            .execute(ConvictionId(1), command, today())
            .await
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn replaces_the_draft_and_raises_its_revision() {
        let repository = holding(vec![drafted_entry(1, COURT)]);

        let result = revise(&repository, command(OTHER_COURT)).await;

        assert!(
            matches!(result, Ok(DraftOutcome::Saved(ConvictionId(1)))),
            "{result:?}"
        );
        let stored = repository.stored();
        assert_eq!(stored.len(), 1);
        assert_eq!(
            stored[0].draft_version(),
            Some(&draft_version(OTHER_COURT, 2))
        );
        assert_eq!(stored[0].last_revision(), 2);
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn does_not_report_the_entry_as_its_own_duplicate() {
        let repository = holding(vec![drafted_entry(1, COURT)]);

        let result = revise(&repository, command(COURT)).await;

        assert!(
            matches!(result, Ok(DraftOutcome::Saved(ConvictionId(1)))),
            "{result:?}"
        );
        assert_eq!(
            repository.stored()[0].draft_version(),
            Some(&draft_version(COURT, 2))
        );
    }

    // [RM CONDAMNATIONS/RM-06]
    #[tokio::test]
    async fn reports_another_entry_for_the_same_ruling() {
        let entries = vec![drafted_entry(1, COURT), drafted_entry(2, OTHER_COURT)];
        let repository = holding(entries.clone());

        let result = revise(&repository, command(OTHER_COURT)).await;

        assert!(
            matches!(&result, Ok(DraftOutcome::PossibleDuplicate(ids)) if ids == &[ConvictionId(2)]),
            "{result:?}"
        );
        assert_eq!(repository.stored(), entries);
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn keeps_the_draft_when_the_new_content_is_refused() {
        let repository = holding(vec![drafted_entry(1, COURT)]);

        let result = revise(&repository, command("  ")).await;

        assert!(
            matches!(
                result,
                Err(DraftConvictionError::Domain(ConvictionError::MissingCourt))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [drafted_entry(1, COURT)]);
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn fails_not_found_for_an_unknown_entry() {
        let repository = holding(vec![]);

        let result = revise(&repository, command(COURT)).await;

        assert!(
            matches!(result, Err(DraftConvictionError::NotFound)),
            "{result:?}"
        );
        assert!(repository.stored().is_empty());
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn refuses_an_entry_already_published() {
        let repository = holding(vec![published_entry()]);

        let result = revise(&repository, command(OTHER_COURT)).await;

        assert!(
            matches!(
                result,
                Err(DraftConvictionError::Domain(
                    ConvictionError::AlreadyPublished
                ))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [published_entry()]);
    }
}
