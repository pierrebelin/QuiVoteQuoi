//! Choix du scrutin du reel d'essai parmi ceux de la veille (RM-03, RM-05).

use super::scrutin::Scrutin;

/// Score minimal du meilleur scrutin pour qu'un reel parte ce jour-la (RM-03).
pub const PUBLICATION_THRESHOLD: u32 = 5;

/// Scrutin de la veille et son score d'interet.
#[derive(Debug, Clone)]
pub struct ScoredScrutin {
    pub scrutin: Scrutin,
    pub score: u32,
}

/// Scrutins candidats du jour et celui que le reel d'essai retient.
#[derive(Debug, Clone)]
pub struct TrialReelPick {
    candidates: Vec<ScoredScrutin>,
}

impl TrialReelPick {
    /// Classe les candidats: score decroissant, puis votants decroissants,
    /// puis plus petit numero compare comme entier.
    pub fn from_candidates(mut candidates: Vec<ScoredScrutin>) -> Self {
        candidates.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.scrutin.synthesis().voters.cmp(&a.scrutin.synthesis().voters))
                .then_with(|| number_of(a).cmp(&number_of(b)))
                .then_with(|| a.scrutin.uid().as_str().cmp(b.scrutin.uid().as_str()))
        });
        Self { candidates }
    }

    pub fn candidates(&self) -> &[ScoredScrutin] {
        &self.candidates
    }

    /// Le meilleur candidat, s'il atteint le seuil de publication (RM-03).
    pub fn chosen(&self) -> Option<&ScoredScrutin> {
        self.candidates
            .first()
            .filter(|best| best.score >= PUBLICATION_THRESHOLD)
    }
}

fn number_of(candidate: &ScoredScrutin) -> u64 {
    candidate.scrutin.number().parse().unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::scrutin::{
        BallotType, NewScrutin, Outcome, ScrutinUid, VoteSynthesis, VoteTally,
    };
    use chrono::NaiveDate;

    fn candidate(number: &str, voters: u16, score: u32) -> ScoredScrutin {
        let scrutin = Scrutin::new(NewScrutin {
            uid: ScrutinUid::new(format!("V{number}")).unwrap(),
            number: number.into(),
            legislature: 17,
            date: NaiveDate::from_ymd_opt(2025, 3, 26).unwrap(),
            session_ref: None,
            sitting_ref: None,
            place: None,
            ballot_type: BallotType::new("SPO".into(), "type".into(), None).unwrap(),
            outcome: Outcome::new("adopt\u{00e9}".into(), "sort".into()).unwrap(),
            requester: None,
            subject: "l'amendement n\u{00b0} 1".into(),
            synthesis: VoteSynthesis {
                voters,
                expressed: voters,
                required: 1,
                announcement: "annonce".into(),
                tally: VoteTally::default(),
            },
            group_tallies: vec![],
            nominal_votes: vec![],
            corrections: vec![],
            dossier: None,
        })
        .unwrap();
        ScoredScrutin { scrutin, score }
    }

    fn chosen_uid(candidates: Vec<ScoredScrutin>) -> Option<String> {
        TrialReelPick::from_candidates(candidates)
            .chosen()
            .map(|picked| picked.scrutin.uid().as_str().to_string())
    }

    #[test]
    fn should_choose_none_when_the_best_score_is_below_the_threshold() {
        let below = PUBLICATION_THRESHOLD - 1;
        let picked = chosen_uid(vec![candidate("1", 100, below), candidate("2", 200, below - 1)]);
        assert_eq!(picked, None);
    }

    #[test]
    fn should_choose_the_candidate_when_its_score_equals_the_threshold() {
        let picked = chosen_uid(vec![
            candidate("1", 100, PUBLICATION_THRESHOLD - 1),
            candidate("2", 100, PUBLICATION_THRESHOLD),
        ]);
        assert_eq!(picked.as_deref(), Some("V2"));
    }

    #[test]
    fn should_choose_the_scrutin_with_most_voters_when_scores_are_equal() {
        let picked = chosen_uid(vec![
            candidate("1", 100, PUBLICATION_THRESHOLD),
            candidate("2", 300, PUBLICATION_THRESHOLD),
            candidate("3", 200, PUBLICATION_THRESHOLD),
        ]);
        assert_eq!(picked.as_deref(), Some("V2"));
    }

    #[test]
    fn should_choose_the_lowest_number_as_an_integer_when_scores_and_voters_are_equal() {
        let picked = chosen_uid(vec![
            candidate("1000", 100, PUBLICATION_THRESHOLD),
            candidate("999", 100, PUBLICATION_THRESHOLD),
        ]);
        assert_eq!(picked.as_deref(), Some("V999"));
    }
}
