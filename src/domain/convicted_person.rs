//! Personne désignée par une condamnation : jamais rattachée par son seul nom.

use crate::domain::actor::ActorUid;
use crate::domain::candidate::CandidateId;
use crate::domain::conviction_record::ConvictionError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikidataId(String);

impl WikidataId {
    pub fn parse(raw: &str) -> Result<Self, ConvictionError> {
        let well_formed = raw.strip_prefix('Q').is_some_and(|number| {
            !number.is_empty()
                && !number.starts_with('0')
                && number.bytes().all(|byte| byte.is_ascii_digit())
        });
        if !well_formed {
            return Err(ConvictionError::InvalidWikidataId);
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FicheKind {
    Deputy,
    GovernmentMember,
    Candidate,
}

impl FicheKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Deputy => "deputy",
            Self::GovernmentMember => "government_member",
            Self::Candidate => "candidate",
        }
    }
}

/// Fiche dont on demande les condamnations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FicheRef {
    Actor(ActorUid),
    Candidate(CandidateId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fiche {
    pub kind: FicheKind,
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvictedPerson {
    actor: Option<ActorUid>,
    candidate: Option<CandidateId>,
    wikidata: WikidataId,
}

impl ConvictedPerson {
    pub fn new(
        actor: Option<ActorUid>,
        candidate: Option<CandidateId>,
        wikidata: WikidataId,
    ) -> Result<Self, ConvictionError> {
        if actor.is_none() && candidate.is_none() {
            return Err(ConvictionError::MissingFiche);
        }
        Ok(Self {
            actor,
            candidate,
            wikidata,
        })
    }

    pub fn actor(&self) -> Option<&ActorUid> {
        self.actor.as_ref()
    }

    pub fn candidate(&self) -> Option<&CandidateId> {
        self.candidate.as_ref()
    }

    pub fn wikidata(&self) -> &WikidataId {
        &self.wikidata
    }

    pub fn shares_identity_with(&self, other: &Self) -> bool {
        self.wikidata == other.wikidata
            || (self.actor.is_some() && self.actor == other.actor)
            || (self.candidate.is_some() && self.candidate == other.candidate)
    }

    pub fn is_known_by(&self, fiches: &[Fiche]) -> bool {
        self.is_known_beyond(None, fiches)
    }

    /// L'existence n'est exigée que des fiches que `kept` ne désigne pas déjà.
    pub fn is_known_beyond(&self, kept: Option<&Self>, fiches: &[Fiche]) -> bool {
        let actor_known = self.actor.as_ref().is_none_or(|actor| {
            kept.and_then(Self::actor) == Some(actor)
                || fiches
                    .iter()
                    .any(|fiche| fiche.kind != FicheKind::Candidate && fiche.id == actor.as_str())
        });
        let candidate_known = self.candidate.as_ref().is_none_or(|candidate| {
            kept.and_then(Self::candidate) == Some(candidate)
                || fiches.iter().any(|fiche| {
                    fiche.kind == FicheKind::Candidate && fiche.id == candidate.as_str()
                })
        });
        actor_known && candidate_known
    }

    /// Même élément Wikidata, et toutes les fiches de `other` conservées.
    pub fn extends(&self, other: &Self) -> bool {
        self.wikidata == other.wikidata
            && (other.actor.is_none() || self.actor == other.actor)
            && (other.candidate.is_none() || self.candidate == other.candidate)
    }

    /// `fiches` ne porte que le député lié à la candidature par une source : toute fiche député
    /// reçue complète la personne.
    pub fn completed_with(mut self, fiches: &[Fiche]) -> Result<Self, ConvictionError> {
        for fiche in fiches
            .iter()
            .filter(|fiche| fiche.kind == FicheKind::Deputy)
        {
            let linked =
                ActorUid::new(fiche.id.clone()).map_err(|_| ConvictionError::ConflictingActor)?;
            if self.actor.get_or_insert_with(|| linked.clone()) != &linked {
                return Err(ConvictionError::ConflictingActor);
            }
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor(uid: &str) -> Option<ActorUid> {
        Some(ActorUid::new(uid.into()).unwrap())
    }

    fn candidate(id: &str) -> Option<CandidateId> {
        Some(CandidateId::new(id.into()).unwrap())
    }

    fn wikidata(id: &str) -> WikidataId {
        WikidataId::parse(id).unwrap()
    }

    fn person(
        actor_uid: Option<ActorUid>,
        candidate_id: Option<CandidateId>,
        wikidata_id: &str,
    ) -> ConvictedPerson {
        ConvictedPerson::new(actor_uid, candidate_id, wikidata(wikidata_id)).unwrap()
    }

    fn fiche(kind: FicheKind, id: &str) -> Fiche {
        Fiche {
            kind,
            id: id.into(),
            name: "Personne Fictive".into(),
        }
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn accepts_an_actor_a_candidate_or_both() {
        for (actor_uid, candidate_id) in [
            (actor("PA000001"), None),
            (None, candidate("personne-fictive")),
            (actor("PA000001"), candidate("personne-fictive")),
        ] {
            let designated = person(actor_uid.clone(), candidate_id.clone(), "Q42");

            assert_eq!(designated.actor(), actor_uid.as_ref());
            assert_eq!(designated.candidate(), candidate_id.as_ref());
            assert_eq!(designated.wikidata().as_str(), "Q42");
        }
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn refuses_a_person_without_any_fiche() {
        let refused = ConvictedPerson::new(None, None, wikidata("Q42")).unwrap_err();

        assert_eq!(refused.field(), Some("person"));
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn refuses_a_malformed_wikidata_identifier() {
        for raw in [
            "",
            "42",
            "Q",
            "Q0",
            "Q012",
            "Q12a",
            "https://www.wikidata.org/wiki/Q42",
        ] {
            let refused = WikidataId::parse(raw).unwrap_err();

            assert_eq!(refused.field(), Some("wikidata_id"), "{raw:?}");
        }
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn shares_an_identity_through_wikidata_or_a_common_fiche() {
        let known = person(actor("PA000001"), candidate("personne-fictive"), "Q42");

        assert!(known.shares_identity_with(&person(actor("PA000002"), None, "Q42")));
        assert!(known.shares_identity_with(&person(actor("PA000001"), None, "Q7")));
        assert!(known.shares_identity_with(&person(None, candidate("personne-fictive"), "Q7")));
        assert!(!known.shares_identity_with(&person(
            actor("PA000002"),
            candidate("autre-personne"),
            "Q7"
        )));
        assert!(!person(actor("PA000001"), None, "Q42").shares_identity_with(&person(
            None,
            candidate("personne-fictive"),
            "Q7"
        )));
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn is_known_only_when_every_designated_fiche_exists() {
        let both = person(actor("PA000001"), candidate("personne-fictive"), "Q42");
        let deputy = fiche(FicheKind::Deputy, "PA000001");
        let minister = fiche(FicheKind::GovernmentMember, "PA000001");
        let candidacy = fiche(FicheKind::Candidate, "personne-fictive");

        assert!(both.is_known_by(&[deputy.clone(), candidacy.clone()]));
        assert!(both.is_known_by(&[minister, candidacy.clone()]));
        assert!(!both.is_known_by(std::slice::from_ref(&deputy)));
        assert!(!both.is_known_by(&[candidacy]));
        assert!(!person(actor("PA000002"), None, "Q42").is_known_by(&[deputy]));
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn is_completed_with_the_deputy_linked_to_the_candidacy() {
        let fiches = [
            fiche(FicheKind::Candidate, "personne-fictive"),
            fiche(FicheKind::Deputy, "PA000001"),
        ];

        let completed = person(None, candidate("personne-fictive"), "Q42")
            .completed_with(&fiches)
            .unwrap();

        assert_eq!(
            completed,
            person(actor("PA000001"), candidate("personne-fictive"), "Q42")
        );
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn refuses_a_candidacy_linked_to_another_actor() {
        let fiches = [
            fiche(FicheKind::Deputy, "PA000002"),
            fiche(FicheKind::Candidate, "personne-fictive"),
            fiche(FicheKind::Deputy, "PA000001"),
        ];

        let refused = person(actor("PA000002"), candidate("personne-fictive"), "Q42")
            .completed_with(&fiches)
            .unwrap_err();

        assert_eq!(refused.field(), Some("person"));
    }

    // [RM CONDAMNATIONS/RM-04]
    #[test]
    fn names_each_fiche_kind() {
        assert_eq!(FicheKind::Deputy.as_str(), "deputy");
        assert_eq!(FicheKind::GovernmentMember.as_str(), "government_member");
        assert_eq!(FicheKind::Candidate.as_str(), "candidate");
    }
}
