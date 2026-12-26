use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::interest_declaration_repository::{
    InterestDeclarationRepository, RepositoryError,
};
use crate::application::ports::interest_declaration_source::{
    InterestDeclarationSource, SourceError,
};
use crate::domain::actor::ActorUid;
use crate::domain::declaration_listing::{DocumentName, ListedDeclaration, NewListedDeclaration};
use crate::domain::interest_declaration::{
    DeclarantRecord, RawContent, RawDeclaration, RawSection, SectionKind,
};

/// Liste telle que la source l'ecrit ; `unreadable` echoue a la lecture,
/// `requested` garde les documents demandes.
#[derive(Default)]
pub struct FakeInterestDeclarationSource {
    pub rows: Vec<NewListedDeclaration>,
    pub unavailable: bool,
    pub unreadable: Vec<String>,
    pub requested: Mutex<Vec<String>>,
}

#[async_trait]
impl InterestDeclarationSource for FakeInterestDeclarationSource {
    async fn list_declarations(&self) -> Result<Vec<ListedDeclaration>, SourceError> {
        if self.unavailable {
            return Err(SourceError::Download("listing unavailable".to_string()));
        }
        Ok(self
            .rows
            .iter()
            .cloned()
            .filter_map(ListedDeclaration::from_listing)
            .collect())
    }

    async fn fetch_declarations(
        &self,
        documents: &[DocumentName],
    ) -> Vec<(DocumentName, Result<RawDeclaration, SourceError>)> {
        documents
            .iter()
            .map(|document| {
                let name = document.as_str().to_string();
                let result = if self.unreadable.contains(&name) {
                    Err(SourceError::Parse("document unreadable".to_string()))
                } else {
                    Ok(raw_declaration())
                };
                self.requested.lock().unwrap().push(name);
                (document.clone(), result)
            })
            .collect()
    }
}

/// Contenu rendu pour tout document lisible.
pub fn raw_declaration() -> RawDeclaration {
    RawDeclaration {
        sections: vec![RawSection {
            kind: SectionKind::Observations,
            content: RawContent::DeclaredNothing,
        }],
    }
}

#[derive(Default)]
pub struct InMemoryInterestDeclarations {
    pub records: Mutex<Vec<DeclarantRecord>>,
}

#[async_trait]
impl InterestDeclarationRepository for InMemoryInterestDeclarations {
    async fn load_all(&self) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        Ok(self.records.lock().unwrap().clone())
    }

    async fn load_for(&self, uid: &ActorUid) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        Ok(self
            .records
            .lock()
            .unwrap()
            .iter()
            .filter(|record| &record.actor_uid == uid)
            .cloned()
            .collect())
    }

    async fn replace_all(&self, records: &[DeclarantRecord]) -> Result<(), RepositoryError> {
        *self.records.lock().unwrap() = records.to_vec();
        Ok(())
    }
}
