use chrono::NaiveDate;

use crate::application::ports::scrutin_repository::{RepositoryError, ScrutinRepository};
use crate::domain::trial_reel::InterestScore;
use crate::domain::trial_reel_pick::{ScoredScrutin, TrialReelPick, TrialReelWindow};

/// Retient le scrutin du reel d'essai parmi ceux de la periode couverte par le jour de
/// publication ; aucun candidat un jour sans reel d'essai (CU-01, RM-03, RM-04, RM-05).
pub struct PickTrialReel<'a> {
    scrutins: &'a dyn ScrutinRepository,
}

impl<'a> PickTrialReel<'a> {
    pub fn new(scrutins: &'a dyn ScrutinRepository) -> Self {
        Self { scrutins }
    }

    pub async fn execute(
        &self,
        publication_day: NaiveDate,
    ) -> Result<TrialReelPick, RepositoryError> {
        let Some(window) = TrialReelWindow::of(publication_day) else {
            return Ok(TrialReelPick::from_candidates(Vec::new()));
        };
        let candidates = self
            .scrutins
            .scrutins_between(window.from(), window.to())
            .await?
            .into_iter()
            .map(|scrutin| {
                let score = InterestScore::from_scrutin(&scrutin).value();
                ScoredScrutin { scrutin, score }
            })
            .collect();
        Ok(TrialReelPick::from_candidates(candidates))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    use crate::application::ports::scrutin_repository::{
        ScrutinFilter, ScrutinPage, ScrutinSummary,
    };
    use crate::application::use_cases::read_fakes::scrutin_row;
    use crate::domain::dataset::DatasetShape;
    use crate::domain::reel::NumberingSpan;
    use crate::domain::scrutin::{
        BallotType, NewScrutin, Outcome, Scrutin, ScrutinUid, VoteSynthesis, VoteTally,
    };
    use crate::domain::sitting_record::ScrutinSittingKey;

    fn scrutin_of(uid: &str, date: NaiveDate, ballot_code: &str, subject: &str) -> Scrutin {
        Scrutin::new(NewScrutin {
            uid: ScrutinUid::new(uid.into()).unwrap(),
            number: "1".into(),
            legislature: 17,
            date,
            session_ref: None,
            sitting_ref: None,
            place: None,
            ballot_type: BallotType::new(ballot_code.into(), "type".into(), None).unwrap(),
            outcome: Outcome::new("rejet\u{00e9}".into(), "sort".into()).unwrap(),
            requester: None,
            subject: subject.into(),
            synthesis: VoteSynthesis {
                voters: 100,
                expressed: 100,
                required: 1,
                announcement: "annonce".into(),
                tally: VoteTally {
                    votes_for: 30,
                    votes_against: 70,
                    ..VoteTally::default()
                },
            },
            group_tallies: vec![],
            nominal_votes: vec![],
            corrections: vec![],
            dossier: None,
        })
        .unwrap()
    }

    /// Depot local: lignes par `between`, scrutin complet par `by_uid`.
    struct LocalScrutins {
        scrutins: Vec<Scrutin>,
    }

    #[async_trait]
    impl ScrutinRepository for LocalScrutins {
        async fn save_scrutins(&self, _s: &[Scrutin]) -> Result<usize, RepositoryError> {
            unreachable!()
        }
        async fn list(&self, _f: &ScrutinFilter) -> Result<ScrutinPage, RepositoryError> {
            unreachable!()
        }
        async fn by_uid(&self, uid: &ScrutinUid) -> Result<Option<Scrutin>, RepositoryError> {
            Ok(self.scrutins.iter().find(|s| s.uid() == uid).cloned())
        }
        async fn by_dossier(&self, _d: &str) -> Result<Vec<ScrutinSummary>, RepositoryError> {
            unreachable!()
        }
        async fn sitting_keys(&self) -> Result<Vec<ScrutinSittingKey>, RepositoryError> {
            unreachable!()
        }
        async fn dataset_shape(&self) -> Result<DatasetShape, RepositoryError> {
            unreachable!()
        }
        async fn between(
            &self,
            from: NaiveDate,
            to: NaiveDate,
        ) -> Result<Vec<ScrutinSummary>, RepositoryError> {
            Ok(self
                .scrutins
                .iter()
                .filter(|s| from <= s.date() && s.date() <= to)
                .map(|s| ScrutinSummary {
                    date: s.date(),
                    ..scrutin_row(s.uid().as_str(), s.subject())
                })
                .collect())
        }
        async fn scrutins_between(
            &self,
            from: NaiveDate,
            to: NaiveDate,
        ) -> Result<Vec<Scrutin>, RepositoryError> {
            Ok(self
                .scrutins
                .iter()
                .filter(|s| from <= s.date() && s.date() <= to)
                .cloned()
                .collect())
        }
        async fn count_between(
            &self,
            _from: NaiveDate,
            _to: NaiveDate,
        ) -> Result<i64, RepositoryError> {
            unreachable!()
        }
        async fn latest_scrutin_date(&self) -> Result<Option<NaiveDate>, RepositoryError> {
            unreachable!()
        }
        async fn numbering_span(&self, _l: u16) -> Result<NumberingSpan, RepositoryError> {
            unreachable!()
        }
    }

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2025, 3, d).unwrap()
    }

    #[tokio::test]
    async fn should_choose_the_best_scored_scrutin_since_the_previous_publication_day_when_publishing_on_wednesday(
    ) {
        let repository = LocalScrutins {
            scrutins: vec![
                scrutin_of("V1", day(25), "SPO", "l'amendement n\u{00b0} 1"),
                scrutin_of(
                    "V2",
                    day(24),
                    "SPS",
                    "l'ensemble de la proposition de loi visant \u{00e0} agir",
                ),
                scrutin_of("V3", day(21), "SPS", "l'ensemble de la proposition de loi"),
            ],
        };

        let pick = PickTrialReel::new(&repository).execute(day(26)).await.unwrap();

        assert_eq!(pick.candidates().len(), 2);
        let chosen = pick.chosen().expect("a scrutin took place since monday");
        assert_eq!(chosen.scrutin.uid().as_str(), "V2");
    }

    #[tokio::test]
    async fn should_choose_none_when_no_scrutin_took_place_since_the_previous_publication_day() {
        let repository = LocalScrutins {
            scrutins: vec![scrutin_of(
                "V3",
                day(21),
                "SPS",
                "l'ensemble de la proposition de loi",
            )],
        };

        let pick = PickTrialReel::new(&repository).execute(day(26)).await.unwrap();

        assert!(pick.candidates().is_empty());
        assert!(pick.chosen().is_none());
    }

    #[tokio::test]
    async fn should_choose_none_when_the_day_carries_no_trial_reel() {
        let repository = LocalScrutins {
            scrutins: vec![scrutin_of(
                "V1",
                day(26),
                "SPS",
                "l'ensemble de la proposition de loi",
            )],
        };

        let pick = PickTrialReel::new(&repository).execute(day(27)).await.unwrap();

        assert!(pick.candidates().is_empty());
        assert!(pick.chosen().is_none());
    }
}
