use async_trait::async_trait;

pub use super::RepositoryError;
use crate::domain::government_decree::GovernmentDecree;

#[async_trait]
pub trait GovernmentDecreeRepository: Send + Sync {
    /// Derniere archive lue, `None` avant toute lecture.
    async fn last_archive(&self) -> Result<Option<String>, RepositoryError>;

    /// Conserve les decrets d'une archive et la marque comme lue, ensemble. Un
    /// decret deja conserve est remplace par sa republication.
    async fn save_archive(
        &self,
        archive: &str,
        decrees: &[GovernmentDecree],
    ) -> Result<(), RepositoryError>;
}
