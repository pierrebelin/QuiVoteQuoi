//! Choix du scrutin du reel d'essai : les lundis, mercredis et vendredis, le meilleur
//! scrutin depuis le jour de publication precedent (RM-03, RM-04, RM-05).

use chrono::{Datelike, Duration, NaiveDate, Weekday};

use super::scrutin::Scrutin;

/// Jours de vote que couvre le reel d'essai d'un jour de publication : du jour de
/// publication precedent a la veille. Lundi : vendredi a dimanche ; mercredi : lundi
/// et mardi ; vendredi : mercredi et jeudi. Aucun reel les autres jours (RM-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrialReelWindow {
    from: NaiveDate,
    to: NaiveDate,
}

impl TrialReelWindow {
    pub fn of(publication_day: NaiveDate) -> Option<Self> {
        let days = match publication_day.weekday() {
            Weekday::Mon => 3,
            Weekday::Wed | Weekday::Fri => 2,
            _ => return None,
        };
        Some(Self {
            from: publication_day - Duration::days(days),
            to: publication_day - Duration::days(1),
        })
    }

    pub fn from(&self) -> NaiveDate {
        self.from
    }

    pub fn to(&self) -> NaiveDate {
        self.to
    }
}

/// Scrutin de la periode et son score d'interet.
#[derive(Debug, Clone)]
pub struct ScoredScrutin {
    pub scrutin: Scrutin,
    pub score: u32,
}

/// Scrutins candidats de la periode et celui que le reel d'essai retient.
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

    /// Le meilleur candidat, quel que soit son score (RM-03).
    pub fn chosen(&self) -> Option<&ScoredScrutin> {
        self.candidates.first()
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

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn window_of(day: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
        TrialReelWindow::of(day).map(|window| (window.from(), window.to()))
    }

    #[test]
    fn should_cover_friday_to_sunday_when_publishing_on_monday() {
        assert_eq!(window_of(date(2025, 3, 24)), Some((date(2025, 3, 21), date(2025, 3, 23))));
    }

    #[test]
    fn should_cover_monday_to_tuesday_when_publishing_on_wednesday() {
        assert_eq!(window_of(date(2025, 3, 26)), Some((date(2025, 3, 24), date(2025, 3, 25))));
    }

    #[test]
    fn should_cover_wednesday_to_thursday_when_publishing_on_friday() {
        assert_eq!(window_of(date(2025, 3, 28)), Some((date(2025, 3, 26), date(2025, 3, 27))));
    }

    #[test]
    fn should_have_no_window_when_publishing_on_tuesday_thursday_or_the_weekend() {
        for day in [25, 27, 29, 30] {
            assert_eq!(window_of(date(2025, 3, day)), None, "le {day} mars 2025");
        }
    }

    #[test]
    fn should_choose_the_best_candidate_whatever_its_score() {
        let picked = chosen_uid(vec![candidate("1", 100, 0), candidate("2", 200, 1)]);
        assert_eq!(picked.as_deref(), Some("V2"));
    }

    #[test]
    fn should_choose_none_when_there_is_no_candidate() {
        assert_eq!(chosen_uid(vec![]), None);
    }

    #[test]
    fn should_choose_the_scrutin_with_most_voters_when_scores_are_equal() {
        let picked = chosen_uid(vec![
            candidate("1", 100, 5),
            candidate("2", 300, 5),
            candidate("3", 200, 5),
        ]);
        assert_eq!(picked.as_deref(), Some("V2"));
    }

    #[test]
    fn should_choose_the_lowest_number_as_an_integer_when_scores_and_voters_are_equal() {
        let picked = chosen_uid(vec![candidate("1000", 100, 5), candidate("999", 100, 5)]);
        assert_eq!(picked.as_deref(), Some("V999"));
    }
}
