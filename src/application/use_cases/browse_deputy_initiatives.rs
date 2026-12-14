use crate::application::ports::deputy_initiative_repository::{
    DeputyAmendment, DeputyDossier, DeputyExplanation, DeputyInitiativeRepository, InitiativePage,
    InitiativePageRequest,
    RepositoryError,
};
use crate::application::ports::deputy_profile_repository::DeputyProfileRepository;
use crate::domain::actor::ActorUid;
use crate::domain::legislature::CURRENT_LEGISLATURE;

/// Initiatives d'un depute de la legislature, par nature.
pub struct BrowseDeputyInitiatives<'a> {
    profiles: &'a dyn DeputyProfileRepository,
    initiatives: &'a dyn DeputyInitiativeRepository,
}

impl<'a> BrowseDeputyInitiatives<'a> {
    pub fn new(
        profiles: &'a dyn DeputyProfileRepository,
        initiatives: &'a dyn DeputyInitiativeRepository,
    ) -> Self {
        Self {
            profiles,
            initiatives,
        }
    }

    /// Identifiant blanc, ou acteur sans mandat de la legislature: `None`, avant
    /// toute lecture d'initiative (RM-01, RM-02).
    async fn in_scope(&self, uid: &str) -> Result<Option<ActorUid>, RepositoryError> {
        let Ok(uid) = ActorUid::new(uid.trim().to_string()) else {
            return Ok(None);
        };
        let profile = self.profiles.load_profile(&uid, CURRENT_LEGISLATURE).await?;
        Ok(profile.map(|_| uid))
    }

    pub async fn execute_dossiers(
        &self,
        uid: &str,
        page: InitiativePageRequest,
    ) -> Result<Option<InitiativePage<DeputyDossier>>, RepositoryError> {
        match self.in_scope(uid).await? {
            Some(uid) => Ok(Some(self.initiatives.dossiers_of(&uid, &page).await?)),
            None => Ok(None),
        }
    }

    pub async fn execute_amendments(
        &self,
        uid: &str,
        page: InitiativePageRequest,
    ) -> Result<Option<InitiativePage<DeputyAmendment>>, RepositoryError> {
        match self.in_scope(uid).await? {
            Some(uid) => Ok(Some(self.initiatives.amendments_of(&uid, &page).await?)),
            None => Ok(None),
        }
    }

    pub async fn execute_explanations(
        &self,
        uid: &str,
        page: InitiativePageRequest,
    ) -> Result<Option<InitiativePage<DeputyExplanation>>, RepositoryError> {
        match self.in_scope(uid).await? {
            Some(uid) => Ok(Some(self.initiatives.explanations_of(&uid, &page).await?)),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::application::use_cases::fakes::deputy_initiative_repository::InMemoryDeputyInitiativeRepository;
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::fakes::fixtures::date;
    use crate::domain::actor::{Actor, ActorRole, ActorUid};
    use crate::domain::amendment::{GroupOrigin, SignatoryRole};
    use crate::domain::deputy::{
        DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate, PublishedGroup,
    };

    fn profiles() -> InMemoryDeputyProfileRepository {
        let actor = Actor::new(
            ActorUid::new("PA111111".into()).unwrap(),
            Some("M.".into()),
            "Jean".into(),
            "Dupont".into(),
            ActorRole::Deputy,
        )
        .unwrap();
        let mandate = DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new("M1".into()).unwrap(),
            actor_uid: ActorUid::new("PA111111".into()).unwrap(),
            legislature: 17,
            constituency: None,
            took_office: Some(date(2024, 7, 8)),
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        });
        let profile = DeputyProfile::from_records(
            actor,
            17,
            None,
            vec![mandate],
            vec![],
            vec![],
            HashMap::new(),
        )
        .unwrap();
        InMemoryDeputyProfileRepository::with_profile(profile)
    }

    fn amendment(uid: &str) -> DeputyAmendment {
        DeputyAmendment {
            amendment_uid: uid.to_string(),
            number: "12".to_string(),
            deposited_on: Some(date(2025, 3, 4)),
            role: SignatoryRole::Author,
            target_title: "Projet de loi de finances".to_string(),
            fate_label: "Adopte".to_string(),
            deputy_group: PublishedGroup::Unpublished,
            deputy_group_origin: GroupOrigin::Unknown,
            author: None,
        }
    }

    #[tokio::test]
    async fn should_return_the_amendment_page_when_the_deputy_is_of_the_legislature() {
        let initiatives = InMemoryDeputyInitiativeRepository::with_amendments(vec![amendment(
            "AMANR5L17PO59047BTC1376P0D1N000005",
        )]);

        let page = BrowseDeputyInitiatives::new(&profiles(), &initiatives)
            .execute_amendments("PA111111", InitiativePageRequest::new(17, 1, 20))
            .await
            .unwrap()
            .expect("page");

        assert_eq!(page.total, 1);
        assert_eq!(page.items.len(), 1);
        assert_eq!(
            page.items[0].amendment_uid,
            "AMANR5L17PO59047BTC1376P0D1N000005"
        );
    }

    #[tokio::test]
    async fn should_return_an_empty_page_when_the_deputy_has_no_initiative_of_that_kind() {
        let initiatives = InMemoryDeputyInitiativeRepository::default();

        let page = BrowseDeputyInitiatives::new(&profiles(), &initiatives)
            .execute_amendments("PA111111", InitiativePageRequest::new(17, 1, 20))
            .await
            .unwrap()
            .expect("page");

        assert_eq!(page.total, 0);
        assert!(page.items.is_empty());
    }

    #[tokio::test]
    async fn should_return_none_when_the_uid_is_not_a_deputy_of_the_legislature() {
        let initiatives =
            InMemoryDeputyInitiativeRepository::with_amendments(vec![amendment("AMX")]);

        let unknown = BrowseDeputyInitiatives::new(&profiles(), &initiatives)
            .execute_amendments("PA999999", InitiativePageRequest::new(17, 1, 20))
            .await
            .unwrap();
        let blank = BrowseDeputyInitiatives::new(&profiles(), &initiatives)
            .execute_amendments("   ", InitiativePageRequest::new(17, 1, 20))
            .await
            .unwrap();

        assert!(unknown.is_none());
        assert!(blank.is_none());
    }
}
