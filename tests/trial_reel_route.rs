//! Route du reel d'essai : `/api/reels/essai/{date}` rend le scrutin retenu et
//! les scores du jour (RM-11).
//!
//! Le cas de la date invalide tourne sans base (pool `connect_lazy`). Le cas
//! nominal exige un vrai Postgres, d'ou `#[ignore]`. La fixture vit sous le
//! prefixe d'uid `TRR`. Les migrations sont jouees sur la base visee, qui doit
//! etre jetable :
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test trial_reel_route -- --ignored
//! ```

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::NaiveDate;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tower::ServiceExt;

use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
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

fn state(db: PgPool) -> AppState {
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
            quivotequoi::infrastructure::persistence::pg_government_decree_repository::PgGovernmentDecreeRepository::new(db.clone()),
        ),
        deputy_votes: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_vote_repository::PgDeputyVoteRepository::new(db.clone()),
        ),
        deputy_initiatives: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_initiative_repository::PgDeputyInitiativeRepository::new(db.clone()),
        ),
        deputy_profiles: Arc::new(
            quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(db),
        ),
    }
}

fn lazy_pool() -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy("postgresql://unused:unused@127.0.0.1:1/unused")
        .expect("chaîne de connexion valide, aucune connexion ouverte")
}

async fn connect() -> PgPool {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL required");
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    pool
}

async fn remove_fixture(pool: &PgPool, prefix: &str) {
    sqlx::query("DELETE FROM scrutins WHERE uid LIKE $1")
        .bind(format!("{prefix}%"))
        .execute(pool)
        .await
        .unwrap();
}

async fn insert_scrutin(
    pool: &PgPool,
    uid: &str,
    number: &str,
    ballot_type_code: &str,
    subject: &str,
) {
    sqlx::query(
        "INSERT INTO scrutins
            (uid, number, legislature, scrutin_date, ballot_type_code, ballot_type_label,
             outcome_code, outcome_label, subject, voters, expressed, required,
             announcement, votes_for, votes_against, abstentions, not_voting,
             voluntary_not_voting)
         VALUES ($1, $2, 98, $3, $4, 'Scrutin', 'adopté', 'adopté', $5,
                 10, 10, 6, 'Adopté', 6, 4, 0, 0, 0)",
    )
    .bind(uid)
    .bind(number)
    .bind(NaiveDate::from_ymd_opt(2095, 6, 1).unwrap())
    .bind(ballot_type_code)
    .bind(subject)
    .execute(pool)
    .await
    .unwrap();
}

async fn get_json(db: PgPool, uri: &str) -> (StatusCode, serde_json::Value) {
    let router = create_router(state(db), AdminGuard::closed());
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
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json)
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn should_answer_the_solemn_scrutin_since_wednesday_with_its_criteria_when_publishing_on_friday() {
    const PREFIX: &str = "TRR";
    let pool = connect().await;
    remove_fixture(&pool, PREFIX).await;
    insert_scrutin(
        &pool,
        "TRR-SOLEMN",
        "1",
        "SPS",
        "l'ensemble du projet de loi de test",
    )
    .await;
    insert_scrutin(&pool, "TRR-AMEND", "2", "SPO", "l'amendement n° 1 de test").await;

    let (status, json) = get_json(pool.clone(), "/api/reels/essai/2095-06-03").await;
    remove_fixture(&pool, PREFIX).await;

    assert_eq!(status, StatusCode::OK, "corps : {json}");
    assert_eq!(json["chosen"]["uid"], "TRR-SOLEMN", "corps : {json}");
    let candidates = json["candidates"].as_array().expect("candidates");
    assert!(
        candidates.iter().any(|c| c["uid"] == "TRR-SOLEMN"
            && c["score"].is_number()
            && c["criteria"].is_array()),
        "corps : {json}"
    );
    assert_eq!(json["from"], "2095-06-01", "corps : {json}");
    assert_eq!(json["to"], "2095-06-02", "corps : {json}");
}

#[tokio::test]
async fn should_answer_bad_request_when_date_is_not_a_day() {
    let (status, _) = get_json(lazy_pool(), "/api/reels/essai/pas-un-jour").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}
