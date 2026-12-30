use chrono::NaiveDate;

use super::publish_conviction::ConvictionEntryError;
use crate::application::ports::conviction_repository::ConvictionRepository;
use crate::domain::conviction::ConvictionId;

/// CU-03 — Poser, changer ou retirer la date de rappel d'une entrée publiée.
pub struct ScheduleConvictionReminder<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> ScheduleConvictionReminder<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ConvictionId,
        reminder_on: Option<NaiveDate>,
        today: NaiveDate,
    ) -> Result<(), ConvictionEntryError> {
        let mut conviction = self
            .repository
            .load(id)
            .await?
            .ok_or(ConvictionEntryError::NotFound)?;
        conviction.schedule_reminder(reminder_on, today)?;
        self.repository.record_reminder(id, reminder_on).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::convicted_person::{ConvictedPerson, WikidataId};
    use crate::domain::conviction::{Conviction, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::{ConvictionError, ConvictionRecord};

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    }

    fn planned() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 7, 1).unwrap()
    }

    fn postponed() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 9, 1).unwrap()
    }

    fn yesterday() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 14).unwrap()
    }

    fn person() -> ConvictedPerson {
        ConvictedPerson::new(
            Some(ActorUid::new("PA000001".into()).unwrap()),
            None,
            WikidataId::parse("Q42").unwrap(),
        )
        .unwrap()
    }

    fn record() -> ConvictionRecord {
        ConvictionRecord::restore(
            "Tribunal fictif de Testville".into(),
            NaiveDate::from_ymd_opt(2025, 3, 4).unwrap(),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            vec![],
        )
    }

    fn published_entry() -> Conviction {
        let published = PublishedVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: today(),
            verified_on: today(),
        };
        Conviction::restore(ConvictionId(1), Some(published), None, Some(planned()), 1)
    }

    fn drafted_entry() -> Conviction {
        let draft = DraftVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            revision: 1,
        };
        Conviction::restore(ConvictionId(1), None, Some(draft), Some(planned()), 1)
    }

    fn holding(entry: Conviction) -> InMemoryConvictions {
        InMemoryConvictions {
            entries: vec![entry].into(),
            ..InMemoryConvictions::default()
        }
    }

    async fn schedule(
        repository: &InMemoryConvictions,
        reminder_on: Option<NaiveDate>,
    ) -> Result<(), ConvictionEntryError> {
        ScheduleConvictionReminder::new(repository)
            .execute(ConvictionId(1), reminder_on, today())
            .await
    }

    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn changes_the_reminder_without_a_trace() {
        let repository = holding(published_entry());

        schedule(&repository, Some(postponed())).await.unwrap();

        let stored = repository.stored();
        assert_eq!(stored[0].reminder_on(), Some(postponed()));
        assert_eq!(stored[0].published(), published_entry().published());
        assert!(repository.withdrawals().is_empty());
    }

    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn removes_the_reminder() {
        let repository = holding(published_entry());

        schedule(&repository, None).await.unwrap();

        assert_eq!(repository.stored()[0].reminder_on(), None);
        assert!(repository.withdrawals().is_empty());
    }

    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn refuses_a_date_already_passed() {
        let repository = holding(published_entry());

        let result = schedule(&repository, Some(yesterday())).await;

        assert!(
            matches!(
                result,
                Err(ConvictionEntryError::Domain(ConvictionError::PastReminder))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), vec![published_entry()]);
    }

    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn refuses_an_entry_never_published() {
        let repository = holding(drafted_entry());

        let result = schedule(&repository, Some(postponed())).await;

        assert!(
            matches!(
                result,
                Err(ConvictionEntryError::Domain(ConvictionError::NotPublished))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), vec![drafted_entry()]);
    }
}
