//! Fake d'etat du port `DeputyProfileRepository`: des parcours en memoire.

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use crate::domain::actor::ActorUid;
use crate::domain::deputy::DeputyProfile;

#[derive(Default)]
pub struct InMemoryDeputyProfileRepository {
    profiles: Mutex<HashMap<ActorUid, DeputyProfile>>,
}

impl InMemoryDeputyProfileRepository {
    pub fn with_profile(profile: DeputyProfile) -> Self {
        let repository = Self::default();
        repository
            .profiles
            .lock()
            .unwrap()
            .insert(profile.actor().uid().clone(), profile);
        repository
    }
}

#[async_trait]
impl DeputyProfileRepository for InMemoryDeputyProfileRepository {
    async fn load_profile(
        &self,
        uid: &ActorUid,
        _legislature: u16,
    ) -> Result<Option<DeputyProfile>, RepositoryError> {
        Ok(self.profiles.lock().unwrap().get(uid).cloned())
    }
}
