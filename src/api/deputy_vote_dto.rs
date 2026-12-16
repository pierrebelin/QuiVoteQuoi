//! DTO des votes et de la participation d'un depute (DEPUTES-VOTES RM-02,
//! RM-08, RM-10, RM-13). Aucun taux, rang ni score: des comptes bruts.
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::application::ports::deputy_vote_repository::DeputyVote;
use crate::application::use_cases::get_deputy_participation::ParticipationView;
use crate::application::use_cases::list_deputy_votes::{DeputyVoteItem, DeputyVotesView};
use crate::domain::deputy::PublishedGroup;
use crate::domain::group_lineage::lineage_of_uid;
use crate::domain::deputy_participation::{
    MandatePeriod, MandatePeriods, NotVotingCause, PARTICIPATION_RULE,
};
use crate::domain::scrutin::{scrutin_official_url, VotePosition};
use crate::domain::theme::FamilyCode;

pub const COVERAGE_NOTE: &str = "Seuls les scrutins publics sont comptés : les votes à main levée sont absents de la source.";
pub const DEFAULT_PER_PAGE: i64 = 20;

const ADMITTED_POSITIONS: &str = "for, against, abstention, not_voting";

#[derive(Debug, Default, Deserialize)]
pub struct DeputyVoteListQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub theme: Option<String>,
    pub position: Option<String>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DeputyVoteQueryError {
    #[error("unknown theme: {0} (admitted values: {1})")]
    UnknownTheme(String, String),
    #[error("unknown position: {0} (admitted values: {ADMITTED_POSITIONS})")]
    UnknownPosition(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct DeputyVoteFilters {
    pub page: i64,
    pub per_page: i64,
    pub family: Option<FamilyCode>,
    pub position: Option<VotePosition>,
}

impl TryFrom<DeputyVoteListQuery> for DeputyVoteFilters {
    type Error = DeputyVoteQueryError;

    fn try_from(query: DeputyVoteListQuery) -> Result<Self, Self::Error> {
        let family = query
            .theme
            .filter(|code| !code.trim().is_empty())
            .map(|code| {
                FamilyCode::parse(code.trim()).map_err(|_| {
                    let admitted: Vec<&str> =
                        FamilyCode::ALL.iter().map(FamilyCode::as_str).collect();
                    DeputyVoteQueryError::UnknownTheme(code, admitted.join(", "))
                })
            })
            .transpose()?;
        let position = query
            .position
            .filter(|raw| !raw.trim().is_empty())
            .map(|raw| {
                VotePosition::parse(raw.trim()).ok_or(DeputyVoteQueryError::UnknownPosition(raw))
            })
            .transpose()?;
        Ok(Self {
            page: query.page.unwrap_or(1),
            per_page: query.per_page.unwrap_or(DEFAULT_PER_PAGE),
            family,
            position,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct MandatePeriodDto {
    pub took_office: NaiveDate,
    pub ended: Option<NaiveDate>,
    pub end_cause: Option<String>,
}

impl From<&MandatePeriod> for MandatePeriodDto {
    fn from(period: &MandatePeriod) -> Self {
        Self {
            took_office: period.took_office,
            ended: period.ended,
            end_cause: period.end_cause.clone(),
        }
    }
}

fn period_dtos(periods: &MandatePeriods) -> Vec<MandatePeriodDto> {
    periods.periods().iter().map(MandatePeriodDto::from).collect()
}

/// Identifiant affiche d'un groupe : sous une lignee, le canonique. Un groupe
/// renomme garde ainsi une seule identite sur les ecrans d'un depute ; sans
/// elle, le renommage se lirait comme un changement de groupe.
pub(crate) fn shown_uid(uid: &str) -> String {
    lineage_of_uid(uid).map_or(uid, |lineage| lineage.canonical_uid).to_string()
}

/// Libelle affiche d'un groupe : celui de sa lignee, sinon celui de la ligne.
pub(crate) fn shown_label(uid: &str, label: &str) -> String {
    lineage_of_uid(uid).map_or(label, |lineage| lineage.label).to_string()
}

#[derive(Debug, Serialize)]
pub struct VoteGroupDto {
    pub published: bool,
    pub uid: Option<String>,
    pub label: Option<String>,
}

impl From<&PublishedGroup> for VoteGroupDto {
    fn from(group: &PublishedGroup) -> Self {
        match group {
            PublishedGroup::Known { uid, label } => Self {
                published: true,
                uid: Some(shown_uid(uid.as_str())),
                label: match lineage_of_uid(uid.as_str()) {
                    Some(lineage) => Some(lineage.label.to_string()),
                    None => label.clone(),
                },
            },
            PublishedGroup::Unpublished => Self {
                published: false,
                uid: None,
                label: None,
            },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct VoteCorrectionDto {
    pub claimed_position: &'static str,
    pub malfunction: bool,
}

#[derive(Debug, Serialize)]
pub struct DeputyVoteDto {
    pub scrutin_uid: String,
    pub number: String,
    pub date: NaiveDate,
    pub subject: String,
    pub ballot_type_label: String,
    pub outcome_label: String,
    pub position: &'static str,
    pub cause: Option<String>,
    pub by_delegation: bool,
    pub group: VoteGroupDto,
    pub themes: Vec<&'static str>,
    pub correction: Option<VoteCorrectionDto>,
    pub official_url: String,
}

fn vote_dto(vote: &DeputyVote, families: &[FamilyCode]) -> DeputyVoteDto {
    DeputyVoteDto {
        scrutin_uid: vote.scrutin_uid.clone(),
        number: vote.number.clone(),
        date: vote.date,
        subject: vote.subject.clone(),
        ballot_type_label: vote.ballot_type_label.clone(),
        outcome_label: vote.outcome_label.clone(),
        position: vote.position.as_str(),
        cause: vote.cause.as_ref().map(|c| c.as_str().to_string()),
        by_delegation: vote.by_delegation,
        group: VoteGroupDto::from(&vote.group),
        themes: families.iter().map(FamilyCode::as_str).collect(),
        correction: vote.correction.as_ref().map(|c| VoteCorrectionDto {
            claimed_position: c.claimed_position.as_str(),
            malfunction: c.malfunction,
        }),
        official_url: scrutin_official_url(vote.legislature, &vote.number),
    }
}

#[derive(Debug, Serialize)]
pub struct DeputyVotesResponse {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
    pub without_theme: Option<i64>,
    pub coverage_note: &'static str,
    pub mandate_periods: Vec<MandatePeriodDto>,
    pub votes: Vec<DeputyVoteDto>,
}

impl DeputyVotesResponse {
    pub fn new(view: &DeputyVotesView) -> Self {
        Self {
            page: view.page,
            per_page: view.per_page,
            total: view.total,
            total_pages: (view.total + view.per_page - 1) / view.per_page,
            without_theme: view.without_theme,
            coverage_note: COVERAGE_NOTE,
            mandate_periods: period_dtos(&view.periods),
            votes: view
                .items
                .iter()
                .map(|DeputyVoteItem { vote, families }| vote_dto(vote, families))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct NotVotingCountDto {
    pub cause: Option<String>,
    pub count: u32,
}

#[derive(Debug, Serialize)]
pub struct DeputyParticipationResponse {
    pub took_part: u32,
    pub held: u32,
    pub not_voting: Vec<NotVotingCountDto>,
    pub rule: &'static str,
    pub coverage_note: &'static str,
    pub mandate_periods: Vec<MandatePeriodDto>,
}

impl From<&ParticipationView> for DeputyParticipationResponse {
    fn from(view: &ParticipationView) -> Self {
        Self {
            took_part: view.participation.took_part(),
            held: view.participation.held(),
            not_voting: view
                .participation
                .not_voting()
                .iter()
                .map(|(cause, count)| NotVotingCountDto {
                    cause: match cause {
                        NotVotingCause::Published(cause) => Some(cause.as_str().to_string()),
                        NotVotingCause::Unpublished => None,
                    },
                    count: *count,
                })
                .collect(),
            rule: PARTICIPATION_RULE,
            coverage_note: COVERAGE_NOTE,
            mandate_periods: period_dtos(&view.periods),
        }
    }
}
