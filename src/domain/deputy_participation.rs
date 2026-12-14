use chrono::NaiveDate;

use super::deputy::DeputyMandate;
use super::scrutin::{NonVotingCause, VotePosition};

/// RM-05, RM-06: texte public rendu avec chaque participation.
pub const PARTICIPATION_RULE: &str = "La participation compte les scrutins publics auxquels le député a pris part (pour, contre ou abstention) sur les scrutins tenus pendant ses périodes de mandat. Le jour de fin d'un mandat, un scrutin compte seulement si le député figure à son décompte. Les non-votants sont comptés à part, par cause.";

/// Période de mandat d'un député, telle que la source la publie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MandatePeriod {
    pub took_office: NaiveDate,
    pub ended: Option<NaiveDate>,
    pub end_cause: Option<String>,
}

impl MandatePeriod {
    /// RM-06: `[took_office, ended)`, plus le jour `ended` quand le député figure au décompte.
    fn covers(&self, entry: &LedgerEntry) -> bool {
        if entry.date < self.took_office {
            return false;
        }
        match self.ended {
            None => true,
            Some(end) => entry.date < end || (entry.date == end && entry.position.is_some()),
        }
    }
}

/// Périodes de mandat d'un député sur une législature, dans l'ordre chronologique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MandatePeriods {
    periods: Vec<MandatePeriod>,
}

impl MandatePeriods {
    /// Un mandat sans prise de fonction publiée est écarté.
    pub fn from_mandates(mandates: &[DeputyMandate], legislature: u16) -> Self {
        let mut periods: Vec<MandatePeriod> = mandates
            .iter()
            .filter(|m| m.legislature() == legislature)
            .filter_map(|m| {
                m.took_office().map(|took_office| MandatePeriod {
                    took_office,
                    ended: m.ended(),
                    end_cause: m.end_cause().map(str::to_string),
                })
            })
            .collect();
        periods.sort_by_key(|p| p.took_office);
        Self { periods }
    }

    pub fn periods(&self) -> &[MandatePeriod] {
        &self.periods
    }
}

/// Scrutin du registre. `position` vaut `None` quand le député n'est pas au décompte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
    pub date: NaiveDate,
    pub position: Option<VotePosition>,
    pub cause: Option<NonVotingCause>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotVotingCause {
    Published(NonVotingCause),
    Unpublished,
}

/// RM-05, RM-13: des entiers seulement, aucun ratio n'est calculable dans le type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participation {
    took_part: u32,
    held: u32,
    not_voting: Vec<(NotVotingCause, u32)>,
}

impl Participation {
    pub fn count(periods: &MandatePeriods, ledger: &[LedgerEntry]) -> Self {
        let mut took_part = 0;
        let mut held = 0;
        let mut not_voting: Vec<(NotVotingCause, u32)> = Vec::new();
        for entry in ledger {
            if !periods.periods().iter().any(|p| p.covers(entry)) {
                continue;
            }
            held += 1;
            match entry.position {
                Some(VotePosition::NotVoting) => {
                    let cause = match &entry.cause {
                        Some(c) => NotVotingCause::Published(c.clone()),
                        None => NotVotingCause::Unpublished,
                    };
                    match not_voting.iter_mut().find(|(c, _)| *c == cause) {
                        Some((_, n)) => *n += 1,
                        None => not_voting.push((cause, 1)),
                    }
                }
                Some(_) => took_part += 1,
                None => {}
            }
        }
        Self {
            took_part,
            held,
            not_voting,
        }
    }

    pub fn took_part(&self) -> u32 {
        self.took_part
    }

    pub fn held(&self) -> u32 {
        self.held
    }

    pub fn not_voting(&self) -> &[(NotVotingCause, u32)] {
        &self.not_voting
    }
}

#[cfg(test)]
mod tests {
    use super::super::actor::ActorUid;
    use super::super::deputy::{MandateUid, NewDeputyMandate};
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn mandate(uid: &str, start: NaiveDate, end: Option<NaiveDate>) -> DeputyMandate {
        DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new(uid.to_string()).unwrap(),
            actor_uid: ActorUid::new("PA1".to_string()).unwrap(),
            legislature: 17,
            constituency: None,
            took_office: Some(start),
            ended: end,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        })
    }

    fn entry(date: NaiveDate, position: Option<VotePosition>) -> LedgerEntry {
        LedgerEntry {
            date,
            position,
            cause: None,
        }
    }

    fn not_voting_entry(date: NaiveDate, cause: Option<&str>) -> LedgerEntry {
        LedgerEntry {
            date,
            position: Some(VotePosition::NotVoting),
            cause: cause.map(|c| NonVotingCause::new(c.to_string()).unwrap()),
        }
    }

    fn count(mandates: &[DeputyMandate], ledger: &[LedgerEntry]) -> Participation {
        Participation::count(&MandatePeriods::from_mandates(mandates, 17), ledger)
    }

    #[test]
    fn should_count_in_y_a_scrutin_held_on_the_day_of_taking_office() {
        let mandates = [mandate("M1", day(2024, 7, 18), None)];
        let ledger = [
            entry(day(2024, 7, 17), None),
            entry(day(2024, 7, 18), Some(VotePosition::For)),
        ];
        let p = count(&mandates, &ledger);
        assert_eq!(p.held(), 1);
        assert_eq!(p.took_part(), 1);
    }

    #[test]
    fn should_leave_out_of_y_a_scrutin_held_between_two_mandate_periods() {
        let mandates = [
            mandate("M1", day(2024, 7, 18), Some(day(2024, 9, 1))),
            mandate("M2", day(2024, 11, 1), None),
        ];
        let ledger = [
            entry(day(2024, 8, 1), Some(VotePosition::For)),
            entry(day(2024, 10, 1), None),
            entry(day(2024, 11, 5), Some(VotePosition::For)),
        ];
        let p = count(&mandates, &ledger);
        assert_eq!(p.held(), 2);
        assert_eq!(p.took_part(), 2);
    }

    #[test]
    fn should_count_in_y_an_end_day_scrutin_when_the_deputy_appears_in_its_nominal_record() {
        let mandates = [mandate("M1", day(2024, 7, 18), Some(day(2024, 10, 21)))];
        let ledger = [entry(day(2024, 10, 21), Some(VotePosition::Against))];
        let p = count(&mandates, &ledger);
        assert_eq!(p.held(), 1);
        assert_eq!(p.took_part(), 1);
    }

    #[test]
    fn should_count_in_y_an_end_day_scrutin_when_the_deputy_appears_as_not_voting() {
        let mandates = [mandate("M1", day(2024, 7, 18), Some(day(2024, 10, 21)))];
        let ledger = [not_voting_entry(day(2024, 10, 21), None)];
        let p = count(&mandates, &ledger);
        assert_eq!(p.held(), 1);
        assert_eq!(p.took_part(), 0);
        assert_eq!(p.not_voting(), &[(NotVotingCause::Unpublished, 1)]);
    }

    #[test]
    fn should_leave_out_of_y_an_end_day_scrutin_when_the_deputy_is_absent_from_its_record() {
        let mandates = [mandate("M1", day(2024, 7, 18), Some(day(2024, 10, 21)))];
        let ledger = [
            entry(day(2024, 7, 17), Some(VotePosition::For)),
            entry(day(2024, 7, 18), Some(VotePosition::For)),
            entry(day(2024, 10, 20), Some(VotePosition::For)),
            entry(day(2024, 10, 21), Some(VotePosition::For)),
            entry(day(2024, 10, 21), None),
        ];
        let p = count(&mandates, &ledger);
        assert_eq!(p.held(), 3);
        assert_eq!(p.took_part(), 3);
    }

    #[test]
    fn should_count_for_against_and_abstention_in_x_when_some_votes_are_delegated() {
        let mandates = [mandate("M1", day(2024, 7, 18), None)];
        let ledger = [
            entry(day(2024, 8, 1), Some(VotePosition::For)),
            entry(day(2024, 8, 2), Some(VotePosition::For)),
            entry(day(2024, 8, 3), Some(VotePosition::Against)),
            entry(day(2024, 8, 4), Some(VotePosition::Abstention)),
        ];
        let p = count(&mandates, &ledger);
        assert_eq!(p.took_part(), 4);
        assert_eq!(p.held(), 4);
        assert!(p.not_voting().is_empty());
    }

    #[test]
    fn should_count_not_voting_apart_by_cause_when_some_causes_are_unpublished() {
        let mandates = [mandate("M1", day(2024, 7, 18), None)];
        let ledger = [
            not_voting_entry(day(2024, 8, 1), Some("MG")),
            not_voting_entry(day(2024, 8, 2), None),
            not_voting_entry(day(2024, 8, 3), Some("MG")),
        ];
        let p = count(&mandates, &ledger);
        assert_eq!(p.took_part(), 0);
        assert_eq!(p.held(), 3);
        assert_eq!(
            p.not_voting(),
            &[
                (
                    NotVotingCause::Published(NonVotingCause::new("MG".to_string()).unwrap()),
                    2
                ),
                (NotVotingCause::Unpublished, 1),
            ]
        );
    }

    #[test]
    fn should_extend_an_ongoing_mandate_to_the_last_scrutin_of_the_ledger() {
        let mandates = [mandate("M1", day(2024, 7, 18), None)];
        let ledger = [
            entry(day(2024, 7, 18), Some(VotePosition::For)),
            entry(day(2030, 1, 1), None),
        ];
        let p = count(&mandates, &ledger);
        assert_eq!(p.held(), 2);
        assert_eq!(p.took_part(), 1);
    }

    #[test]
    fn should_count_zero_out_of_y_when_the_deputy_appears_in_no_nominal_record() {
        let mandates = [mandate("M1", day(2024, 7, 18), None)];
        let ledger = [entry(day(2024, 8, 1), None), entry(day(2024, 8, 2), None)];
        let p = count(&mandates, &ledger);
        assert_eq!(p.took_part(), 0);
        assert_eq!(p.held(), 2);
    }

    #[test]
    fn should_count_a_scrutin_once_when_a_mandate_ends_and_resumes_on_its_day() {
        let mandates = [
            mandate("M1", day(2024, 7, 18), Some(day(2024, 10, 21))),
            mandate("M2", day(2024, 10, 21), None),
        ];
        let ledger = [entry(day(2024, 10, 21), Some(VotePosition::For))];
        let p = count(&mandates, &ledger);
        assert_eq!(p.held(), 1);
        assert_eq!(p.took_part(), 1);
    }
}
