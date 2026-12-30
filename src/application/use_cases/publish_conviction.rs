use chrono::NaiveDate;

use crate::application::ports::conviction_repository::{ConvictionRepository, RepositoryError};
use crate::domain::conviction::{ConvictionId, Review};
use crate::domain::conviction_record::ConvictionError;

/// Échec d'une opération sur une entrée désignée : publication, contrôle ou rappel.
#[derive(Debug, thiserror::Error)]
pub enum ConvictionEntryError {
    #[error(transparent)]
    Domain(#[from] ConvictionError),
    #[error("entry: not found")]
    NotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// CU-02 — Relire et publier un brouillon.
pub struct PublishConviction<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> PublishConviction<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ConvictionId,
        review: Review,
        today: NaiveDate,
    ) -> Result<(), ConvictionEntryError> {
        let mut conviction = self
            .repository
            .load(id)
            .await?
            .ok_or(ConvictionEntryError::NotFound)?;
        let fiches = match conviction.draft_version() {
            Some(draft) => self.repository.fiches_of(&draft.person).await?,
            None => Vec::new(),
        };
        match conviction.publish(review, &fiches, today)? {
            Some(trace) => {
                self.repository
                    .publish_correction(&conviction, &trace)
                    .await?
            }
            None => self.repository.save(&conviction).await?,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::application::use_cases::correct_conviction::CorrectConviction;
    use crate::application::use_cases::draft_conviction::DraftConvictionCommand;
    use crate::domain::actor::ActorUid;
    use crate::domain::candidate::CandidateId;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::{ConvictionRecord, OfficialSource, SourceKind};
    use crate::domain::conviction_trace::ConvictionTrace;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    }

    fn earlier() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 2, 1).unwrap()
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
            vec![OfficialSource::new(
                SourceKind::CourtStatement,
                "https://tribunal.exemple.invalid/communique".into(),
            )
            .unwrap()],
        )
    }

    fn draft_version(revision: u32) -> DraftVersion {
        DraftVersion {
            person: person(),
            record: record("Peine fictive relue"),
            entered_by: "mainteneur".into(),
            revision,
        }
    }

    fn drafted_entry() -> Conviction {
        Conviction::restore(ConvictionId(1), None, Some(draft_version(2)), None, 2)
    }

    fn published_version(sentence: &str, first_published_on: NaiveDate) -> PublishedVersion {
        PublishedVersion {
            person: person(),
            record: record(sentence),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on,
            verified_on: today(),
        }
    }

    fn holding(entry: Conviction) -> InMemoryConvictions {
        InMemoryConvictions {
            entries: vec![entry].into(),
            people: vec![vec![Fiche {
                kind: FicheKind::Deputy,
                id: "PA000001".into(),
                name: "Personne Fictive".into(),
            }]],
            ..InMemoryConvictions::default()
        }
    }

    fn review() -> Review {
        Review {
            definitive: true,
            sources_name_person: true,
            right_person: true,
            revision: 2,
            reviewer: "relecteur".into(),
        }
    }

    async fn publish(
        repository: &InMemoryConvictions,
        review: Review,
    ) -> Result<(), ConvictionEntryError> {
        PublishConviction::new(repository)
            .execute(ConvictionId(1), review, today())
            .await
    }

    async fn assert_refused_on(review: Review, field: &str) {
        let repository = holding(drafted_entry());

        let result = publish(&repository, review).await;

        assert!(
            matches!(&result, Err(ConvictionEntryError::Domain(error)) if error.field() == Some(field)),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [drafted_entry()]);
    }

    // [RM CONDAMNATIONS/RM-01]
    #[tokio::test]
    async fn publishes_a_reviewed_draft_verified_today() {
        let repository = holding(drafted_entry());

        let result = publish(&repository, review()).await;

        assert!(result.is_ok(), "{result:?}");
        let stored = repository.stored();
        let published = stored[0].published().expect("published version");
        assert_eq!(published.person, person());
        assert_eq!(published.record, record("Peine fictive relue"));
        assert_eq!(published.entered_by, "mainteneur");
        assert_eq!(published.verified_on, today());
        assert_eq!(stored[0].draft_version(), None);
        assert_eq!(stored[0].last_revision(), 2);
    }

    // [RM CONDAMNATIONS/RM-02]
    #[tokio::test]
    async fn records_the_reviewer_and_the_first_publication_date() {
        let corrected = Conviction::restore(
            ConvictionId(1),
            Some(published_version("Peine fictive initiale", earlier())),
            Some(draft_version(2)),
            None,
            2,
        );

        for (entry, first_published_on) in [(drafted_entry(), today()), (corrected, earlier())] {
            let repository = holding(entry);

            let result = publish(&repository, review()).await;

            assert!(result.is_ok(), "{result:?}");
            assert_eq!(
                repository.stored()[0].published(),
                Some(&published_version("Peine fictive relue", first_published_on))
            );
        }
    }

    // [RM CONDAMNATIONS/RM-02]
    #[tokio::test]
    async fn refuses_when_the_conviction_is_not_confirmed_final() {
        let unconfirmed = Review {
            definitive: false,
            ..review()
        };

        assert_refused_on(unconfirmed, "definitive").await;
    }

    // [RM CONDAMNATIONS/RM-02]
    #[tokio::test]
    async fn refuses_when_the_sources_are_not_confirmed() {
        let unconfirmed = Review {
            sources_name_person: false,
            ..review()
        };

        assert_refused_on(unconfirmed, "sources_name_person").await;
    }

    // [RM CONDAMNATIONS/RM-02]
    #[tokio::test]
    async fn refuses_when_the_person_is_not_confirmed() {
        let unconfirmed = Review {
            right_person: false,
            ..review()
        };

        assert_refused_on(unconfirmed, "right_person").await;
    }

    // [RM CONDAMNATIONS/RM-02]
    #[tokio::test]
    async fn refuses_a_review_of_an_older_revision() {
        let outdated = Review {
            revision: 1,
            ..review()
        };

        assert_refused_on(outdated, "revision").await;
    }

    // [RM CONDAMNATIONS/RM-02]
    #[tokio::test]
    async fn refuses_a_review_without_a_reviewer() {
        let unsigned = Review {
            reviewer: "  ".into(),
            ..review()
        };

        assert_refused_on(unsigned, "reviewer").await;
    }

    // [RM CONDAMNATIONS/RM-04]
    #[tokio::test]
    async fn refuses_a_person_who_lost_every_fiche() {
        let repository = InMemoryConvictions {
            people: Vec::new(),
            ..holding(drafted_entry())
        };

        let result = publish(&repository, review()).await;

        assert!(
            matches!(
                result,
                Err(ConvictionEntryError::Domain(ConvictionError::MissingFiche))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [drafted_entry()]);
    }

    // [RM CONDAMNATIONS/RM-01]
    #[tokio::test]
    async fn refuses_an_entry_without_a_draft() {
        let published = || {
            Conviction::restore(
                ConvictionId(1),
                Some(published_version("Peine fictive initiale", earlier())),
                None,
                None,
                2,
            )
        };
        let repository = holding(published());

        let result = publish(&repository, review()).await;

        assert!(
            matches!(
                result,
                Err(ConvictionEntryError::Domain(ConvictionError::NoDraft))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [published()]);
    }

    // [RM CONDAMNATIONS/RM-01]
    #[tokio::test]
    async fn keeps_the_draft_after_a_refusal() {
        let repository = holding(drafted_entry());
        let unconfirmed = Review {
            sources_name_person: false,
            ..review()
        };

        let refused = publish(&repository, unconfirmed).await;
        let kept = repository.stored();
        let accepted = publish(&repository, review()).await;

        assert!(refused.is_err(), "{refused:?}");
        assert_eq!(kept, [drafted_entry()]);
        assert!(accepted.is_ok(), "{accepted:?}");
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn replaces_the_published_version_and_traces_only_the_date() {
        let repository = holding(Conviction::restore(
            ConvictionId(1),
            Some(published_version("Peine fictive initiale", earlier())),
            Some(draft_version(2)),
            None,
            2,
        ));

        let result = publish(&repository, review()).await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(
            repository.stored(),
            [Conviction::restore(
                ConvictionId(1),
                Some(published_version("Peine fictive relue", earlier())),
                None,
                None,
                2,
            )]
        );
        assert_eq!(
            repository.withdrawals(),
            [ConvictionTrace::Corrected { on: today() }]
        );
    }

    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn keeps_the_first_publication_date_of_a_corrected_entry() {
        let repository = holding(drafted_entry());
        let first = PublishConviction::new(&repository)
            .execute(ConvictionId(1), review(), earlier())
            .await;
        assert!(first.is_ok(), "{first:?}");
        assert!(repository.withdrawals().is_empty());
        let correction = DraftConvictionCommand {
            actor_uid: Some("PA000001".into()),
            candidate_id: None,
            wikidata_id: "Q42".into(),
            court: "Tribunal fictif de Testville".into(),
            decided_on: NaiveDate::from_ymd_opt(2025, 3, 4),
            offences: vec!["Infraction fictive".into()],
            sentence: "Peine fictive corrigée".into(),
            sources: vec![(
                "court_statement".into(),
                "https://tribunal.exemple.invalid/communique".into(),
            )],
            reminder_on: None,
            author: "mainteneur".into(),
            duplicate_confirmed: false,
        };
        let corrected = CorrectConviction::new(&repository)
            .execute(ConvictionId(1), correction, today())
            .await;
        assert!(corrected.is_ok(), "{corrected:?}");

        let result = publish(
            &repository,
            Review {
                revision: 3,
                ..review()
            },
        )
        .await;

        assert!(result.is_ok(), "{result:?}");
        assert_eq!(
            repository.stored()[0].published(),
            Some(&published_version("Peine fictive corrigée", earlier()))
        );
        assert_eq!(
            repository.withdrawals(),
            [ConvictionTrace::Corrected { on: today() }]
        );
    }

    // [RM CONDAMNATIONS/RM-01]
    #[tokio::test]
    async fn fails_not_found_for_an_unknown_entry() {
        let repository = InMemoryConvictions::default();

        let result = publish(&repository, review()).await;

        assert!(
            matches!(result, Err(ConvictionEntryError::NotFound)),
            "{result:?}"
        );
        assert!(repository.stored().is_empty());
    }

    // Correction préparée sur la version d'avant, enregistrée après la publication d'une autre.
    // [RM CONDAMNATIONS/RM-09]
    #[tokio::test]
    async fn refuses_a_correction_that_drops_a_fiche_published_meanwhile() {
        let with_candidacy = PublishedVersion {
            person: ConvictedPerson::new(
                Some(ActorUid::new("PA000001".into()).unwrap()),
                Some(CandidateId::new("personne-fictive".into()).unwrap()),
                WikidataId::parse("Q42").unwrap(),
            )
            .unwrap(),
            ..published_version("Peine fictive initiale", earlier())
        };
        let entry = Conviction::restore(
            ConvictionId(1),
            Some(with_candidacy),
            Some(draft_version(2)),
            None,
            2,
        );
        let repository = holding(entry.clone());

        let result = publish(&repository, review()).await;

        assert!(
            matches!(
                result,
                Err(ConvictionEntryError::Domain(
                    ConvictionError::DifferentPerson
                ))
            ),
            "{result:?}"
        );
        assert_eq!(repository.stored(), [entry]);
        assert!(repository.withdrawals().is_empty());
    }
}
