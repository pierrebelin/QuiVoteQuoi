//! Fake d'etat du port `DeputyProfileRepository`: des parcours en memoire.

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use crate::domain::actor::ActorUid;
use crate::domain::deputy::DeputyProfile;
use crate::domain::deputy_roster::{DeputyRoster, RosterEntry};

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

    pub fn and_profile(self, profile: DeputyProfile) -> Self {
        self.profiles
            .lock()
            .unwrap()
            .insert(profile.actor().uid().clone(), profile);
        self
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

    async fn list_deputies(&self, legislature: u16) -> Result<DeputyRoster, RepositoryError> {
        let entries = self
            .profiles
            .lock()
            .unwrap()
            .values()
            .filter_map(|profile| {
                RosterEntry::from_records(
                    legislature,
                    profile.actor().clone(),
                    profile.mandates().to_vec(),
                    profile.group_memberships().to_vec(),
                )
            })
            .collect();
        Ok(DeputyRoster::from_entries(legislature, entries))
    }
}
