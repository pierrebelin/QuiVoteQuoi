use async_trait::async_trait;

pub use super::SourceError;
use crate::domain::government_decree::GovernmentDecree;

/// Editions du Journal officiel, publiees sous forme d'archives successives.
#[async_trait]
pub trait GovernmentDecreeSource: Send + Sync {
    /// Noms des archives proposees par la source, de la plus ancienne a la plus
    /// recente.
    async fn list_archives(&self) -> Result<Vec<String>, SourceError>;

    /// Decrets relatifs au Gouvernement contenus dans une archive, souvent aucun.
    async fn fetch_decrees(&self, archive: &str) -> Result<Vec<GovernmentDecree>, SourceError>;
}
