//! Score d'interet d'un scrutin pour le reel d'essai (RM-02).

use super::final_vote::is_final_vote_subject;
use super::scrutin::{Scrutin, TextName, VotePosition};

const SOLEMN_POINTS: u32 = 3;
const WHOLE_TEXT_POINTS: u32 = 2;
const CLOSE_MARGIN_POINTS: u32 = 3;
const TURNOUT_POINTS: u32 = 1;
const DISSENT_POINTS: u32 = 2;
const UNEXPECTED_POINTS: u32 = 3;

/// Ballot codes published by the source for a solemn vote and a censure motion.
const SOLEMN_BALLOT_CODE: &str = "SPS";
const CENSURE_MOTION_BALLOT_CODE: &str = "MOC";

/// Margin at or under which a vote counts as close: a tenth of expressed votes.
const CLOSE_MARGIN_DIVISOR: u32 = 10;
/// Deputies voting at or above which the turnout earns points.
const TURNOUT_VOTERS: u16 = 400;
/// Share of nominal votes, in percent, going against their group majority.
const DISSENT_PERCENT: usize = 5;

/// Points de chaque critere du score d'interet d'un scrutin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterestCriteria {
    pub solemn: u32,
    pub whole_text: u32,
    pub close_margin: u32,
    pub turnout: u32,
    pub dissent: u32,
    pub unexpected: u32,
}

/// Score d'interet d'un scrutin: somme des points de ses criteres, calcule
/// depuis le scrutin publie (RM-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterestScore {
    criteria: InterestCriteria,
}

impl InterestScore {
    pub fn from_scrutin(scrutin: &Scrutin) -> Self {
        let whole_text = is_final_vote_subject(scrutin.subject());
        let adopted = scrutin.outcome().is_adopted();
        let ballot_code = scrutin.ballot_type().code();
        let government_bill = TextName::from_subject(scrutin.subject())
            .is_some_and(|text| text.as_str().starts_with("projet de loi"));
        let motion = scrutin.subject().trim().to_lowercase().starts_with("la motion ");
        let unexpected = (whole_text && government_bill && !adopted) || (motion && adopted);

        Self {
            criteria: InterestCriteria {
                solemn: points_if(
                    ballot_code == SOLEMN_BALLOT_CODE || ballot_code == CENSURE_MOTION_BALLOT_CODE,
                    SOLEMN_POINTS,
                ),
                whole_text: points_if(whole_text, WHOLE_TEXT_POINTS),
                close_margin: points_if(is_close(scrutin), CLOSE_MARGIN_POINTS),
                turnout: points_if(scrutin.synthesis().voters >= TURNOUT_VOTERS, TURNOUT_POINTS),
                dissent: points_if(has_dissent(scrutin), DISSENT_POINTS),
                unexpected: points_if(unexpected, UNEXPECTED_POINTS),
            },
        }
    }

    pub fn value(&self) -> u32 {
        let c = &self.criteria;
        c.solemn + c.whole_text + c.close_margin + c.turnout + c.dissent + c.unexpected
    }

    pub fn criteria(&self) -> &InterestCriteria {
        &self.criteria
    }
}

fn points_if(condition: bool, points: u32) -> u32 {
    if condition { points } else { 0 }
}

fn is_close(scrutin: &Scrutin) -> bool {
    let synthesis = scrutin.synthesis();
    let margin = synthesis.tally.votes_for.abs_diff(synthesis.tally.votes_against) as u32;
    synthesis.expressed > 0 && margin * CLOSE_MARGIN_DIVISOR <= synthesis.expressed as u32
}

fn has_dissent(scrutin: &Scrutin) -> bool {
    let nominal = scrutin.nominal_votes();
    let dissenters = nominal
        .iter()
        .filter(|vote| {
            let majority = scrutin
                .group_tallies()
                .iter()
                .find(|tally| Some(&tally.group_uid) == vote.group_uid.as_ref())
                .and_then(|tally| tally.majority_position);
            vote.position != VotePosition::NotVoting
                && majority.is_some_and(|majority| majority != vote.position)
        })
        .count();
    !nominal.is_empty() && dissenters * 100 >= nominal.len() * DISSENT_PERCENT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::actor::{ActorUid, GroupUid};
    use crate::domain::scrutin::{
        BallotType, GroupTally, NewScrutin, NominalVote, Outcome, ScrutinUid, TallyOrigin,
        VotePosition, VoteSynthesis, VoteTally,
    };
    use chrono::NaiveDate;

    struct Case {
        ballot_code: &'static str,
        subject: &'static str,
        outcome_code: &'static str,
        voters: u16,
        votes_for: u16,
        votes_against: u16,
        defectors: u16,
    }

    /// Scrutin ordinaire sans aucun critere: amendement rejete, large ecart,
    /// participation moyenne, groupe unanime.
    fn base() -> Case {
        Case {
            ballot_code: "SPO",
            subject: "l'amendement n\u{00b0} 1",
            outcome_code: "rejet\u{00e9}",
            voters: 100,
            votes_for: 30,
            votes_against: 70,
            defectors: 0,
        }
    }

    fn scrutin(case: &Case) -> Scrutin {
        let group = GroupUid::new("PO800490".into()).unwrap();
        let nominal_votes = (0..20u16)
            .map(|i| NominalVote {
                actor_uid: ActorUid::new(format!("PA{i}")).unwrap(),
                group_uid: Some(group.clone()),
                position: if i < case.defectors {
                    VotePosition::Against
                } else {
                    VotePosition::For
                },
                cause: None,
                by_delegation: false,
                seat: None,
            })
            .collect();
        let group_tallies = vec![GroupTally {
            group_uid: group,
            member_count: Some(20),
            majority_position: Some(VotePosition::For),
            tally: VoteTally {
                votes_for: 20 - case.defectors,
                votes_against: case.defectors,
                ..VoteTally::default()
            },
            origin: TallyOrigin::Published,
        }];
        Scrutin::new(NewScrutin {
            uid: ScrutinUid::new("VTANR5L17V1".into()).unwrap(),
            number: "1".into(),
            legislature: 17,
            date: NaiveDate::from_ymd_opt(2024, 12, 2).unwrap(),
            session_ref: None,
            sitting_ref: None,
            place: None,
            ballot_type: BallotType::new(case.ballot_code.into(), "type".into(), None).unwrap(),
            outcome: Outcome::new(case.outcome_code.into(), "sort".into()).unwrap(),
            requester: None,
            subject: case.subject.into(),
            synthesis: VoteSynthesis {
                voters: case.voters,
                expressed: case.votes_for + case.votes_against,
                required: 1,
                announcement: "annonce".into(),
                tally: VoteTally {
                    votes_for: case.votes_for,
                    votes_against: case.votes_against,
                    ..VoteTally::default()
                },
            },
            group_tallies,
            nominal_votes,
            corrections: vec![],
            dossier: None,
        })
        .unwrap()
    }

    fn assert_scores_higher(
        plain: &Case,
        scoring: &Case,
        criterion: fn(&InterestCriteria) -> u32,
    ) {
        let plain = InterestScore::from_scrutin(&scrutin(plain));
        let scoring = InterestScore::from_scrutin(&scrutin(scoring));
        assert!(scoring.value() > plain.value());
        assert!(criterion(scoring.criteria()) > 0);
    }

    #[test]
    fn should_score_higher_when_ballot_is_solemn() {
        let solemn = Case {
            ballot_code: "SPS",
            ..base()
        };
        assert_scores_higher(&base(), &solemn, |c| c.solemn);
    }

    #[test]
    fn should_score_higher_when_ballot_is_a_censure_motion() {
        let censure = Case {
            ballot_code: "MOC",
            ..base()
        };
        assert_scores_higher(&base(), &censure, |c| c.solemn);
    }

    #[test]
    fn should_score_higher_when_vote_is_on_the_whole_text() {
        let whole = Case {
            subject: "l'ensemble de la proposition de loi visant \u{00e0} agir",
            ..base()
        };
        assert_scores_higher(&base(), &whole, |c| c.whole_text);
    }

    #[test]
    fn should_score_higher_when_margin_is_within_ten_percent_of_expressed_votes() {
        let tight = Case {
            votes_for: 48,
            votes_against: 52,
            ..base()
        };
        assert_scores_higher(&base(), &tight, |c| c.close_margin);
    }

    #[test]
    fn should_score_higher_when_more_deputies_vote() {
        let crowded = Case {
            voters: 500,
            votes_for: 150,
            votes_against: 350,
            ..base()
        };
        assert_scores_higher(&base(), &crowded, |c| c.turnout);
    }

    #[test]
    fn should_score_higher_when_five_percent_of_nominal_votes_go_against_their_group_majority() {
        let defection = Case {
            defectors: 1,
            ..base()
        };
        assert_scores_higher(&base(), &defection, |c| c.dissent);
    }

    #[test]
    fn should_score_higher_when_a_government_bill_is_rejected_on_the_whole_text() {
        let adopted = Case {
            subject: "l'ensemble du projet de loi de finances",
            outcome_code: "adopt\u{00e9}",
            ..base()
        };
        let rejected = Case {
            subject: "l'ensemble du projet de loi de finances",
            ..base()
        };
        assert_scores_higher(&adopted, &rejected, |c| c.unexpected);
    }

    #[test]
    fn should_score_higher_when_a_motion_is_adopted() {
        let rejected = Case {
            subject: "la motion de rejet pr\u{00e9}alable",
            ..base()
        };
        let adopted = Case {
            subject: "la motion de rejet pr\u{00e9}alable",
            outcome_code: "adopt\u{00e9}",
            ..base()
        };
        assert_scores_higher(&rejected, &adopted, |c| c.unexpected);
    }

    #[test]
    fn should_not_count_an_adopted_text_as_unexpected_when_its_title_merely_contains_motion() {
        let case = Case {
            subject: "l'ensemble de la proposition de loi visant \u{00e0} la promotion de la lecture",
            outcome_code: "adopt\u{00e9}",
            ..base()
        };

        let score = InterestScore::from_scrutin(&scrutin(&case));

        assert_eq!(score.criteria().unexpected, 0);
    }
}
