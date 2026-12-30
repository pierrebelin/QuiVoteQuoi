use super::draft_conviction::DraftConvictionError;
use crate::application::ports::conviction_repository::ConvictionRepository;
use crate::domain::conviction::ConvictionId;
use crate::domain::conviction_record::ConvictionError;

/// CU-01 — Abandonner un brouillon.
pub struct AbandonConvictionDraft<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> AbandonConvictionDraft<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: ConvictionId) -> Result<(), DraftConvictionError> {
        let conviction = self
            .repository
            .load(id)
            .await?
            .ok_or(DraftConvictionError::NotFound)?;
        if conviction.published().is_some() {
            return Err(ConvictionError::AlreadyPublished.into());
        }
        self.repository.erase_draft(id).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::convicted_person::{ConvictedPerson, WikidataId};
    use crate::domain::conviction::{Conviction, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::{ConvictionRecord, OfficialSource, SourceKind};

    fn date(year: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, 3, 4).unwrap()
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
            date(2025),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            vec![OfficialSource::new(
                SourceKind::CourtStatement,
                "https://tribunal.exemple.invalid/communique".into(),
            )
            .unwrap()],
        )
    }

    fn drafted_entry(id: i64) -> Conviction {
        let draft = DraftVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            revision: 1,
        };
        Conviction::restore(ConvictionId(id), None, Some(draft), None, 1)
    }

    fn published_entry() -> Conviction {
        let published = PublishedVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: date(2026),
            verified_on: date(2026),
        };
        Conviction::restore(ConvictionId(1), Some(published), None, None, 1)
    }

    fn holding(entries: Vec<Conviction>) -> InMemoryConvictions {
        InMemoryConvictions {
            entries: entries.into(),
            ..InMemoryConvictions::default()
        }
    }

    async fn abandon(
        repository: &InMemoryConvictions,
        id: i64,
    ) -> Result<(), DraftConvictionError> {
        AbandonConvictionDraft::new(repository)
            .execute(ConvictionId(id))
            .await
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn erases_a_draft_never_published() {
        let repository = holding(vec![drafted_entry(1), drafted_entry(2)]);

        let result = abandon(&repository, 1).await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(repository.stored(), [drafted_entry(2)]);
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn fails_not_found_for_an_unknown_entry() {
        let repository = holding(vec![drafted_entry(1)]);

        let result = abandon(&repository, 2).await;

        assert!(
            matches!(result, Err(DraftConvictionError::NotFound)),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [drafted_entry(1)]);
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn refuses_an_entry_already_published() {
        let repository = holding(vec![published_entry()]);

        let result = abandon(&repository, 1).await;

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
