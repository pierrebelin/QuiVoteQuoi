use chrono::NaiveDate;

use crate::application::ports::conviction_repository::{
    ConvictionListing, ConvictionRepository, RepositoryError,
};

/// Entrée de la liste et ce qu'elle demande de contrôler.
#[derive(Debug, PartialEq)]
pub struct ListedConviction {
    pub listing: ConvictionListing,
    pub verification_due: bool,
    pub reminder_due: bool,
    pub without_fiche: bool,
}

/// Liste d'administration : toutes les entrées, brouillons compris.
pub struct ListConvictions<'a> {
    repository: &'a dyn ConvictionRepository,
}

impl<'a> ListConvictions<'a> {
    pub fn new(repository: &'a dyn ConvictionRepository) -> Self {
        Self { repository }
    }

    /// Brouillons jamais publiés en tête, puis les entrées à revérifier, les autres entrées
    /// signalées et le reste, chaque groupe de la vérification la plus ancienne à la plus
    /// récente.
    pub async fn execute(
        &self,
        today: NaiveDate,
    ) -> Result<Vec<ListedConviction>, RepositoryError> {
        let mut listed: Vec<ListedConviction> = self
            .repository
            .list()
            .await?
            .into_iter()
            .map(|listing| ListedConviction {
                verification_due: listing.conviction.verification_due(today),
                reminder_due: listing.conviction.reminder_due(today),
                without_fiche: listing.conviction.lacks_a_fiche(&listing.fiches),
                listing,
            })
            .collect();
        listed.sort_by_key(|entry| {
            let verified_on = entry
                .listing
                .conviction
                .published()
                .map(|version| version.verified_on);
            (
                verified_on.is_some(),
                !entry.verification_due,
                !(entry.reminder_due || entry.without_fiche),
                verified_on,
            )
        });
        Ok(listed)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::application::use_cases::conviction_fakes::InMemoryConvictions;
    use crate::domain::actor::ActorUid;
    use crate::domain::candidate::CandidateId;
    use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
    use crate::domain::conviction::{Conviction, ConvictionId, DraftVersion, PublishedVersion};
    use crate::domain::conviction_record::ConvictionRecord;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn today() -> NaiveDate {
        day(2026, 12, 30)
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

    fn draft_of(person: ConvictedPerson) -> DraftVersion {
        DraftVersion {
            person,
            record: record(),
            entered_by: "mainteneur".into(),
            revision: 1,
        }
    }

    fn drafted_entry() -> Conviction {
        let draft = draft_of(person("PA000001", "Q42"));
        Conviction::restore(ConvictionId(1), None, Some(draft), None, 1)
    }

    fn published_version(verified_on: NaiveDate) -> PublishedVersion {
        PublishedVersion {
            person: person("PA000002", "Q7"),
            record: record(),
            entered_by: "mainteneur".into(),
            reviewed_by: "relecteur".into(),
            first_published_on: day(2026, 6, 15),
            verified_on,
        }
    }

    fn published_as(
        id: i64,
        verified_on: NaiveDate,
        reminder_on: Option<NaiveDate>,
    ) -> Conviction {
        let published = published_version(verified_on);
        Conviction::restore(ConvictionId(id), Some(published), None, reminder_on, 1)
    }

    fn published_entry() -> Conviction {
        published_as(2, day(2026, 6, 15), None)
    }

    fn with_fiche_of_the_published_person(entries: Vec<Conviction>) -> InMemoryConvictions {
        let repository = InMemoryConvictions {
            people: vec![vec![fiche(FicheKind::GovernmentMember, "PA000002")]],
            ..InMemoryConvictions::default()
        };
        repository.entries.lock().unwrap().extend(entries);
        repository
    }

    /// Par entrée : identifiant, à revérifier, rappel atteint, sans fiche.
    async fn flags(repository: &InMemoryConvictions) -> Vec<(i64, bool, bool, bool)> {
        ListConvictions::new(repository)
            .execute(today())
            .await
            .unwrap()
            .into_iter()
            .map(|entry| {
                (
                    entry.listing.conviction.id().0,
                    entry.verification_due,
                    entry.reminder_due,
                    entry.without_fiche,
                )
            })
            .collect()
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

        let listed: Vec<ConvictionListing> = ListConvictions::new(&repository)
            .execute(today())
            .await
            .unwrap()
            .into_iter()
            .map(|entry| entry.listing)
            .collect();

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

    // [RM CONDAMNATIONS/RM-08]
    #[tokio::test]
    async fn flags_an_entry_verified_more_than_seven_days_ago() {
        let repository =
            with_fiche_of_the_published_person(vec![published_as(2, day(2026, 12, 22), None)]);

        let listed = flags(&repository).await;

        assert_eq!(listed, [(2, true, false, false)]);
    }

    // [RM CONDAMNATIONS/RM-08]
    #[tokio::test]
    async fn does_not_flag_an_entry_verified_seven_days_ago() {
        let repository =
            with_fiche_of_the_published_person(vec![published_as(2, day(2026, 12, 23), None)]);

        let listed = flags(&repository).await;

        assert_eq!(listed, [(2, false, false, false)]);
    }

    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn flags_a_reminder_reached_today_even_when_recently_verified() {
        let repository = with_fiche_of_the_published_person(vec![published_as(
            2,
            today(),
            Some(today()),
        )]);

        let listed = flags(&repository).await;

        assert_eq!(listed, [(2, false, true, false)]);
    }

    // [RM CONDAMNATIONS/RM-12]
    #[tokio::test]
    async fn flags_a_published_entry_whose_person_has_no_fiche() {
        let repository = InMemoryConvictions::default();
        repository
            .entries
            .lock()
            .unwrap()
            .push(published_as(2, today(), None));

        let listed = flags(&repository).await;

        assert_eq!(listed, [(2, false, false, true)]);
    }

    // [RM CONDAMNATIONS/RM-12]
    #[tokio::test]
    async fn flags_a_missing_fiche_even_when_a_waiting_correction_adds_one() {
        let corrected_person = ConvictedPerson::new(
            Some(ActorUid::new("PA000002".into()).unwrap()),
            Some(CandidateId::new("personne-fictive".into()).unwrap()),
            WikidataId::parse("Q7").unwrap(),
        )
        .unwrap();
        let repository = InMemoryConvictions {
            people: vec![vec![fiche(FicheKind::Candidate, "personne-fictive")]],
            ..InMemoryConvictions::default()
        };
        repository.entries.lock().unwrap().push(Conviction::restore(
            ConvictionId(2),
            Some(published_version(today())),
            Some(draft_of(corrected_person)),
            None,
            2,
        ));

        let listed = flags(&repository).await;

        assert_eq!(listed, [(2, false, false, true)]);
    }

    // [RM CONDAMNATIONS/RM-08]
    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn never_flags_a_draft() {
        let repository = InMemoryConvictions::default();
        repository
            .entries
            .lock()
            .unwrap()
            .push(Conviction::restore(
                ConvictionId(1),
                None,
                Some(draft_of(person("PA000001", "Q42"))),
                Some(day(2026, 1, 1)),
                1,
            ));

        let listed = flags(&repository).await;

        assert_eq!(listed, [(1, false, false, false)]);
    }

    // [RM CONDAMNATIONS/RM-08]
    #[tokio::test]
    async fn puts_the_oldest_verification_first() {
        let repository = with_fiche_of_the_published_person(vec![
            published_as(2, day(2026, 12, 28), None),
            published_as(3, day(2026, 11, 2), None),
            drafted_entry(),
            published_as(4, day(2026, 12, 1), None),
        ]);

        let order: Vec<i64> = flags(&repository)
            .await
            .into_iter()
            .map(|(id, ..)| id)
            .collect();

        assert_eq!(order, [1, 3, 4, 2]);
    }

    // [RM CONDAMNATIONS/RM-08]
    // [RM CONDAMNATIONS/RM-13]
    #[tokio::test]
    async fn puts_overdue_entries_then_other_flagged_entries_before_the_rest() {
        let mut unlisted = published_version(today());
        unlisted.person = person("PA000009", "Q9");
        let repository = with_fiche_of_the_published_person(vec![
            published_as(2, day(2026, 12, 27), None),
            published_as(3, day(2026, 12, 29), Some(today())),
            Conviction::restore(ConvictionId(4), Some(unlisted), None, None, 1),
            published_as(5, day(2026, 12, 1), None),
        ]);

        let order: Vec<i64> = flags(&repository)
            .await
            .into_iter()
            .map(|(id, ..)| id)
            .collect();

        assert_eq!(order, [5, 3, 4, 2]);
    }
}
