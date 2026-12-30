//! Route des candidatures 2027 : le lien vers la fiche d'un depute et sa source
//! sont exposes quand la fiche existe en 17e, `null` sinon ou si le repertoire
//! est indisponible (CANDIDATS RM-02, RM-03, RM-06, CU-02).
//!
//! Pool Postgres en `connect_lazy` : seuls les ports candidature et fiches de
//! depute sont doubles, aucun autre port n'est lu par la route, le test tourne
//! sans base.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::candidate_repository::{
    CandidateParliamentaryGroupRecord, CandidateProgramProposalRecord, CandidateRecord,
    CandidateRepository, ChangedSourceRecord, ProposalChange, RepositoryError,
};
use quivotequoi::application::ports::deputy_profile_repository::DeputyProfileRepository;
use quivotequoi::domain::actor::{Actor, ActorRole, ActorUid};
use quivotequoi::domain::candidate::CandidateId;
use quivotequoi::domain::deputy::{DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate};
use quivotequoi::domain::deputy_link::DeputyLink;
use quivotequoi::domain::deputy_roster::{DeputyRoster, RosterEntry};
use quivotequoi::domain::theme::FamilyCode;
use quivotequoi::infrastructure::legifrance::unavailable::UnavailableLegalTextSource;
use quivotequoi::infrastructure::llm::unavailable_brief_generator::UnavailableBriefGenerator;
use quivotequoi::infrastructure::llm::unavailable_classifier::UnavailableThemeClassifier;
use quivotequoi::infrastructure::llm::unavailable_dossier_summary::UnavailableDossierSummaryGenerator;
use quivotequoi::infrastructure::national_assembly::actor_client::AmoActorClient;
use quivotequoi::infrastructure::national_assembly::amendment_client::AmendmentClient;
use quivotequoi::infrastructure::national_assembly::client::NationalAssemblyClient;
use quivotequoi::infrastructure::national_assembly::scrutin_client::ScrutinClient;
use quivotequoi::infrastructure::national_assembly::sitting_record_client::SittingRecordClient;
use quivotequoi::infrastructure::national_assembly::text_version_client::TextVersionClient;
use quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository;
use quivotequoi::infrastructure::persistence::pg_amendment_repository::PgAmendmentRepository;
use quivotequoi::infrastructure::persistence::pg_brief_line_repository::PgBriefLineRepository;
use quivotequoi::infrastructure::persistence::pg_budget_repository::PgBudgetRepository;
use quivotequoi::infrastructure::persistence::pg_dossier_repository::PgDossierRepository;
use quivotequoi::infrastructure::persistence::pg_final_vote_repository::PgFinalVoteRepository;
use quivotequoi::infrastructure::persistence::pg_group_repository::PgGroupRepository;
use quivotequoi::infrastructure::persistence::pg_scrutin_repository::PgScrutinRepository;
use quivotequoi::infrastructure::persistence::pg_text_version_repository::PgTextVersionRepository;
use quivotequoi::infrastructure::persistence::pg_theme_repository::PgThemeRepository;
use quivotequoi::infrastructure::persistence::pg_vote_explanation_repository::PgVoteExplanationRepository;
use quivotequoi::AppState;

const DEPUTY_UID: &str = "PA111111";
const SOURCE_URL: &str = "https://www.assemblee-nationale.fr/dyn/deputes/PA111111";
const SOURCE_LABEL: &str = "Assemblee nationale — fiche depute";

fn candidate(id: &str, deputy_uid: Option<&str>) -> CandidateRecord {
    CandidateRecord {
        id: CandidateId::new(id.to_string()).unwrap(),
        display_name: format!("Candidat {id}"),
        declared_on: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        declaration_source_url: "https://example.test/declaration".into(),
        declaration_source_label: "Déclaration".into(),
        official_site_url: None,
        program_url: None,
        deputy_link: deputy_uid.map(|uid| {
            DeputyLink::new(
                ActorUid::new(uid.to_string()).unwrap(),
                format!("https://www.assemblee-nationale.fr/dyn/deputes/{uid}"),
                SOURCE_LABEL.into(),
            )
            .unwrap()
        }),
        has_program_excerpts: false,
        organizations: Vec::new(),
    }
}

fn roster_entry(legislature: u16, uid: &str) -> Option<RosterEntry> {
    let actor_uid = ActorUid::new(uid.to_string()).ok()?;
    let actor = Actor::new(
        actor_uid.clone(),
        None,
        "Jean".to_string(),
        "Dupont".to_string(),
        ActorRole::Deputy,
    )
    .ok()?;
    let mandate = DeputyMandate::new(NewDeputyMandate {
        uid: MandateUid::new(format!("M-{uid}")).ok()?,
        actor_uid,
        legislature,
        constituency: None,
        took_office: Some(NaiveDate::from_ymd_opt(2024, 7, 8).unwrap()),
        ended: None,
        entry_cause: None,
        end_cause: None,
        resumed_mandate: None,
        substitute: None,
    });
    RosterEntry::from_records(legislature, actor, vec![mandate], Vec::new())
}

// Local : seul le port candidatures de cette route est lu, les candidatures
// sont servies telles quelles ; aucun autre parcours du depot n'est exerce.
struct FixedCandidates {
    records: Vec<CandidateRecord>,
}

#[async_trait]
impl CandidateRepository for FixedCandidates {
    async fn proposal_changes_between(
        &self,
        _: NaiveDate,
        _: NaiveDate,
    ) -> Result<Vec<ProposalChange>, RepositoryError> {
        Ok(Vec::new())
    }

    async fn changed_sources(
        &self,
        _: DateTime<Utc>,
    ) -> Result<Vec<ChangedSourceRecord>, RepositoryError> {
        Ok(Vec::new())
    }

    async fn list_candidates(&self) -> Result<Vec<CandidateRecord>, RepositoryError> {
        Ok(self.records.clone())
    }

    async fn program_proposals(
        &self,
        _: &[CandidateId],
        _: Option<FamilyCode>,
    ) -> Result<Vec<CandidateProgramProposalRecord>, RepositoryError> {
        Ok(Vec::new())
    }

    async fn parliamentary_groups(
        &self,
        _: &[CandidateId],
    ) -> Result<Vec<CandidateParliamentaryGroupRecord>, RepositoryError> {
        Ok(Vec::new())
    }
}

enum DeputyRegistry {
    Roster(Vec<&'static str>),
    Unavailable,
}

// Local : le repertoire 17e est soit une liste d'uids, soit indisponible, ce
// dernier cas n'etant porte par aucun fake partage.
struct FakeDeputyProfiles {
    registry: DeputyRegistry,
}

impl FakeDeputyProfiles {
    fn roster(uids: &[&'static str]) -> Self {
        Self {
            registry: DeputyRegistry::Roster(uids.to_vec()),
        }
    }

    fn unavailable() -> Self {
        Self {
            registry: DeputyRegistry::Unavailable,
        }
    }
}

#[async_trait]
impl DeputyProfileRepository for FakeDeputyProfiles {
    async fn load_profile(
        &self,
        _: &ActorUid,
        _: u16,
    ) -> Result<Option<DeputyProfile>, RepositoryError> {
        Ok(None)
    }

    async fn list_deputies(&self, legislature: u16) -> Result<DeputyRoster, RepositoryError> {
        match &self.registry {
            DeputyRegistry::Unavailable => Err(RepositoryError::Database("unavailable".into())),
            DeputyRegistry::Roster(uids) => {
                let entries = uids
                    .iter()
                    .filter_map(|uid| roster_entry(legislature, uid))
                    .collect();
                Ok(DeputyRoster::from_entries(legislature, entries))
            }
        }
    }
}

fn state_with(
    candidates: Vec<CandidateRecord>,
    deputy_profiles: Arc<dyn DeputyProfileRepository>,
) -> AppState {
    let db = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy("postgresql://unused:unused@127.0.0.1:1/unused")
        .expect("chaîne de connexion valide, aucune connexion ouverte");

    AppState {
        health_probe: Arc::new(
            quivotequoi::infrastructure::persistence::pg_health_probe::PgHealthProbe::new(db.clone()),
        ),
        assembly_source: Arc::new(NationalAssemblyClient::new()),
        candidate_repository: Arc::new(FixedCandidates {
            records: candidates,
        }),
        dossier_repository: Arc::new(PgDossierRepository::new(db.clone())),
        decision_vote_repository: Arc::new(PgDossierRepository::new(db.clone())),
        dossier_group_actions_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_dossier_group_actions_repository::PgDossierGroupActionsRepository::new(db.clone()),
        ),
        dossier_summary_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_dossier_summary_repository::PgDossierSummaryRepository::new(db.clone()),
        ),
        dossier_summary_generator: Arc::new(UnavailableDossierSummaryGenerator),
        actor_source: Arc::new(AmoActorClient::new()),
        actor_repository: Arc::new(PgActorRepository::new(db.clone())),
        deputy_initiatives: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_initiative_repository::PgDeputyInitiativeRepository::new(db.clone()),
        ),
        deputy_profiles,
        deputy_votes: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_vote_repository::PgDeputyVoteRepository::new(db.clone()),
        ),
        scrutin_source: Arc::new(ScrutinClient::new()),
        amendment_source: Arc::new(AmendmentClient::new()),
        scrutin_repository: Arc::new(PgScrutinRepository::new(db.clone())),
        amendment_repository: Arc::new(PgAmendmentRepository::new(db.clone())),
        amendment_citation_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_amendment_citation_repository::PgAmendmentCitationRepository::new(db.clone()),
        ),
        ingestion_journal: Arc::new(
            quivotequoi::infrastructure::persistence::pg_ingestion_journal::PgIngestionJournal::new(db.clone()),
        ),
        final_vote_repository: Arc::new(PgFinalVoteRepository::new(db.clone())),
        group_repository: Arc::new(PgGroupRepository::new(db.clone())),
        theme_repository: Arc::new(PgThemeRepository::new(db.clone())),
        site_news_catalog: Arc::new(
            quivotequoi::infrastructure::content::json_site_news_catalog::JsonSiteNewsCatalog::embedded()
                .expect("content/nouveautes.json is valid"),
        ),
        theme_classifier: Arc::new(UnavailableThemeClassifier),
        text_version_source: Arc::new(TextVersionClient::new()),
        text_version_repository: Arc::new(PgTextVersionRepository::new(db.clone())),
        legal_text_source: Arc::new(UnavailableLegalTextSource),
        brief_generator: Arc::new(UnavailableBriefGenerator),
        brief_line_repository: Arc::new(PgBriefLineRepository::new(db.clone())),
        budget_repository: Arc::new(PgBudgetRepository::new(db.clone())),
        sitting_record_source: Arc::new(SittingRecordClient::new()),
        vote_explanation_repository: Arc::new(PgVoteExplanationRepository::new(db.clone())),
        conviction_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_conviction_repository::PgConvictionRepository::new(db.clone()),
        ),
        interest_declaration_source: Arc::new(
            quivotequoi::infrastructure::hatvp::declaration_client::HatvpDeclarationClient::new(),
        ),
        interest_declaration_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_interest_declaration_repository::PgInterestDeclarationRepository::new(db.clone()),
        ),
        government_decree_source: Arc::new(
            quivotequoi::infrastructure::journal_officiel::decree_client::DilaGovernmentDecreeSource::new(),
        ),
        government_decree_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_government_decree_repository::PgGovernmentDecreeRepository::new(db),
        ),
    }
}

async fn get(state: AppState, uri: &str) -> (StatusCode, Value) {
    let router = create_router(state, AdminGuard::closed());
    let request = Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json = serde_json::from_slice(&bytes).unwrap();
    (status, json)
}

#[tokio::test]
async fn serves_the_deputy_link_and_its_source_for_a_linked_candidate() {
    let state = state_with(
        vec![candidate("candidate-a", Some(DEPUTY_UID))],
        Arc::new(FakeDeputyProfiles::roster(&[DEPUTY_UID])),
    );

    let (status, json) = get(state, "/api/candidats-2027").await;

    assert_eq!(status, StatusCode::OK);
    let link = &json["candidates"][0]["deputy_link"];
    assert_eq!(link["deputy_uid"], DEPUTY_UID);
    assert_eq!(link["source_url"], SOURCE_URL);
    assert_eq!(link["source_label"], SOURCE_LABEL);
}

#[tokio::test]
async fn omits_the_deputy_link_when_the_deputy_has_no_17e_fiche() {
    let state = state_with(
        vec![candidate("candidate-a", Some(DEPUTY_UID))],
        Arc::new(FakeDeputyProfiles::roster(&[])),
    );

    let (status, json) = get(state, "/api/candidats-2027").await;

    assert_eq!(status, StatusCode::OK);
    let exposed = json["candidates"][0].as_object().unwrap();
    assert_eq!(exposed["id"], "candidate-a");
    assert_eq!(exposed.get("deputy_link"), Some(&Value::Null));
}

#[tokio::test]
async fn keeps_the_candidate_list_when_the_deputy_registry_is_unavailable() {
    let state = state_with(
        vec![
            candidate("candidate-a", Some("PA111111")),
            candidate("candidate-b", Some("PA222222")),
        ],
        Arc::new(FakeDeputyProfiles::unavailable()),
    );

    let (status, json) = get(state, "/api/candidats-2027").await;

    assert_eq!(status, StatusCode::OK);
    let candidates = json["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0]["id"], "candidate-a");
    assert_eq!(candidates[1]["id"], "candidate-b");
    for candidate in candidates {
        assert_eq!(candidate.get("deputy_link"), Some(&Value::Null));
    }
}
