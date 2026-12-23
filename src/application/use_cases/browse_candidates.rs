use std::collections::HashSet;

use crate::application::ports::candidate_repository::{
    CandidateParliamentaryGroupRecord, CandidateProgramProposalRecord, CandidateRecord,
    CandidateRepository, RepositoryError,
};
use crate::application::ports::deputy_profile_repository::DeputyProfileRepository;
use crate::domain::candidate::CandidateId;
use crate::domain::legislature::CURRENT_LEGISLATURE;
use crate::domain::theme::FamilyCode;

pub const MAX_COMPARED_CANDIDATES: usize = 4;

#[derive(Debug, Clone, Default)]
pub struct BrowseCandidatesCommand {
    pub candidate_ids: Vec<String>,
    pub family: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum BrowseCandidatesError {
    #[error("unknown candidate: {0}")]
    UnknownCandidate(String),
    #[error("at most {MAX_COMPARED_CANDIDATES} candidates can be compared")]
    TooManyCandidates,
    #[error("unknown theme family: {0}")]
    UnknownFamily(String),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

#[derive(Debug, Clone)]
pub struct CandidateComparisonView {
    pub candidates: Vec<CandidateRecord>,
    pub selected: Vec<CandidateRecord>,
    pub proposals: Vec<CandidateProgramProposalRecord>,
    pub parliamentary_groups: Vec<CandidateParliamentaryGroupRecord>,
    pub selected_family: Option<FamilyCode>,
}

pub struct BrowseCandidates<'a> {
    repository: &'a dyn CandidateRepository,
    deputy_profiles: &'a dyn DeputyProfileRepository,
}

impl<'a> BrowseCandidates<'a> {
    pub fn new(
        repository: &'a dyn CandidateRepository,
        deputy_profiles: &'a dyn DeputyProfileRepository,
    ) -> Self {
        Self {
            repository,
            deputy_profiles,
        }
    }

    pub async fn execute(
        &self,
        command: BrowseCandidatesCommand,
    ) -> Result<CandidateComparisonView, BrowseCandidatesError> {
        let selected_family = command
            .family
            .filter(|value| !value.is_empty())
            .map(|value| {
                FamilyCode::parse(&value).map_err(|_| BrowseCandidatesError::UnknownFamily(value))
            })
            .transpose()?;
        let mut candidates = self.repository.list_candidates().await?;
        if candidates
            .iter()
            .any(|candidate| candidate.deputy_link.is_some())
        {
            let linked_deputies: HashSet<String> = match self
                .deputy_profiles
                .list_deputies(CURRENT_LEGISLATURE)
                .await
            {
                Ok(roster) => roster
                    .entries()
                    .iter()
                    .map(|entry| entry.actor().uid().as_str().to_string())
                    .collect(),
                Err(_) => HashSet::new(),
            };
            for candidate in &mut candidates {
                let keep = candidate
                    .deputy_link
                    .as_ref()
                    .is_some_and(|link| linked_deputies.contains(link.deputy_uid().as_str()));
                if !keep {
                    candidate.deputy_link = None;
                }
            }
        }

        let mut seen = HashSet::new();
        let requested: Vec<String> = command
            .candidate_ids
            .into_iter()
            .filter(|id| !id.is_empty() && seen.insert(id.clone()))
            .collect();
        if requested.len() > MAX_COMPARED_CANDIDATES {
            return Err(BrowseCandidatesError::TooManyCandidates);
        }

        let selected: Vec<CandidateRecord> = requested
            .iter()
            .map(|requested_id| {
                candidates
                    .iter()
                    .find(|candidate| candidate.id.as_str() == requested_id)
                    .cloned()
                    .ok_or_else(|| BrowseCandidatesError::UnknownCandidate(requested_id.clone()))
            })
            .collect::<Result<_, _>>()?;
        let selected_ids: Vec<CandidateId> = selected
            .iter()
            .map(|candidate| candidate.id.clone())
            .collect();

        let (proposals, parliamentary_groups) = if selected_ids.is_empty() {
            // Sans sélection, un sujet donne les extraits de toutes les
            // candidatures : la vue « un sujet » les liste toutes, la borne
            // ne vaut que pour le face-à-face.
            match selected_family {
                Some(family) => {
                    let all_ids: Vec<CandidateId> = candidates
                        .iter()
                        .map(|candidate| candidate.id.clone())
                        .collect();
                    let proposals = if all_ids.is_empty() {
                        Vec::new()
                    } else {
                        self.repository
                            .program_proposals(&all_ids, Some(family))
                            .await?
                    };
                    (proposals, Vec::new())
                }
                None => (Vec::new(), Vec::new()),
            }
        } else {
            tokio::try_join!(
                self.repository
                    .program_proposals(&selected_ids, selected_family),
                self.repository.parliamentary_groups(&selected_ids),
            )?
        };

        Ok(CandidateComparisonView {
            candidates,
            selected,
            proposals,
            parliamentary_groups,
            selected_family,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use async_trait::async_trait;

    use super::*;
    use crate::application::ports::deputy_profile_repository::{
        DeputyProfileRepository, RepositoryError,
    };
    use crate::application::use_cases::candidate_fakes::{
        candidate, InMemoryCandidates, REGISTRY,
    };
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::fakes::fixtures::date;
    use crate::domain::actor::{Actor, ActorRole, ActorUid};
    use crate::domain::deputy::{DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate};
    use crate::domain::deputy_link::DeputyLink;
    use crate::domain::deputy_roster::DeputyRoster;
    use crate::domain::legislature::CURRENT_LEGISLATURE;

    const DEPUTY_UID: &str = "PA111111";

    fn linked_candidate(id: &str, deputy_uid: &str) -> CandidateRecord {
        let mut record = candidate(id);
        record.deputy_link = Some(
            DeputyLink::new(
                ActorUid::new(deputy_uid.into()).unwrap(),
                format!("https://www.assemblee-nationale.fr/dyn/deputes/{deputy_uid}"),
                "Assemblee nationale — fiche depute".into(),
            )
            .unwrap(),
        );
        record
    }

    fn deputy_profile(uid: &str) -> DeputyProfile {
        let actor = Actor::new(
            ActorUid::new(uid.into()).unwrap(),
            Some("M.".into()),
            "Jean".into(),
            "Dupont".into(),
            ActorRole::Deputy,
        )
        .unwrap();
        let mandate = DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new(format!("M-{uid}")).unwrap(),
            actor_uid: ActorUid::new(uid.into()).unwrap(),
            legislature: CURRENT_LEGISLATURE,
            constituency: None,
            took_office: Some(date(2024, 7, 8)),
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        });
        DeputyProfile::from_records(
            actor,
            CURRENT_LEGISLATURE,
            None,
            vec![mandate],
            vec![],
            vec![],
            HashMap::new(),
        )
        .unwrap()
    }

    struct UnavailableDeputyProfiles;

    #[async_trait]
    impl DeputyProfileRepository for UnavailableDeputyProfiles {
        async fn load_profile(
            &self,
            _: &ActorUid,
            _: u16,
        ) -> Result<Option<DeputyProfile>, RepositoryError> {
            Err(RepositoryError::Database("unavailable".into()))
        }

        async fn list_deputies(&self, _: u16) -> Result<DeputyRoster, RepositoryError> {
            Err(RepositoryError::Database("unavailable".into()))
        }
    }

    #[tokio::test]
    async fn deduplicates_requested_candidates_without_selecting_anyone_else() {
        let profiles = InMemoryDeputyProfileRepository::default();
        let view = BrowseCandidates::new(&InMemoryCandidates::default(), &profiles)
            .execute(BrowseCandidatesCommand {
                candidate_ids: vec!["candidate-a".into(), "candidate-a".into()],
                family: None,
            })
            .await
            .unwrap();
        assert_eq!(view.selected.len(), 1);
        assert_eq!(view.proposals.len(), 0);
    }

    #[tokio::test]
    async fn rejects_a_candidate_not_in_the_declared_registry() {
        let profiles = InMemoryDeputyProfileRepository::default();
        let error = BrowseCandidates::new(&InMemoryCandidates::default(), &profiles)
            .execute(BrowseCandidatesCommand {
                candidate_ids: vec!["unknown".into()],
                family: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(error, BrowseCandidatesError::UnknownCandidate(_)));
    }

    #[tokio::test]
    async fn a_theme_without_selection_reads_the_excerpts_of_every_candidate() {
        let repository = InMemoryCandidates::default();
        let profiles = InMemoryDeputyProfileRepository::default();
        let view = BrowseCandidates::new(&repository, &profiles)
            .execute(BrowseCandidatesCommand {
                candidate_ids: Vec::new(),
                family: Some("protection-sociale-retraites".into()),
            })
            .await
            .unwrap();
        assert!(view.selected.is_empty());
        let requested = repository.requested_proposals.lock().unwrap();
        assert_eq!(requested.len(), 1);
        assert_eq!(requested[0].0, REGISTRY.map(String::from).to_vec());
        assert_eq!(
            requested[0].1.map(|family| family.as_str().to_string()),
            Some("protection-sociale-retraites".to_string())
        );
    }

    #[tokio::test]
    async fn no_theme_and_no_selection_reads_no_excerpt() {
        let repository = InMemoryCandidates::default();
        let profiles = InMemoryDeputyProfileRepository::default();
        BrowseCandidates::new(&repository, &profiles)
            .execute(BrowseCandidatesCommand::default())
            .await
            .unwrap();
        assert!(repository.requested_proposals.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn the_face_to_face_stays_bounded() {
        let profiles = InMemoryDeputyProfileRepository::default();
        let error = BrowseCandidates::new(&InMemoryCandidates::default(), &profiles)
            .execute(BrowseCandidatesCommand {
                candidate_ids: REGISTRY[..MAX_COMPARED_CANDIDATES + 1]
                    .iter()
                    .map(|id| id.to_string())
                    .collect(),
                family: Some("protection-sociale-retraites".into()),
            })
            .await
            .unwrap_err();
        assert!(matches!(error, BrowseCandidatesError::TooManyCandidates));
    }

    // [RM CANDIDATS/RM-01]
    // [RM CANDIDATS/RM-03]
    #[tokio::test]
    async fn keeps_a_link_when_the_deputy_has_a_17e_fiche() {
        let linked = linked_candidate("candidate-a", DEPUTY_UID);
        let expected_link = linked.deputy_link.clone();
        let repository = InMemoryCandidates::with_records(vec![linked]);
        let profiles = InMemoryDeputyProfileRepository::with_profile(deputy_profile(DEPUTY_UID));

        let view = BrowseCandidates::new(&repository, &profiles)
            .execute(BrowseCandidatesCommand {
                candidate_ids: vec!["candidate-a".into()],
                family: None,
            })
            .await
            .unwrap();

        assert_eq!(view.candidates[0].deputy_link, expected_link);
        assert_eq!(view.selected[0].deputy_link, expected_link);
    }

    // [RM CANDIDATS/RM-01]
    // [RM CANDIDATS/RM-03]
    #[tokio::test]
    async fn drops_a_link_when_the_deputy_has_no_17e_fiche() {
        let repository =
            InMemoryCandidates::with_records(vec![linked_candidate("candidate-a", DEPUTY_UID)]);
        let profiles = InMemoryDeputyProfileRepository::default();

        let view = BrowseCandidates::new(&repository, &profiles)
            .execute(BrowseCandidatesCommand::default())
            .await
            .unwrap();

        assert_eq!(view.candidates.len(), 1);
        assert_eq!(view.candidates[0].id.as_str(), "candidate-a");
        assert!(view.candidates[0].deputy_link.is_none());
    }

    // [RM CANDIDATS/RM-01]
    // [RM CANDIDATS/RM-03]
    #[tokio::test]
    async fn drops_a_link_from_the_selected_list_when_the_deputy_has_no_17e_fiche() {
        let repository =
            InMemoryCandidates::with_records(vec![linked_candidate("candidate-a", DEPUTY_UID)]);
        let profiles = InMemoryDeputyProfileRepository::default();

        let view = BrowseCandidates::new(&repository, &profiles)
            .execute(BrowseCandidatesCommand {
                candidate_ids: vec!["candidate-a".into()],
                family: None,
            })
            .await
            .unwrap();

        assert_eq!(view.selected.len(), 1);
        assert_eq!(view.selected[0].id.as_str(), "candidate-a");
        assert!(view.selected[0].deputy_link.is_none());
        assert!(view.candidates[0].deputy_link.is_none());
    }

    // [RM CANDIDATS/RM-01]
    // [RM CANDIDATS/RM-03]
    #[tokio::test]
    async fn drops_every_link_but_keeps_candidates_when_the_deputy_registry_is_unavailable() {
        let repository = InMemoryCandidates::with_records(vec![
            linked_candidate("candidate-a", "PA111111"),
            linked_candidate("candidate-b", "PA222222"),
        ]);

        let view = BrowseCandidates::new(&repository, &UnavailableDeputyProfiles)
            .execute(BrowseCandidatesCommand::default())
            .await
            .unwrap();

        let ids: Vec<&str> = view
            .candidates
            .iter()
            .map(|candidate| candidate.id.as_str())
            .collect();
        assert_eq!(ids, vec!["candidate-a", "candidate-b"]);
        assert!(view
            .candidates
            .iter()
            .all(|candidate| candidate.deputy_link.is_none()));
    }
}
