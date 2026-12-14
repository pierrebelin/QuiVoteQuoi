//! Fake d'etat du port `DeputyVoteRepository`: une page et un registre semes.

use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::deputy_vote_repository::{
    DeputyVotePage, DeputyVoteQuery, DeputyVoteRepository, RepositoryError,
};
use crate::domain::actor::ActorUid;
use crate::domain::deputy_participation::LedgerEntry;

#[derive(Default)]
pub struct InMemoryDeputyVoteRepository {
    page: Mutex<Option<DeputyVotePage>>,
    ledger: Mutex<Vec<LedgerEntry>>,
}

impl InMemoryDeputyVoteRepository {
    pub fn with_page(page: DeputyVotePage) -> Self {
        let repository = Self::default();
        *repository.page.lock().unwrap() = Some(page);
        repository
    }

    pub fn with_ledger(ledger: Vec<LedgerEntry>) -> Self {
        let repository = Self::default();
        *repository.ledger.lock().unwrap() = ledger;
        repository
    }
}

#[async_trait]
impl DeputyVoteRepository for InMemoryDeputyVoteRepository {
    async fn votes_of(
        &self,
        _uid: &ActorUid,
        _query: &DeputyVoteQuery,
    ) -> Result<DeputyVotePage, RepositoryError> {
        Ok(self.page.lock().unwrap().clone().unwrap_or(DeputyVotePage {
            items: vec![],
            total: 0,
            without_theme: None,
        }))
    }

    async fn participation_ledger(
        &self,
        _uid: &ActorUid,
        _legislature: u16,
    ) -> Result<Vec<LedgerEntry>, RepositoryError> {
        Ok(self.ledger.lock().unwrap().clone())
    }
}
