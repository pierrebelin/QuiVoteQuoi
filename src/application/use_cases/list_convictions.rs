use crate::application::ports::conviction_repository::{
    ConvictionListing, ConvictionRepository, RepositoryError,
};

/// Liste d'administration : toutes les entrées, brouillons compris.
pub struct ListConvictions<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> ListConvictions<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(&self) -> Result<Vec<ConvictionListing>, RepositoryError> {
        self.repository.list().await
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, ConvictionId, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::ConvictionRecord;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn fiche(kind: FicheKind, id: &str) -> Fiche {
        Fiche {
            kind,
            id: id.into(),
            name: "Personne Fictive".into(),
        }
    }

    fn person(uid: &str, wikidata: &str) -> ConvictedPerson {
        ConvictedPerson::new(
            Some(ActorUid::new(uid.into()).unwrap()),
            None,
            WikidataId::parse(wikidata).unwrap(),
        )
        .unwrap()
    }

    fn record() -> ConvictionRecord {
        ConvictionRecord::restore(
            "Tribunal fictif de Testville".into(),
            day(2025, 3, 4),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            Vec::new(),
        )
    }

    fn drafted_entry() -> Conviction {
        let draft = DraftVersion {
            person: person("PA000001", "Q42"),
            record: record(),
            entered_by: "mainteneur".into(),
            revision: 1,
        };
        Conviction::restore(ConvictionId(1), None, Some(draft), None, 1)
    }

    fn published_entry() -> Conviction {
        let published = PublishedVersion {
            person: person("PA000002", "Q7"),
            record: record(),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: day(2026, 6, 15),
            verified_on: day(2026, 6, 15),
        };
        Conviction::restore(ConvictionId(2), Some(published), None, None, 1)
    }

    // [RM CONDAMNATIONS/RM-11]
    #[tokio::test]
    async fn returns_every_entry_with_its_fiches() {
        let deputy_and_candidate = vec![
            fiche(FicheKind::Deputy, "PA000001"),
            fiche(FicheKind::Candidate, "personne-fictive"),
        ];
        let minister = vec![fiche(FicheKind::GovernmentMember, "PA000002")];
        let repository = InMemoryConvictions {
            people: vec![deputy_and_candidate.clone(), minister.clone()],
            ..InMemoryConvictions::default()
        };
        repository
            .entries
            .lock()
            .unwrap()
            .extend([drafted_entry(), published_entry()]);

        let listed = ListConvictions::new(&repository).execute().await.unwrap();

        assert_eq!(
            listed,
            [
                ConvictionListing {
                    conviction: drafted_entry(),
                    fiches: deputy_and_candidate,
                },
                ConvictionListing {
                    conviction: published_entry(),
                    fiches: minister,
                },
            ]
        );
    }
}
