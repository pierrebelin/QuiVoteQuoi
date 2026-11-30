use crate::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use crate::domain::actor::ActorUid;
use crate::domain::deputy::DeputyProfile;
use crate::domain::legislature::CURRENT_LEGISLATURE;

/// Parcours d'un depute: mandats du plus recent au plus ancien.
pub struct GetDeputyProfile<'a> {
    repository: &'a dyn DeputyProfileRepository,
}

impl<'a> GetDeputyProfile<'a> {
    pub fn new(repository: &'a dyn DeputyProfileRepository) -> Self {
        Self { repository }
    }

    /// Identifiant vide ou blanc, ou acteur inconnu: aucune fiche, jamais de
    /// recherche par nom (ACTEURS RM-04).
    pub async fn execute(&self, uid: &str) -> Result<Option<DeputyProfile>, RepositoryError> {
        let Ok(uid) = ActorUid::new(uid.trim().to_string()) else {
            return Ok(None);
        };
        self.repository.load_profile(&uid, CURRENT_LEGISLATURE).await
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::fakes::fixtures::date;
    use crate::domain::actor::{Actor, ActorRole, ActorUid};
    use crate::domain::deputy::{DeputyMandate, MandateUid, NewDeputyMandate};

    const LEGISLATURE: u16 = 17;

    fn mandate(uid: &str, legislature: u16, took_office: chrono::NaiveDate) -> DeputyMandate {
        DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new(uid.into()).unwrap(),
            actor_uid: ActorUid::new("PA111111".into()).unwrap(),
            legislature,
            constituency: None,
            took_office: Some(took_office),
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        })
    }

    fn repository() -> InMemoryDeputyProfileRepository {
        let actor = Actor::new(
            ActorUid::new("PA111111".into()).unwrap(),
            Some("M.".into()),
            "Jean".into(),
            "Dupont".into(),
            ActorRole::Deputy,
        )
        .unwrap();
        let mandates = vec![
            mandate("OLD", 16, date(2022, 6, 22)),
            mandate("NEW", 17, date(2024, 7, 8)),
            mandate("MID", 17, date(2024, 7, 1)),
        ];
        let profile = DeputyProfile::from_records(
            actor,
            LEGISLATURE,
            None,
            mandates,
            vec![],
            vec![],
            HashMap::new(),
        )
        .unwrap();
        InMemoryDeputyProfileRepository::with_profile(profile)
    }

    #[tokio::test]
    async fn returns_the_profile_with_mandates_from_the_most_recent() {
        let repository = repository();

        let profile = GetDeputyProfile::new(&repository)
            .execute("PA111111")
            .await
            .unwrap()
            .expect("profile");

        let uids: Vec<&str> = profile.mandates().iter().map(|m| m.uid().as_str()).collect();
        assert_eq!(uids, vec!["NEW", "MID", "OLD"]);
    }

    #[tokio::test]
    async fn returns_no_profile_for_an_unknown_deputy() {
        let repository = repository();

        let profile = GetDeputyProfile::new(&repository)
            .execute("PA999999")
            .await
            .unwrap();

        assert!(profile.is_none());
    }

    #[tokio::test]
    async fn returns_no_profile_for_a_blank_uid() {
        let repository = repository();

        let profile = GetDeputyProfile::new(&repository)
            .execute("   ")
            .await
            .unwrap();

        assert!(profile.is_none());
    }
}
