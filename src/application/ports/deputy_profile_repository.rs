use async_trait::async_trait;

use crate::domain::actor::ActorUid;
use crate::domain::deputy::DeputyProfile;

pub use super::RepositoryError;

#[async_trait]
pub trait DeputyProfileRepository: Send + Sync {
    /// Parcours d'un depute. `None` si l'acteur est inconnu ou sans mandat de `legislature`.
    async fn load_profile(
        &self,
        uid: &ActorUid,
        legislature: u16,
    ) -> Result<Option<DeputyProfile>, RepositoryError>;
}
