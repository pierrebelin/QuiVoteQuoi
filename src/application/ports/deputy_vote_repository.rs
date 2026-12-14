use async_trait::async_trait;
use chrono::NaiveDate;

use crate::domain::actor::ActorUid;
use crate::domain::deputy::PublishedGroup;
use crate::domain::deputy_participation::LedgerEntry;
use crate::domain::scrutin::{NonVotingCause, VotePosition};
use crate::domain::theme::FamilyCode;

pub use super::RepositoryError;

use crate::application::use_cases::browse_dossiers::MAX_PER_PAGE;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyVoteQuery {
    legislature: u16,
    page: i64,
    per_page: i64,
    family: Option<FamilyCode>,
    position: Option<VotePosition>,
}

impl DeputyVoteQuery {
    pub fn new(
        legislature: u16,
        page: i64,
        per_page: i64,
        family: Option<FamilyCode>,
        position: Option<VotePosition>,
    ) -> Self {
        Self {
            legislature,
            page: page.max(1),
            per_page: per_page.clamp(1, MAX_PER_PAGE),
            family,
            position,
        }
    }

    pub fn legislature(&self) -> u16 {
        self.legislature
    }

    pub fn page(&self) -> i64 {
        self.page
    }

    pub fn per_page(&self) -> i64 {
        self.per_page
    }

    pub fn family(&self) -> Option<FamilyCode> {
        self.family
    }

    pub fn position(&self) -> Option<VotePosition> {
        self.position
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoteCorrectionView {
    pub claimed_position: VotePosition,
    pub malfunction: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyVote {
    pub scrutin_uid: String,
    pub number: String,
    pub legislature: u16,
    pub date: NaiveDate,
    pub subject: String,
    pub ballot_type_label: String,
    pub outcome_label: String,
    pub position: VotePosition,
    pub cause: Option<NonVotingCause>,
    pub by_delegation: bool,
    pub group: PublishedGroup,
    pub correction: Option<VoteCorrectionView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyVotePage {
    pub items: Vec<DeputyVote>,
    pub total: i64,
    pub without_theme: Option<i64>,
}

#[async_trait]
pub trait DeputyVoteRepository: Send + Sync {
    async fn votes_of(
        &self,
        uid: &ActorUid,
        query: &DeputyVoteQuery,
    ) -> Result<DeputyVotePage, RepositoryError>;

    async fn participation_ledger(
        &self,
        uid: &ActorUid,
        legislature: u16,
    ) -> Result<Vec<LedgerEntry>, RepositoryError>;
}
