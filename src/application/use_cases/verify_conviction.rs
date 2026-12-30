use chrono::NaiveDate;

use super::publish_conviction::ConvictionEntryError;
use crate::application::ports::conviction_repository::ConvictionRepository;
use crate::domain::conviction::ConvictionId;

/// CU-03 — Confirmer qu'une entrée publiée reste exacte.
pub struct VerifyConviction<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> VerifyConviction<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ConvictionId,
        today: NaiveDate,
    ) -> Result<(), ConvictionEntryError> {
        let mut conviction = self
            .repository
            .load(id)
            .await?
            .ok_or(ConvictionEntryError::NotFound)?;
        conviction.verify(today)?;
        self.repository.record_verification(id, today).await?;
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

    fn last_check() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 10).unwrap()
    }

    fn person() -> ConvictedPerson {
        ConvictedPerson::new(
            Some(ActorUid::new("PA000001".into()).unwrap()),
            None,
            WikidataId::parse("Q42").unwrap(),
        )
        .unwrap()
    }

    fn record(sentence: &str) -> ConvictionRecord {
        ConvictionRecord::restore(
            "Tribunal fictif de Testville".into(),
            NaiveDate::from_ymd_opt(2025, 3, 4).unwrap(),
            vec!["Infraction fictive".into()],
            sentence.into(),
            vec![],
        )
    }

    fn published_version() -> PublishedVersion {
        PublishedVersion {
            person: person(),
            record: record("Peine fictive"),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: last_check(),
            verified_on: last_check(),
        }
    }

    fn waiting_draft() -> DraftVersion {
        DraftVersion {
            person: person(),
            record: record("Peine fictive corrigée"),
            entered_by: "mainteneur".into(),
            revision: 2,
        }
    }

    fn holding(entry: Conviction) -> InMemoryConvictions {
        InMemoryConvictions {
            entries: vec![entry].into(),
            ..InMemoryConvictions::default()
        }
    }

    async fn verify(repository: &InMemoryConvictions, id: i64) -> Result<(), ConvictionEntryError> {
        VerifyConviction::new(repository)
            .execute(ConvictionId(id), today())
            .await
    }

    // [RM CONDAMNATIONS/RM-08]
    #[tokio::test]
    async fn dates_the_verification_of_today() {
        let repository = holding(Conviction::restore(
            ConvictionId(1),
            Some(published_version()),
            None,
            None,
            1,
        ));

        verify(&repository, 1).await.unwrap();

        let stored = repository.stored();
        assert_eq!(
            stored[0].published(),
            Some(&PublishedVersion {
                verified_on: today(),
                ..published_version()
            })
        );
        assert!(repository.withdrawals().is_empty());
    }

    // [RM CONDAMNATIONS/RM-08]
    #[tokio::test]
    async fn leaves_a_waiting_correction_untouched() {
        let repository = holding(Conviction::restore(
            ConvictionId(1),
            Some(published_version()),
            Some(waiting_draft()),
            None,
            2,
        ));

        verify(&repository, 1).await.unwrap();

        let stored = repository.stored();
        assert_eq!(
            stored[0].published().map(|version| version.verified_on),
            Some(today())
        );
        assert_eq!(stored[0].draft_version(), Some(&waiting_draft()));
        assert_eq!(stored[0].last_revision(), 2);
    }

    // [RM CONDAMNATIONS/RM-08]
    #[tokio::test]
    async fn refuses_an_entry_never_published() {
        let never_published =
            Conviction::restore(ConvictionId(1), None, Some(waiting_draft()), None, 2);
        let repository = holding(never_published.clone());

        let result = verify(&repository, 1).await;

        assert!(
            matches!(
                result,
                Err(ConvictionEntryError::Domain(ConvictionError::NotPublished))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), vec![never_published]);
    }

    // [RM CONDAMNATIONS/RM-08]
    #[tokio::test]
    async fn fails_not_found_for_an_unknown_entry() {
        let repository = InMemoryConvictions::default();

        let result = verify(&repository, 7).await;

        assert!(
            matches!(result, Err(ConvictionEntryError::NotFound)),
            "{result:?}"
        );
    }
}
