use std::cmp::Reverse;

use crate::application::ports::conviction_repository::{ConvictionRepository, RepositoryError};
use crate::domain::convicted_person::FicheRef;
use crate::domain::conviction::PublishedVersion;

pub struct GetPersonConvictions<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> GetPersonConvictions<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    /// Versions publiées, décision la plus récente d'abord, puis identifiant décroissant.
    pub async fn execute(
        &self,
        fiche: FicheRef,
    ) -> Result<Vec<PublishedVersion>, RepositoryError> {
        let mut entries = self.repository.published_for(&fiche).await?;
        entries.sort_by_key(|entry| {
            let decided_on = entry.published().map(|version| version.record.decided_on());
            Reverse((decided_on, entry.id().0))
        });
        Ok(entries
            .iter()
            .filter_map(|entry| entry.published().cloned())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, ConvictionId, DraftVersion};
    use crate::domain::conviction_record::{ConvictionRecord, OfficialSource, SourceKind};

    fn date(year: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, 3, 1).unwrap()
    }

    fn person(uid: &str, wikidata: &str) -> ConvictedPerson {
        ConvictedPerson::new(
            Some(ActorUid::new(uid.into()).unwrap()),
            None,
            WikidataId::parse(wikidata).unwrap(),
        )
        .unwrap()
    }

    fn record(decided: i32, sentence: &str) -> ConvictionRecord {
        ConvictionRecord::restore(
            "Tribunal fictif de Testville".into(),
            date(decided),
            vec!["infraction fictive".into()],
            sentence.into(),
            vec![OfficialSource::new(
                SourceKind::CourtStatement,
                "https://tribunal.exemple.invalid/communique".into(),
            )
            .unwrap()],
        )
    }

    fn version(uid: &str, wikidata: &str, decided: i32, sentence: &str) -> PublishedVersion {
        PublishedVersion {
            person: person(uid, wikidata),
            record: record(decided, sentence),
            entered_by: "Saisie Fictive".into(),
            reviewed_by: "Relecture Fictive".into(),
            first_published_on: date(2025),
            verified_on: date(2025),
        }
    }

    fn published(id: i64, version: PublishedVersion) -> Conviction {
        Conviction::restore(ConvictionId(id), Some(version), None, None, 1)
    }

    fn draft(id: i64, uid: &str, wikidata: &str) -> Conviction {
        let version = DraftVersion {
            person: person(uid, wikidata),
            record: record(2024, "brouillon"),
            entered_by: "Saisie Fictive".into(),
            revision: 1,
        };
        Conviction::restore(ConvictionId(id), None, Some(version), None, 1)
    }

    fn registry(entries: Vec<Conviction>) -> InMemoryConvictions {
        let deputy = |uid: &str| {
            vec![Fiche {
                kind: FicheKind::Deputy,
                id: uid.into(),
                name: "Personne Fictive".into(),
            }]
        };
        InMemoryConvictions {
            entries: entries.into(),
            people: vec![deputy("PA1"), deputy("PA2")],
            ..Default::default()
        }
    }

    fn fiche(uid: &str) -> FicheRef {
        FicheRef::Actor(ActorUid::new(uid.into()).unwrap())
    }

    // [RM CONDAMNATIONS/RM-07]
    #[tokio::test]
    async fn returns_every_published_entry_latest_decision_first() {
        let oldest = version("PA1", "Q1", 2019, "la plus ancienne");
        let latest_lower_id = version("PA1", "Q1", 2023, "même jour, identifiant 2");
        let latest_higher_id = version("PA1", "Q1", 2023, "même jour, identifiant 3");
        let repository = registry(vec![
            published(2, latest_lower_id.clone()),
            published(1, oldest.clone()),
            published(3, latest_higher_id.clone()),
            published(4, version("PA2", "Q2", 2024, "autre personne")),
            draft(5, "PA1", "Q1"),
        ]);

        let found = GetPersonConvictions::new(&repository)
            .execute(fiche("PA1"))
            .await
            .unwrap();

        assert_eq!(found, vec![latest_higher_id, latest_lower_id, oldest]);
    }

    // [RM CONDAMNATIONS/RM-07]
    #[tokio::test]
    async fn returns_the_published_version_while_a_correction_waits() {
        let current = version("PA1", "Q1", 2022, "version publiée");
        let correction = DraftVersion {
            person: person("PA1", "Q1"),
            record: record(2022, "correction en attente"),
            entered_by: "Saisie Fictive".into(),
            revision: 2,
        };
        let repository = registry(vec![Conviction::restore(
            ConvictionId(1),
            Some(current.clone()),
            Some(correction),
            None,
            2,
        )]);

        let found = GetPersonConvictions::new(&repository)
            .execute(fiche("PA1"))
            .await
            .unwrap();

        assert_eq!(found, vec![current]);
    }

    // [RM CONDAMNATIONS/RM-07]
    #[tokio::test]
    async fn returns_nothing_for_a_person_without_an_entry() {
        let other = version("PA2", "Q2", 2022, "autre personne");
        let repository = registry(vec![published(1, other.clone())]);
        let use_case = GetPersonConvictions::new(&repository);

        let without = use_case.execute(fiche("PA1")).await.unwrap();
        let with = use_case.execute(fiche("PA2")).await.unwrap();

        assert_eq!((without, with), (vec![], vec![other]));
    }

    // [RM CONDAMNATIONS/RM-07]
    #[tokio::test]
    async fn passes_on_a_registry_failure() {
        let repository = InMemoryConvictions {
            unavailable: true,
            ..registry(Vec::new())
        };

        let outcome = GetPersonConvictions::new(&repository)
            .execute(fiche("PA1"))
            .await;

        assert!(
            matches!(outcome, Err(RepositoryError::Database(_))),
            "{outcome:?}"
        );
    }
}
