use crate::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use crate::domain::deputy_roster::DeputyRoster;
use crate::domain::legislature::CURRENT_LEGISLATURE;

/// Liste des deputes de la legislature courante, mandats termines compris.
pub struct ListDeputies<'a> {
    repository: &'a dyn DeputyProfileRepository,
}

impl<'a> ListDeputies<'a> {
    pub fn new(repository: &'a dyn DeputyProfileRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(&self) -> Result<DeputyRoster, RepositoryError> {
        self.repository.list_deputies(CURRENT_LEGISLATURE).await
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::fakes::fixtures::date;
    use crate::domain::actor::{Actor, ActorRole, ActorUid};
    use crate::domain::deputy::{DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate};

    fn mandate(uid: &str, legislature: u16, ended: Option<chrono::NaiveDate>) -> DeputyMandate {
        DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new(uid.into()).unwrap(),
            actor_uid: ActorUid::new("PA111111".into()).unwrap(),
            legislature,
            constituency: None,
            took_office: Some(date(2024, 7, 8)),
            ended,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        })
    }

    fn profile(uid: &str, legislature: u16, mandates: Vec<DeputyMandate>) -> DeputyProfile {
        let actor = Actor::new(
            ActorUid::new(uid.into()).unwrap(),
            Some("M.".into()),
            "Jean".into(),
            "Dupont".into(),
            ActorRole::Deputy,
        )
        .unwrap();
        DeputyProfile::from_records(
            actor,
            legislature,
            None,
            mandates,
            vec![],
            vec![],
            HashMap::new(),
        )
        .unwrap()
    }

    fn uids(roster: &DeputyRoster) -> Vec<&str> {
        roster
            .entries()
            .iter()
            .map(|e| e.actor().uid().as_str())
            .collect()
    }

    #[tokio::test]
    async fn should_list_every_deputy_of_the_current_legislature_when_some_mandates_have_ended() {
        let repository = InMemoryDeputyProfileRepository::with_profile(profile(
            "PA1",
            17,
            vec![mandate("M1", 17, Some(date(2025, 1, 5)))],
        ))
        .and_profile(profile("PA2", 17, vec![mandate("M2", 17, None)]));

        let roster = ListDeputies::new(&repository).execute().await.unwrap();

        assert_eq!(uids(&roster), vec!["PA1", "PA2"]);
    }

    #[tokio::test]
    async fn should_leave_out_a_deputy_when_their_mandates_belong_to_an_older_legislature() {
        let repository = InMemoryDeputyProfileRepository::with_profile(profile(
            "PA1",
            16,
            vec![mandate("M1", 16, None)],
        ))
        .and_profile(profile("PA2", 17, vec![mandate("M2", 17, None)]));

        let roster = ListDeputies::new(&repository).execute().await.unwrap();

        assert_eq!(uids(&roster), vec!["PA2"]);
    }
}
