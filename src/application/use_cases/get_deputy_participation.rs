use crate::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use crate::application::ports::deputy_vote_repository::DeputyVoteRepository;
use crate::domain::actor::ActorUid;
use crate::domain::deputy_participation::{MandatePeriods, Participation};
use crate::domain::legislature::CURRENT_LEGISLATURE;

/// RM-01, RM-02: participation « x sur y » avec les periodes de mandat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipationView {
    pub participation: Participation,
    pub periods: MandatePeriods,
}

pub struct GetDeputyParticipation<'a> {
    profiles: &'a dyn DeputyProfileRepository,
    votes: &'a dyn DeputyVoteRepository,
}

impl<'a> GetDeputyParticipation<'a> {
    pub fn new(
        profiles: &'a dyn DeputyProfileRepository,
        votes: &'a dyn DeputyVoteRepository,
    ) -> Self {
        Self { profiles, votes }
    }

    pub async fn execute(&self, uid: &str) -> Result<Option<ParticipationView>, RepositoryError> {
        let Ok(uid) = ActorUid::new(uid.trim().to_string()) else {
            return Ok(None);
        };
        let Some(profile) = self
            .profiles
            .load_profile(&uid, CURRENT_LEGISLATURE)
            .await?
        else {
            return Ok(None);
        };
        let periods = MandatePeriods::from_mandates(profile.mandates(), CURRENT_LEGISLATURE);
        let ledger = self
            .votes
            .participation_ledger(&uid, CURRENT_LEGISLATURE)
            .await?;
        Ok(Some(ParticipationView {
            participation: Participation::count(&periods, &ledger),
            periods,
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::fakes::deputy_vote_repository::InMemoryDeputyVoteRepository;
    use crate::application::use_cases::fakes::fixtures::date;
    use crate::domain::actor::{Actor, ActorRole, ActorUid};
    use crate::domain::deputy::{DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate};
    use crate::domain::deputy_participation::{LedgerEntry, NotVotingCause};
    use crate::domain::scrutin::{NonVotingCause, VotePosition};

    fn profiles() -> InMemoryDeputyProfileRepository {
        let actor = Actor::new(
            ActorUid::new("PA111111".into()).unwrap(),
            Some("M.".into()),
            "Jean".into(),
            "Dupont".into(),
            ActorRole::Deputy,
        )
        .unwrap();
        let mandate = DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new("M1".into()).unwrap(),
            actor_uid: ActorUid::new("PA111111".into()).unwrap(),
            legislature: 17,
            constituency: None,
            took_office: Some(date(2024, 7, 8)),
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        });
        let profile = DeputyProfile::from_records(
            actor,
            17,
            None,
            vec![mandate],
            vec![],
            vec![],
            HashMap::new(),
        )
        .unwrap();
        InMemoryDeputyProfileRepository::with_profile(profile)
    }

    fn votes() -> InMemoryDeputyVoteRepository {
        InMemoryDeputyVoteRepository::with_ledger(vec![
            LedgerEntry {
                date: date(2024, 8, 1),
                position: Some(VotePosition::For),
                cause: None,
            },
            LedgerEntry {
                date: date(2024, 8, 2),
                position: None,
                cause: None,
            },
            LedgerEntry {
                date: date(2024, 8, 3),
                position: Some(VotePosition::NotVoting),
                cause: Some(NonVotingCause::new("MG".into()).unwrap()),
            },
        ])
    }

    #[tokio::test]
    async fn should_return_x_out_of_y_with_mandate_periods_when_the_deputy_is_of_the_legislature()
    {
        let profiles = profiles();
        let votes = votes();

        let view = GetDeputyParticipation::new(&profiles, &votes)
            .execute("PA111111")
            .await
            .unwrap()
            .expect("view");

        assert_eq!(view.participation.took_part(), 1);
        assert_eq!(view.participation.held(), 3);
        assert_eq!(
            view.participation.not_voting(),
            &[(
                NotVotingCause::Published(NonVotingCause::new("MG".into()).unwrap()),
                1
            )]
        );
        assert_eq!(view.periods.periods().len(), 1);
        assert_eq!(view.periods.periods()[0].took_office, date(2024, 7, 8));
    }

    #[tokio::test]
    async fn should_return_none_when_the_uid_is_blank() {
        let profiles = profiles();
        let votes = votes();

        let view = GetDeputyParticipation::new(&profiles, &votes)
            .execute("   ")
            .await
            .unwrap();

        assert!(view.is_none());
    }
}
