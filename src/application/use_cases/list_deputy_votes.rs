use crate::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use std::collections::HashMap;

use crate::application::ports::deputy_vote_repository::{
    DeputyVote, DeputyVoteQuery, DeputyVoteRepository,
};
use crate::application::ports::theme_repository::ThemeRepository;
use crate::domain::actor::ActorUid;
use crate::domain::deputy_participation::MandatePeriods;
use crate::domain::legislature::CURRENT_LEGISLATURE;
use crate::domain::scrutin::VotePosition;
use crate::domain::theme::FamilyCode;

/// Vote d'un depute avec les familles heritees du texte debattu (RM-09).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyVoteItem {
    pub vote: DeputyVote,
    pub families: Vec<FamilyCode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyVotesView {
    pub items: Vec<DeputyVoteItem>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub without_theme: Option<i64>,
    pub periods: MandatePeriods,
}

pub struct ListDeputyVotes<'a> {
    profiles: &'a dyn DeputyProfileRepository,
    votes: &'a dyn DeputyVoteRepository,
    themes: &'a dyn ThemeRepository,
}

impl<'a> ListDeputyVotes<'a> {
    pub fn new(
        profiles: &'a dyn DeputyProfileRepository,
        votes: &'a dyn DeputyVoteRepository,
        themes: &'a dyn ThemeRepository,
    ) -> Self {
        Self {
            profiles,
            votes,
            themes,
        }
    }

    pub async fn execute(
        &self,
        uid: &str,
        page: i64,
        per_page: i64,
        family: Option<FamilyCode>,
        position: Option<VotePosition>,
    ) -> Result<Option<DeputyVotesView>, RepositoryError> {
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
        let query = DeputyVoteQuery::new(CURRENT_LEGISLATURE, page, per_page, family, position);
        let voted = self.votes.votes_of(&uid, &query).await?;
        let mut families = if voted.items.is_empty() {
            HashMap::new()
        } else {
            let uids: Vec<String> = voted.items.iter().map(|v| v.scrutin_uid.clone()).collect();
            self.themes.families_of_scrutins(&uids).await?
        };
        let items = voted
            .items
            .into_iter()
            .map(|vote| {
                let families = families
                    .remove(&vote.scrutin_uid)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|assigned| assigned.family)
                    .collect();
                DeputyVoteItem { vote, families }
            })
            .collect();
        Ok(Some(DeputyVotesView {
            items,
            page: query.page(),
            per_page: query.per_page(),
            total: voted.total,
            without_theme: voted.without_theme,
            periods,
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::application::ports::deputy_vote_repository::DeputyVotePage;
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::fakes::deputy_vote_repository::InMemoryDeputyVoteRepository;
    use crate::application::use_cases::fakes::fixtures::date;
    use crate::application::use_cases::fakes::theme_repository::{
        assigned, InMemoryThemeRepository,
    };
    use crate::domain::actor::{Actor, ActorRole, ActorUid, GroupUid};
    use crate::domain::deputy::{
        DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate, PublishedGroup,
    };

    fn profiles(end_cause: Option<&str>) -> InMemoryDeputyProfileRepository {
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
            ended: end_cause.map(|_| date(2025, 3, 1)),
            entry_cause: None,
            end_cause: end_cause.map(str::to_string),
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

    fn vote() -> DeputyVote {
        DeputyVote {
            scrutin_uid: "VTANR5L17V1".into(),
            number: "1".into(),
            legislature: 17,
            date: date(2024, 10, 1),
            subject: "l'ensemble du projet de loi".into(),
            ballot_type_label: "SOR".into(),
            outcome_label: "adopté".into(),
            position: VotePosition::For,
            cause: None,
            by_delegation: false,
            group: PublishedGroup::Known {
                uid: GroupUid::new("PO1".into()).unwrap(),
                label: Some("Groupe".into()),
            },
            correction: None,
        }
    }

    #[tokio::test]
    async fn should_return_the_page_with_families_inherited_from_debated_texts_when_the_deputy_has_votes(
    ) {
        let profiles = profiles(None);
        let votes = InMemoryDeputyVoteRepository::with_page(DeputyVotePage {
            items: vec![vote()],
            total: 1,
            without_theme: Some(0),
        });
        let themes = InMemoryThemeRepository::default();
        themes.scrutin_families.lock().unwrap().insert(
            "VTANR5L17V1".into(),
            vec![assigned(FamilyCode::Logement, date(2024, 11, 1))],
        );

        let view = ListDeputyVotes::new(&profiles, &votes, &themes)
            .execute("PA111111", 1, 20, None, None)
            .await
            .unwrap()
            .expect("view");

        assert_eq!(view.total, 1);
        assert_eq!(view.without_theme, Some(0));
        assert_eq!(view.items.len(), 1);
        assert_eq!(view.items[0].vote, vote());
        assert_eq!(view.items[0].families, vec![FamilyCode::Logement]);
    }

    #[tokio::test]
    async fn should_return_an_empty_page_with_mandate_periods_and_end_causes_when_the_deputy_has_no_vote(
    ) {
        let profiles = profiles(Some("Démission"));
        let votes = InMemoryDeputyVoteRepository::default();
        let themes = InMemoryThemeRepository::default();

        let view = ListDeputyVotes::new(&profiles, &votes, &themes)
            .execute("PA111111", 1, 20, None, None)
            .await
            .unwrap()
            .expect("view");

        assert!(view.items.is_empty());
        assert_eq!(view.total, 0);
        let periods = view.periods.periods();
        assert_eq!(periods.len(), 1);
        assert_eq!(periods[0].took_office, date(2024, 7, 8));
        assert_eq!(periods[0].ended, Some(date(2025, 3, 1)));
        assert_eq!(periods[0].end_cause.as_deref(), Some("Démission"));
    }

    #[tokio::test]
    async fn should_return_none_when_the_uid_is_not_a_deputy_of_the_legislature() {
        let profiles = profiles(None);
        let votes = InMemoryDeputyVoteRepository::default();
        let themes = InMemoryThemeRepository::default();

        let view = ListDeputyVotes::new(&profiles, &votes, &themes)
            .execute("PA999999", 1, 20, None, None)
            .await
            .unwrap();

        assert!(view.is_none());
    }
}
