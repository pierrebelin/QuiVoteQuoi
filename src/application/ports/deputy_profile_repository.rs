use async_trait::async_trait;

use crate::domain::actor::ActorUid;
use crate::domain::deputy::DeputyProfile;
use crate::domain::deputy_roster::DeputyRoster;

pub use super::RepositoryError;

#[async_trait]
pub trait DeputyProfileRepository: Send + Sync {
    /// Parcours d'un depute. `None` si l'acteur est inconnu ou sans mandat de `legislature`.
    async fn load_profile(
        &self,
        uid: &ActorUid,
        legislature: u16,
    ) -> Result<Option<DeputyProfile>, RepositoryError>;

    /// Deputes de `legislature`, mandats termines compris.
    async fn list_deputies(&self, legislature: u16) -> Result<DeputyRoster, RepositoryError>;
}
