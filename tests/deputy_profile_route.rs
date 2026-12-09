//! Route de la fiche d'un depute : `/api/deputes/{uid}` sert la fiche en JSON,
//! et repond 404 au meme message constant sans fiche (ACTEURS RM-04, CU-02).
//!
//! Pool Postgres en `connect_lazy` : seul le port de fiches est double, aucun
//! autre port n'est lu par cette route, le test tourne sans base.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use quivotequoi::domain::actor::{Actor, ActorRole, ActorUid};
use quivotequoi::domain::deputy::{DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate};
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
use quivotequoi::infrastructure::persistence::pg_candidate_repository::PgCandidateRepository;
use quivotequoi::infrastructure::persistence::pg_dossier_repository::PgDossierRepository;
use quivotequoi::infrastructure::persistence::pg_final_vote_repository::PgFinalVoteRepository;
use quivotequoi::infrastructure::persistence::pg_group_repository::PgGroupRepository;
use quivotequoi::infrastructure::persistence::pg_scrutin_repository::PgScrutinRepository;
use quivotequoi::infrastructure::persistence::pg_text_version_repository::PgTextVersionRepository;
use quivotequoi::infrastructure::persistence::pg_theme_repository::PgThemeRepository;
use quivotequoi::infrastructure::persistence::pg_vote_explanation_repository::PgVoteExplanationRepository;
use quivotequoi::AppState;

const KNOWN_UID: &str = "PA1";

// Local: seul ce test lit le port par la route ; la fiche connue est rebatie
// a chaque appel, le domaine ne se clone pas.
struct KnownDeputy;

#[async_trait]
impl DeputyProfileRepository for KnownDeputy {
    async fn load_profile(
        &self,
        uid: &ActorUid,
        legislature: u16,
    ) -> Result<Option<DeputyProfile>, RepositoryError> {
        if uid.as_str() != KNOWN_UID {
            return Ok(None);
        }
        let actor = Actor::new(
            ActorUid::new(KNOWN_UID.to_string()).unwrap(),
            Some("Mme".to_string()),
            "Jeanne".to_string(),
            "Martin".to_string(),
            ActorRole::Deputy,
        )
        .unwrap();
        let mandate = DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new("PM1".to_string()).unwrap(),
            actor_uid: ActorUid::new(KNOWN_UID.to_string()).unwrap(),
            legislature,
            constituency: None,
            took_office: chrono::NaiveDate::from_ymd_opt(2024, 7, 8),
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        });
        Ok(Some(
            DeputyProfile::from_records(
                actor,
                legislature,
                None,
                vec![mandate],
                vec![],
                vec![],
                HashMap::new(),
            )
            .unwrap(),
        ))
    }
}

fn state() -> AppState {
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
        candidate_repository: Arc::new(PgCandidateRepository::new(db.clone())),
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
        deputy_profiles: Arc::new(KnownDeputy),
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
        vote_explanation_repository: Arc::new(PgVoteExplanationRepository::new(db)),
    }
}

async fn get(uri: &str) -> (StatusCode, Vec<u8>) {
    let router = create_router(state(), AdminGuard::closed());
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
    (status, bytes.to_vec())
}

#[tokio::test]
async fn serves_the_deputy_profile_as_json() {
    let (status, bytes) = get("/api/deputes/PA1").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["uid"], "PA1");
    assert_eq!(json["full_name"], "Jeanne Martin");
    assert_eq!(json["mandates"][0]["uid"], "PM1");
}

#[tokio::test]
async fn answers_not_found_with_the_same_message_for_an_unknown_deputy() {
    let (status, unknown) = get("/api/deputes/PA999").await;
    let (_, blank) = get("/api/deputes/%20%20%20").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!unknown.is_empty(), "message constant attendu");
    assert_eq!(unknown, blank);
}

#[tokio::test]
async fn answers_not_found_with_the_same_message_for_a_blank_uid() {
    let (status, blank) = get("/api/deputes/%20%20%20").await;
    let (_, unknown) = get("/api/deputes/PA999").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!blank.is_empty(), "message constant attendu");
    assert_eq!(blank, unknown);
}
