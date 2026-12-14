//! Fake d'etat du port `DeputyInitiativeRepository`: des initiatives semees.

use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::deputy_initiative_repository::{
    DeputyAmendment, DeputyDossier, DeputyExplanation, DeputyInitiativeRepository,
    InitiativePage, InitiativePageRequest, RepositoryError,
};
use crate::domain::actor::ActorUid;

#[derive(Default)]
pub struct InMemoryDeputyInitiativeRepository {
    amendments: Mutex<Vec<DeputyAmendment>>,
}

impl InMemoryDeputyInitiativeRepository {
    pub fn with_amendments(amendments: Vec<DeputyAmendment>) -> Self {
        let repository = Self::default();
        *repository.amendments.lock().unwrap() = amendments;
        repository
    }
}

fn page_of<T>(items: Vec<T>) -> InitiativePage<T> {
    let total = items.len() as i64;
    InitiativePage { items, total }
}

#[async_trait]
impl DeputyInitiativeRepository for InMemoryDeputyInitiativeRepository {
    async fn dossiers_of(
        &self,
        _uid: &ActorUid,
        _page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyDossier>, RepositoryError> {
        Ok(page_of(vec![]))
    }

    async fn amendments_of(
        &self,
        _uid: &ActorUid,
        _page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyAmendment>, RepositoryError> {
        Ok(page_of(self.amendments.lock().unwrap().clone()))
    }

    async fn explanations_of(
        &self,
        _uid: &ActorUid,
        _page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyExplanation>, RepositoryError> {
        Ok(page_of(vec![]))
    }
}
