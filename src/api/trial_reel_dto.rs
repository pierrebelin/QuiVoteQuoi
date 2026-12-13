//! DTO du reel d'essai : scrutin retenu et scores du jour (RM-11).
use serde::Serialize;

use crate::domain::trial_reel::InterestScore;
use crate::domain::trial_reel_pick::{ScoredScrutin, TrialReelPick, PUBLICATION_THRESHOLD};

#[derive(Debug, Serialize)]
pub struct CriterionPointsDto {
    pub criterion: &'static str,
    pub points: u32,
}

#[derive(Debug, Serialize)]
pub struct TrialReelCandidateDto {
    pub uid: String,
    pub number: String,
    pub voters: u32,
    pub score: u32,
    pub criteria: Vec<CriterionPointsDto>,
}

#[derive(Debug, Serialize)]
pub struct TrialReelResponse {
    pub chosen: Option<TrialReelCandidateDto>,
    pub candidates: Vec<TrialReelCandidateDto>,
    pub threshold: u32,
}

impl From<&ScoredScrutin> for TrialReelCandidateDto {
    fn from(candidate: &ScoredScrutin) -> Self {
        let scrutin = &candidate.scrutin;
        let score = InterestScore::from_scrutin(scrutin);
        let c = score.criteria();
        let criteria = [
            ("solemn", c.solemn),
            ("whole_text", c.whole_text),
            ("close_margin", c.close_margin),
            ("turnout", c.turnout),
            ("dissent", c.dissent),
            ("unexpected", c.unexpected),
        ]
        .into_iter()
        .map(|(criterion, points)| CriterionPointsDto { criterion, points })
        .collect();
        Self {
            uid: scrutin.uid().as_str().to_string(),
            number: scrutin.number().to_string(),
            voters: u32::from(scrutin.synthesis().voters),
            score: candidate.score,
            criteria,
        }
    }
}

impl From<TrialReelPick> for TrialReelResponse {
    fn from(pick: TrialReelPick) -> Self {
        Self {
            chosen: pick.chosen().map(Into::into),
            candidates: pick.candidates().iter().map(Into::into).collect(),
            threshold: PUBLICATION_THRESHOLD,
        }
    }
}
