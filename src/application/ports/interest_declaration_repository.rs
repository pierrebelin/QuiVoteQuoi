use async_trait::async_trait;

pub use super::RepositoryError;
use crate::domain::actor::ActorUid;
use crate::domain::interest_declaration::DeclarantRecord;

#[async_trait]
pub trait InterestDeclarationRepository: Send + Sync {
    async fn load_all(&self) -> Result<Vec<DeclarantRecord>, RepositoryError>;

    async fn load_for(&self, uid: &ActorUid) -> Result<Vec<DeclarantRecord>, RepositoryError>;

    /// Remplace l'instantane entier ; en cas d'echec, le precedent reste.
    async fn replace_all(&self, records: &[DeclarantRecord]) -> Result<(), RepositoryError>;
}
