//! DTO des initiatives d'un depute (DEPUTES-VOTES RM-02, RM-08, RM-13): des
//! faits listes avec leur lien officiel, aucun taux, rang ni score.
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::api::deputy_vote_dto::{VoteGroupDto, DEFAULT_PER_PAGE};
use crate::application::ports::deputy_initiative_repository::{
    AmendmentAuthorView, DeputyAmendment, DeputyDossier, DeputyExplanation, InitiativePage,
    InitiativePageRequest,
};
use crate::domain::amendment::{amendment_official_url, AmendmentUid};
use crate::domain::legislature::CURRENT_LEGISLATURE;

#[derive(Debug, Default, Deserialize)]
pub struct InitiativePageQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

impl InitiativePageQuery {
    pub fn into_request(self) -> InitiativePageRequest {
        InitiativePageRequest::new(
            CURRENT_LEGISLATURE,
            self.page.unwrap_or(1),
            self.per_page.unwrap_or(DEFAULT_PER_PAGE),
        )
    }
}

/// Pagination commune aux trois natures, remise dans les bornes.
#[derive(Debug, Serialize)]
pub struct PageFacts {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

impl PageFacts {
    fn of<T>(request: &InitiativePageRequest, page: &InitiativePage<T>) -> Self {
        Self {
            page: request.page(),
            per_page: request.per_page(),
            total: page.total,
            total_pages: (page.total + request.per_page() - 1) / request.per_page(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DeputyDossierDto {
    pub dossier_uid: String,
    pub title: String,
    pub deposited_on: Option<NaiveDate>,
    pub group: VoteGroupDto,
    pub reference_date: Option<NaiveDate>,
    pub official_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DeputyDossiersResponse {
    #[serde(flatten)]
    pub page: PageFacts,
    pub items: Vec<DeputyDossierDto>,
}

impl DeputyDossiersResponse {
    pub fn new(request: &InitiativePageRequest, page: &InitiativePage<DeputyDossier>) -> Self {
        Self {
            page: PageFacts::of(request, page),
            items: page
                .items
                .iter()
                .map(|d| DeputyDossierDto {
                    dossier_uid: d.dossier_uid.clone(),
                    title: d.title.clone(),
                    deposited_on: d.deposited_on,
                    group: VoteGroupDto::from(&d.group),
                    reference_date: d.reference_date,
                    official_url: d.official_url.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AmendmentAuthorDto {
    pub uid: String,
    pub name: String,
    pub group: VoteGroupDto,
}

impl From<&AmendmentAuthorView> for AmendmentAuthorDto {
    fn from(author: &AmendmentAuthorView) -> Self {
        Self {
            uid: author.uid.clone(),
            name: author.name.clone(),
            group: VoteGroupDto::from(&author.group),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DeputyAmendmentDto {
    pub amendment_uid: String,
    pub number: String,
    pub deposited_on: Option<NaiveDate>,
    pub role: &'static str,
    pub target_title: String,
    pub fate_label: String,
    pub deputy_group: VoteGroupDto,
    pub deputy_group_origin: &'static str,
    pub author: Option<AmendmentAuthorDto>,
    pub official_url: Option<String>,
}

impl From<&DeputyAmendment> for DeputyAmendmentDto {
    fn from(a: &DeputyAmendment) -> Self {
        Self {
            amendment_uid: a.amendment_uid.clone(),
            number: a.number.clone(),
            deposited_on: a.deposited_on,
            role: a.role.as_str(),
            target_title: a.target_title.clone(),
            fate_label: a.fate_label.clone(),
            deputy_group: VoteGroupDto::from(&a.deputy_group),
            deputy_group_origin: a.deputy_group_origin.as_str(),
            author: a.author.as_ref().map(AmendmentAuthorDto::from),
            official_url: AmendmentUid::new(a.amendment_uid.clone())
                .ok()
                .map(|uid| amendment_official_url(CURRENT_LEGISLATURE, &uid)),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DeputyAmendmentsResponse {
    #[serde(flatten)]
    pub page: PageFacts,
    pub items: Vec<DeputyAmendmentDto>,
}

impl DeputyAmendmentsResponse {
    pub fn new(request: &InitiativePageRequest, page: &InitiativePage<DeputyAmendment>) -> Self {
        Self {
            page: PageFacts::of(request, page),
            items: page.items.iter().map(DeputyAmendmentDto::from).collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DeputyExplanationDto {
    pub sitting_record_uid: String,
    pub sitting_date: NaiveDate,
    /// Un scrutin, ou plusieurs pour une explication de vote commune.
    pub scrutins: Vec<ExplainedScrutinDto>,
    pub heading: String,
    /// Texte de la source, jamais transforme.
    pub text: String,
    pub group: VoteGroupDto,
    pub group_basis: String,
    pub official_url: String,
}

#[derive(Debug, Serialize)]
pub struct ExplainedScrutinDto {
    pub uid: String,
    pub number: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DeputyExplanationsResponse {
    #[serde(flatten)]
    pub page: PageFacts,
    pub items: Vec<DeputyExplanationDto>,
}

impl DeputyExplanationsResponse {
    pub fn new(request: &InitiativePageRequest, page: &InitiativePage<DeputyExplanation>) -> Self {
        Self {
            page: PageFacts::of(request, page),
            items: page
                .items
                .iter()
                .map(|e| DeputyExplanationDto {
                    sitting_record_uid: e.sitting_record_uid.clone(),
                    sitting_date: e.sitting_date,
                    scrutins: e
                        .scrutins
                        .iter()
                        .map(|s| ExplainedScrutinDto {
                            uid: s.uid.clone(),
                            number: s.number.clone(),
                        })
                        .collect(),
                    heading: e.heading.clone(),
                    text: e.text.clone(),
                    group: VoteGroupDto::from(&e.group),
                    group_basis: e.group_basis.clone(),
                    official_url: e.official_url.clone(),
                })
                .collect(),
        }
    }
}
