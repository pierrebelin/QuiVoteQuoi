use async_trait::async_trait;
use chrono::NaiveDate;

use crate::application::use_cases::browse_dossiers::MAX_PER_PAGE;
use crate::domain::actor::ActorUid;
use crate::domain::amendment::{GroupOrigin, SignatoryRole};
use crate::domain::deputy::PublishedGroup;

pub use super::RepositoryError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitiativePageRequest {
    legislature: u16,
    page: i64,
    per_page: i64,
}

/// Keeps `(page - 1) * per_page` far from i64 overflow.
const MAX_PAGE: i64 = 1_000_000_000;

impl InitiativePageRequest {
    pub fn new(legislature: u16, page: i64, per_page: i64) -> Self {
        Self {
            legislature,
            page: page.clamp(1, MAX_PAGE),
            per_page: per_page.clamp(1, MAX_PER_PAGE),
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitiativePage<T> {
    pub items: Vec<T>,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyDossier {
    pub dossier_uid: String,
    pub title: String,
    pub deposited_on: Option<NaiveDate>,
    pub group: PublishedGroup,
    pub reference_date: Option<NaiveDate>,
    pub official_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmendmentAuthorView {
    pub uid: String,
    pub name: String,
    pub group: PublishedGroup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyAmendment {
    pub amendment_uid: String,
    pub number: String,
    pub deposited_on: Option<NaiveDate>,
    pub role: SignatoryRole,
    pub target_title: String,
    pub fate_label: String,
    pub deputy_group: PublishedGroup,
    pub deputy_group_origin: GroupOrigin,
    pub author: Option<AmendmentAuthorView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyExplanation {
    pub sitting_record_uid: String,
    pub sitting_date: NaiveDate,
    /// Scrutins que l'intervention explique. Une explication de vote commune
    /// en couvre plusieurs : la source la publie une fois par scrutin, elle
    /// est rendue une fois, avec chacun d'eux.
    pub scrutins: Vec<ExplainedScrutin>,
    pub heading: String,
    pub text: String,
    pub group: PublishedGroup,
    /// `scrutin`, `membership` ou `undetermined`.
    pub group_basis: String,
    pub official_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainedScrutin {
    pub uid: String,
    pub number: Option<String>,
}

#[async_trait]
pub trait DeputyInitiativeRepository: Send + Sync {
    async fn dossiers_of(
        &self,
        uid: &ActorUid,
        page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyDossier>, RepositoryError>;

    async fn amendments_of(
        &self,
        uid: &ActorUid,
        page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyAmendment>, RepositoryError>;

    async fn explanations_of(
        &self,
        uid: &ActorUid,
        page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyExplanation>, RepositoryError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_keep_the_offset_computable_when_the_page_is_huge() {
        let request = InitiativePageRequest::new(17, i64::MAX, MAX_PER_PAGE);

        assert!(request
            .page()
            .checked_sub(1)
            .and_then(|p| p.checked_mul(request.per_page()))
            .is_some());
    }
}
