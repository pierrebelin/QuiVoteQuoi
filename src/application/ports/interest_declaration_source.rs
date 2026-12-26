use async_trait::async_trait;

pub use super::SourceError;
use crate::domain::declaration_listing::{DocumentName, ListedDeclaration};
use crate::domain::interest_declaration::RawDeclaration;

#[async_trait]
pub trait InterestDeclarationSource: Send + Sync {
    /// Declarations d'interets publiees ou attendues, sans leur contenu.
    async fn list_declarations(&self) -> Result<Vec<ListedDeclaration>, SourceError>;

    /// Un resultat par document demande : un document illisible n'ecarte pas
    /// les autres.
    async fn fetch_declarations(
        &self,
        documents: &[DocumentName],
    ) -> Vec<(DocumentName, Result<RawDeclaration, SourceError>)>;
}
