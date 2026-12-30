//! Route des declarations d'interets d'une personne :
//! `/api/acteurs/{uid}/declarations` les sert en JSON, sert une liste vide
//! tant que rien n'a ete lu, et tait le detail d'une panne du depot.
//!
//! Pool Postgres en `connect_lazy` : seul le port des declarations est double,
//! aucun autre port n'est lu par cette route, le test tourne sans base.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{NaiveDate, TimeZone, Utc};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use quivotequoi::api::error::INTERNAL_ERROR_MESSAGE;
use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::interest_declaration_repository::{
    InterestDeclarationRepository, RepositoryError,
};
use quivotequoi::domain::actor::ActorUid;
use quivotequoi::domain::declaration_listing::{DeclarantCapacity, DeclarationKind, DocumentName};
use quivotequoi::domain::interest_declaration::{
    DeclarantRecord, DeclarationState, DeclaredSection, InterestDeclaration, SectionContent,
    SectionKind, StoredDeclaration,
};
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

const STORE_FAILURE: &str = "relation \"interest_declarations\" does not exist";

// Local: seul ce test lit le port par la route. `Some` porte ce qui a ete lu,
// `None` simule un depot en panne.
struct Declarations(Option<Vec<DeclarantRecord>>);

#[async_trait]
impl InterestDeclarationRepository for Declarations {
    async fn load_all(&self) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        self.0
            .clone()
            .ok_or_else(|| RepositoryError::Database(STORE_FAILURE.to_string()))
    }

    async fn load_for(&self, uid: &ActorUid) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        let records = self.load_all().await?;
        Ok(records
            .into_iter()
            .filter(|record| &record.actor_uid == uid)
            .collect())
    }

    async fn replace_all(&self, _records: &[DeclarantRecord]) -> Result<(), RepositoryError> {
        unreachable!("la route ne fait que lire")
    }
}

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn published_record(uid: &str) -> DeclarantRecord {
    DeclarantRecord {
        actor_uid: ActorUid::new(uid.to_string()).unwrap(),
        capacity: DeclarantCapacity::Deputy,
        state: DeclarationState::Published {
            declaration: InterestDeclaration::restore(StoredDeclaration {
                document: DocumentName::parse("a.xml"),
                kind: DeclarationKind::Amended,
                deposited_on: Some(day(2024, 9, 1)),
                published_on: Some(day(2024, 10, 2)),
                page_path: "/pages_nominatives/martin-jeanne".into(),
                read_at: Utc.with_ymd_and_hms(2025, 6, 1, 8, 0, 0).unwrap(),
                sections: vec![DeclaredSection {
                    kind: SectionKind::VolunteerRoles,
                    content: SectionContent::DeclaredNothing,
                }],
            }),
            pending_since: None,
        },
    }
}

fn state(declarations: Declarations) -> AppState {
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
        deputy_initiatives: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_initiative_repository::PgDeputyInitiativeRepository::new(db.clone()),
        ),
        deputy_profiles: Arc::new(PgActorRepository::new(db.clone())),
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
        interest_declaration_repository: Arc::new(declarations),
        government_decree_source: Arc::new(
            quivotequoi::infrastructure::journal_officiel::decree_client::DilaGovernmentDecreeSource::new(),
        ),
        government_decree_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_government_decree_repository::PgGovernmentDecreeRepository::new(db),
        ),
    }
}

async fn get(declarations: Declarations, uri: &str) -> (StatusCode, Vec<u8>) {
    let router = create_router(state(declarations), AdminGuard::closed());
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
async fn serves_the_declarations_of_a_person_as_json() {
    let declarations = Declarations(Some(vec![published_record("PA1")]));

    let (status, bytes) = get(declarations, "/api/acteurs/PA1/declarations").await;

    assert_eq!(status, StatusCode::OK);
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        json,
        json!({
            "declarations": [{
                "capacity": "deputy",
                "state": "published",
                "pending_since": null,
                "declaration": {
                    "kind": "dim",
                    "deposited_on": "2024-09-01",
                    "published_on": "2024-10-02",
                    "source_url": "https://www.hatvp.fr/pages_nominatives/martin-jeanne",
                    "read_at": "2025-06-01T08:00:00Z",
                    "sections": [{
                        "kind": "volunteer_roles",
                        "state": "declared_nothing",
                        "notice": null,
                        "entries": []
                    }]
                }
            }]
        })
    );
}

#[tokio::test]
async fn serves_an_empty_list_when_the_source_was_never_read() {
    let declarations = Declarations(Some(Vec::new()));

    let (status, bytes) = get(declarations, "/api/acteurs/PA1/declarations").await;

    assert_eq!(status, StatusCode::OK);
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json, json!({ "declarations": [] }));
}

#[tokio::test]
async fn answers_a_generic_error_when_the_store_fails() {
    let (status, bytes) = get(Declarations(None), "/api/acteurs/PA1/declarations").await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(String::from_utf8(bytes).unwrap(), INTERNAL_ERROR_MESSAGE);
}
