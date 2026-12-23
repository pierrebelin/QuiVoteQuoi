use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::application::ports::candidate_repository::{
    CandidateParliamentaryGroupRecord, CandidateProgramProposalRecord, CandidateRecord,
    ChangeExcerpt, ChangedSourceRecord, PoliticalOrganizationRecord,
};
use crate::application::use_cases::browse_candidates::{
    BrowseCandidatesCommand, CandidateComparisonView, MAX_COMPARED_CANDIDATES,
};
use crate::domain::deputy_link::DeputyLink;

/// Pas de verdict sur l'alignement : les deux ensembles de sources restent
/// visibles séparément pour que le lecteur puisse les consulter.
pub const GROUPS_NOTE: &str = "Un parti ou un soutien de campagne n'est pas un groupe parlementaire. Les groupes affichés ici ne le sont que lorsqu'une source les relie explicitement à la candidature ; leurs votes restent des votes de groupe, pas des votes du candidat.";
pub const PROPOSALS_NOTE: &str = "Les propositions sont des extraits attribués à leur programme ou à une autre source primaire. Le site ne les résume pas et ne calcule aucun indicateur d'alignement.";
pub const DECLARATION_NOTE: &str = "Seules les candidatures accompagnées d'une déclaration publique primaire sont référencées. La liste s'enrichit au fil des déclarations vérifiables.";

#[derive(Debug, Deserialize)]
pub struct CandidateListQuery {
    pub theme: Option<String>,
    /// Identifiants stables, séparés par une virgule, dans l'ordre voulu.
    pub candidats: Option<String>,
}

impl From<CandidateListQuery> for BrowseCandidatesCommand {
    fn from(query: CandidateListQuery) -> Self {
        Self {
            family: query.theme,
            candidate_ids: query
                .candidats
                .unwrap_or_default()
                .split(',')
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PoliticalOrganizationDto {
    pub label: String,
    pub official_url: Option<String>,
    pub source_url: String,
    pub source_label: String,
}

impl From<&PoliticalOrganizationRecord> for PoliticalOrganizationDto {
    fn from(value: &PoliticalOrganizationRecord) -> Self {
        Self {
            label: value.label.clone(),
            official_url: value.official_url.clone(),
            source_url: value.source_url.clone(),
            source_label: value.source_label.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DeputyLinkDto {
    pub deputy_uid: String,
    pub source_url: String,
    pub source_label: String,
}

impl From<&DeputyLink> for DeputyLinkDto {
    fn from(value: &DeputyLink) -> Self {
        Self {
            deputy_uid: value.deputy_uid().as_str().to_string(),
            source_url: value.source_url().to_string(),
            source_label: value.source_label().to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CandidateDto {
    pub id: String,
    pub display_name: String,
    pub declared_on: NaiveDate,
    pub declaration_source_url: String,
    pub declaration_source_label: String,
    pub official_site_url: Option<String>,
    pub program_url: Option<String>,
    pub deputy_link: Option<DeputyLinkDto>,
    pub has_program_excerpts: bool,
    pub political_organizations: Vec<PoliticalOrganizationDto>,
}

impl From<&CandidateRecord> for CandidateDto {
    fn from(value: &CandidateRecord) -> Self {
        Self {
            id: value.id.as_str().to_string(),
            display_name: value.display_name.clone(),
            declared_on: value.declared_on,
            declaration_source_url: value.declaration_source_url.clone(),
            declaration_source_label: value.declaration_source_label.clone(),
            official_site_url: value.official_site_url.clone(),
            program_url: value.program_url.clone(),
            deputy_link: value.deputy_link.as_ref().map(DeputyLinkDto::from),
            has_program_excerpts: value.has_program_excerpts,
            political_organizations: value
                .organizations
                .iter()
                .map(PoliticalOrganizationDto::from)
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CandidateProgramProposalDto {
    pub candidate_id: String,
    pub theme_code: String,
    pub excerpt: String,
    pub source_url: String,
    pub source_label: String,
    pub source_published_on: Option<NaiveDate>,
}

impl From<&CandidateProgramProposalRecord> for CandidateProgramProposalDto {
    fn from(value: &CandidateProgramProposalRecord) -> Self {
        Self {
            candidate_id: value.candidate_id.as_str().to_string(),
            theme_code: value.family.as_str().to_string(),
            excerpt: value.excerpt.clone(),
            source_url: value.source_url.clone(),
            source_label: value.source_label.clone(),
            source_published_on: value.source_published_on,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CandidateParliamentaryGroupDto {
    pub candidate_id: String,
    pub group_uid: String,
    pub abbrev: String,
    pub label: String,
    pub color: Option<String>,
    pub linked_on: NaiveDate,
    pub source_url: String,
    pub source_label: String,
}

impl From<&CandidateParliamentaryGroupRecord> for CandidateParliamentaryGroupDto {
    fn from(value: &CandidateParliamentaryGroupRecord) -> Self {
        Self {
            candidate_id: value.candidate_id.as_str().to_string(),
            group_uid: value.group_uid.clone(),
            abbrev: value.abbrev.clone(),
            label: value.label.clone(),
            color: value.color.clone(),
            linked_on: value.linked_on,
            source_url: value.source_url.clone(),
            source_label: value.source_label.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CandidateComparisonResponse {
    pub candidates: Vec<CandidateDto>,
    pub selected: Vec<CandidateDto>,
    pub proposals: Vec<CandidateProgramProposalDto>,
    pub parliamentary_groups: Vec<CandidateParliamentaryGroupDto>,
    pub selected_theme: Option<String>,
    pub max_compared_candidates: usize,
    pub declaration_note: &'static str,
    pub proposals_note: &'static str,
    pub groups_note: &'static str,
}

impl From<CandidateComparisonView> for CandidateComparisonResponse {
    fn from(value: CandidateComparisonView) -> Self {
        Self {
            candidates: value.candidates.iter().map(CandidateDto::from).collect(),
            selected: value.selected.iter().map(CandidateDto::from).collect(),
            proposals: value
                .proposals
                .iter()
                .map(CandidateProgramProposalDto::from)
                .collect(),
            parliamentary_groups: value
                .parliamentary_groups
                .iter()
                .map(CandidateParliamentaryGroupDto::from)
                .collect(),
            selected_theme: value
                .selected_family
                .map(|family| family.as_str().to_string()),
            max_compared_candidates: MAX_COMPARED_CANDIDATES,
            declaration_note: DECLARATION_NOTE,
            proposals_note: PROPOSALS_NOTE,
            groups_note: GROUPS_NOTE,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ChangedSourcesQuery {
    /// Fenêtre de recherche en jours (7 par défaut, 90 au plus).
    pub jours: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ChangedSourceDto {
    pub source_url: String,
    pub changed_at: chrono::DateTime<chrono::Utc>,
    pub candidates: Vec<String>,
    /// `null` quand la lecture précédente n'avait pas gardé son texte.
    pub excerpt: Option<ChangeExcerptDto>,
}

/// Fragments ajoutés et retirés, tronqués ; les totaux comptent tout.
#[derive(Debug, Serialize)]
pub struct ChangeExcerptDto {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub added_total: u32,
    pub removed_total: u32,
}

impl From<ChangeExcerpt> for ChangeExcerptDto {
    fn from(excerpt: ChangeExcerpt) -> Self {
        Self {
            added: excerpt.added,
            removed: excerpt.removed,
            added_total: excerpt.added_total,
            removed_total: excerpt.removed_total,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ChangedSourcesResponse {
    pub changed_sources: Vec<ChangedSourceDto>,
}

impl From<Vec<ChangedSourceRecord>> for ChangedSourcesResponse {
    fn from(records: Vec<ChangedSourceRecord>) -> Self {
        Self {
            changed_sources: records
                .into_iter()
                .map(|record| ChangedSourceDto {
                    source_url: record.source_url,
                    changed_at: record.changed_at,
                    candidates: record.candidate_names,
                    excerpt: record.excerpt.map(Into::into),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::domain::actor::ActorUid;
    use crate::domain::candidate::CandidateId;
    use crate::domain::deputy_link::DeputyLink;

    fn record_with_link(link: Option<DeputyLink>) -> CandidateRecord {
        CandidateRecord {
            id: CandidateId::new("candidate-a".into()).unwrap(),
            display_name: "Candidate A".into(),
            declared_on: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            declaration_source_url: "https://example.test/declaration".into(),
            declaration_source_label: "Déclaration".into(),
            official_site_url: None,
            program_url: None,
            deputy_link: link,
            has_program_excerpts: false,
            organizations: Vec::new(),
        }
    }

    fn deputy_link() -> DeputyLink {
        DeputyLink::new(
            ActorUid::new("PA111111".into()).unwrap(),
            "https://www.assemblee-nationale.fr/dyn/deputes/PA111111".into(),
            "Assemblee nationale — fiche depute".into(),
        )
        .unwrap()
    }

    fn json_of(record: &CandidateRecord) -> Value {
        serde_json::to_value(CandidateDto::from(record)).unwrap()
    }

    // [RM CANDIDATS/RM-02]
    // [RM CANDIDATS/RM-06]
    #[test]
    fn maps_the_deputy_link_with_its_deputy_and_source() {
        let json = json_of(&record_with_link(Some(deputy_link())));

        assert_eq!(json["deputy_link"]["deputy_uid"], "PA111111");
        assert_eq!(
            json["deputy_link"]["source_url"],
            "https://www.assemblee-nationale.fr/dyn/deputes/PA111111"
        );
        assert_eq!(
            json["deputy_link"]["source_label"],
            "Assemblee nationale — fiche depute"
        );
    }

    // [RM CANDIDATS/RM-06]
    #[test]
    fn omits_the_deputy_link_when_the_candidate_has_none() {
        let json = json_of(&record_with_link(None));

        assert_eq!(json.get("deputy_link"), Some(&Value::Null));
    }

    // [RM CANDIDATS/RM-02]
    // [RM CANDIDATS/RM-05]
    // [RM CANDIDATS/RM-06]
    #[test]
    fn exposes_only_the_deputy_and_source_beside_the_link() {
        let json = json_of(&record_with_link(Some(deputy_link())));

        let mut keys: Vec<&str> = json["deputy_link"]
            .as_object()
            .map(|link| link.keys().map(String::as_str).collect())
            .unwrap_or_default();
        keys.sort_unstable();
        assert_eq!(keys, vec!["deputy_uid", "source_label", "source_url"]);
    }
}
