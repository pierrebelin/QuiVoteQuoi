use chrono::NaiveDate;

use crate::application::ports::conviction_repository::{ConvictionRepository, RepositoryError};
use crate::domain::conviction::ConvictionId;
use crate::domain::conviction_record::ConvictionError;
use crate::domain::conviction_trace::WithdrawalReason;

#[derive(Debug, thiserror::Error)]
pub enum WithdrawConvictionError {
    #[error(transparent)]
    Domain(#[from] ConvictionError),
    #[error("entry: not found")]
    NotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// CU-04 — Retirer une entrée publiée.
pub struct WithdrawConviction<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> WithdrawConviction<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ConvictionId,
        reason: WithdrawalReason,
        today: NaiveDate,
    ) -> Result<(), WithdrawConvictionError> {
        let conviction = self
            .repository
            .load(id)
            .await?
            .ok_or(WithdrawConvictionError::NotFound)?;
        let fiches = match conviction.published() {
            Some(published) => self.repository.fiches_of(&published.person).await?,
            None => Vec::new(),
        };
        let trace = conviction.withdraw(reason, &fiches, today)?;
        if !self.repository.withdraw(id, &trace).await? {
            return Err(WithdrawConvictionError::NotFound);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::ConvictionRecord;
    use crate::domain::conviction_trace::ConvictionTrace;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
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

    fn draft_version() -> DraftVersion {
        DraftVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            revision: 2,
        }
    }

    fn published_entry(id: i64) -> Conviction {
        let published = PublishedVersion {
            person: person(),
            record: record(),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
            verified_on: NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
        };
        Conviction::restore(ConvictionId(id), Some(published), None, None, 1)
    }

    fn holding(entries: Vec<Conviction>) -> InMemoryConvictions {
        InMemoryConvictions {
            entries: entries.into(),
            ..InMemoryConvictions::default()
        }
    }

    fn with_fiche(repository: InMemoryConvictions) -> InMemoryConvictions {
        InMemoryConvictions {
            people: vec![vec![Fiche {
                kind: FicheKind::Deputy,
                id: "PA000001".into(),
                name: "Personne Fictive".into(),
            }]],
            ..repository
        }
    }

    async fn withdraw(
        repository: &InMemoryConvictions,
        reason: WithdrawalReason,
    ) -> Result<(), WithdrawConvictionError> {
        WithdrawConviction::new(repository)
            .execute(ConvictionId(1), reason, today())
            .await
    }

    // [RM CONDAMNATIONS/RM-12]
    #[tokio::test]
    async fn erases_the_entry_and_keeps_the_date_and_reason() {
        let corrected = Conviction::restore(
            ConvictionId(1),
            published_entry(1).published().cloned(),
            Some(draft_version()),
            None,
            2,
        );
        let repository = with_fiche(holding(vec![corrected, published_entry(2)]));

        let result = withdraw(&repository, WithdrawalReason::Annulment).await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(repository.stored(), [published_entry(2)]);
        assert_eq!(
            repository.withdrawals(),
            [ConvictionTrace::Withdrawn {
                on: today(),
                reason: WithdrawalReason::Annulment,
            }]
        );
    }

    // [RM CONDAMNATIONS/RM-12]
    #[tokio::test]
    async fn accepts_out_of_scope_when_no_fiche_remains() {
        let repository = holding(vec![published_entry(1)]);

        let result = withdraw(&repository, WithdrawalReason::OutOfScope).await;

        assert!(result.is_ok(), "{result:?}");
        assert!(repository.stored().is_empty());
        assert_eq!(
            repository.withdrawals(),
            [ConvictionTrace::Withdrawn {
                on: today(),
                reason: WithdrawalReason::OutOfScope,
            }]
        );
    }

    // [RM CONDAMNATIONS/RM-12]
    #[tokio::test]
    async fn refuses_out_of_scope_while_a_fiche_remains() {
        let repository = with_fiche(holding(vec![published_entry(1)]));

        let result = withdraw(&repository, WithdrawalReason::OutOfScope).await;

        assert!(
            matches!(&result, Err(WithdrawConvictionError::Domain(error)) if error.field() == Some("reason")),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [published_entry(1)]);
        assert!(repository.withdrawals().is_empty());
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn refuses_an_entry_never_published() {
        let drafted = || Conviction::restore(ConvictionId(1), None, Some(draft_version()), None, 2);
        let repository = with_fiche(holding(vec![drafted()]));

        let result = withdraw(&repository, WithdrawalReason::Error).await;

        assert!(
            matches!(
                result,
                Err(WithdrawConvictionError::Domain(ConvictionError::NotPublished))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [drafted()]);
        assert!(repository.withdrawals().is_empty());
    }

    // [RM CONDAMNATIONS/RM-12]
    #[tokio::test]
    async fn fails_not_found_for_an_unknown_entry() {
        let repository = InMemoryConvictions::default();

        let result = withdraw(&repository, WithdrawalReason::Error).await;

        assert!(
            matches!(result, Err(WithdrawConvictionError::NotFound)),
            "{result:?}"
        );
        assert!(repository.withdrawals().is_empty());
    }

    // [RM CONDAMNATIONS/RM-12]
    #[tokio::test]
    async fn fails_not_found_when_another_withdrawal_erased_the_entry_meanwhile() {
        let repository = InMemoryConvictions {
            after_load: Some(vec![]).into(),
            ..holding(vec![published_entry(1)])
        };

        let result = withdraw(&repository, WithdrawalReason::Error).await;

        assert!(
            matches!(result, Err(WithdrawConvictionError::NotFound)),
            "{result:?}"
        );
        assert!(repository.withdrawals().is_empty());
    }
}
