//! Verrou de cablage : les routes d'ecriture sont bien derriere la garde, les
//! routes de consultation restent ouvertes.
//!
//! Les tests unitaires de `api::security` verifient la regle ; ceux-ci
//! verifient qu'elle est branchee sur les bons chemins. Une route d'ecriture
//! ajoutee au routeur de lecture par distraction est exactement le genre
//! d'erreur qu'un test de la seule fonction `verify` ne voit pas.
//!
//! Le pool Postgres est ouvert en `connect_lazy` : aucune connexion n'est
//! etablie tant qu'une requete SQL n'est pas emise, et une requete refusee par
//! la garde n'en emet aucune. Ces tests tournent donc sans base.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::Utc;
use sqlx::postgres::PgPoolOptions;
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
use quivotequoi::infrastructure::persistence::pg_vote_explanation_repository::PgVoteExplanationRepository;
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
use quivotequoi::infrastructure::security::AdminTokenSecret;
use quivotequoi::AppState;

const SECRET: &str = "0123456789abcdef0123456789abcdef";

/// Les dix-sept routes d'ecriture de l'API. Toute route ajoutee ici sans garde
/// fait echouer `every_write_route_requires_a_token`.
const WRITE_ROUTES: [&str; 17] = [
    "/api/admin/condamnations",
    "/api/admin/condamnations/1/brouillon",
    "/api/admin/condamnations/1/abandon",
    "/api/admin/condamnations/1/publication",
    "/api/admin/condamnations/1/retrait",
    "/api/admin/condamnations/1/correction",
    "/api/admin/condamnations/1/verification",
    "/api/admin/condamnations/1/rappel",
    "/api/refresh",
    "/api/registry/refresh",
    "/api/declarations/refresh",
    "/api/scrutins/refresh",
    "/api/amendements/refresh",
    "/api/dossiers/DLR5L15N47160/save",
    "/api/themes/extract",
    "/api/themes/propose",
    "/api/themes/arbitrate",
];

fn state() -> AppState {
    let db = PgPoolOptions::new()
        .max_connections(1)
        // Les lectures non authentifiees atteignent le handler et tentent une
        // requete SQL. Sans ce delai court, chacune attend les 30 secondes du
        // defaut avant d'abandonner.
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

fn guarded_router() -> axum::Router {
    let secret = AdminTokenSecret::new(SECRET.to_string()).unwrap();
    create_router(state(), AdminGuard::new(Some(secret)))
}

fn token_of_today() -> String {
    AdminTokenSecret::new(SECRET.to_string())
        .unwrap()
        .token_for(Utc::now().date_naive())
}

async fn status_of(router: axum::Router, request: Request<Body>) -> StatusCode {
    router.oneshot(request).await.unwrap().status()
}

fn post(path: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(path)
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap()
}

#[tokio::test]
async fn every_write_route_requires_a_token() {
    for path in WRITE_ROUTES {
        let status = status_of(guarded_router(), post(path)).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "route non gardée : {path}"
        );
    }
}

#[tokio::test]
async fn a_stale_token_passes_no_write_route() {
    let stale = AdminTokenSecret::new(SECRET.to_string())
        .unwrap()
        .token_for(Utc::now().date_naive() - chrono::Duration::days(30));

    for path in WRITE_ROUTES {
        let mut request = post(path);
        request
            .headers_mut()
            .insert("x-admin-token", stale.parse().unwrap());

        let status = status_of(guarded_router(), request).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "jeton périmé accepté : {path}"
        );
    }
}

/// La liste du registre montre les brouillons : contrairement aux lectures
/// publiques, elle exige le jeton du jour.
#[tokio::test]
async fn refuses_the_conviction_list_without_a_token() {
    let stale = AdminTokenSecret::new(SECRET.to_string())
        .unwrap()
        .token_for(Utc::now().date_naive() - chrono::Duration::days(30));

    for token in [None, Some(stale)] {
        let mut request = Request::builder()
            .method("GET")
            .uri("/api/admin/condamnations")
            .body(Body::empty())
            .unwrap();
        if let Some(token) = &token {
            request
                .headers_mut()
                .insert("x-admin-token", token.parse().unwrap());
        }

        let status = status_of(guarded_router(), request).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "liste ouverte, jeton : {token:?}"
        );
    }
}

/// Avec le jeton du jour, la garde s'efface. La requete atteint le handler et
/// echoue en base (le pool ne mene nulle part) : ce qui compte est qu'elle ne
/// soit plus refusee en 401/403.
#[tokio::test]
async fn todays_token_passes_the_guard() {
    let token = token_of_today();

    let mut request = post("/api/registry/refresh");
    request
        .headers_mut()
        .insert("x-admin-token", token.parse().unwrap());

    let status = status_of(guarded_router(), request).await;
    assert_ne!(status, StatusCode::UNAUTHORIZED);
    assert_ne!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn refuses_the_declaration_refresh_without_the_admin_token() {
    let status = status_of(guarded_router(), post("/api/declarations/refresh")).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// Confirmer une chute de la liste est un oui ou un non : toute autre valeur est
/// refusee avant d'interroger la HATVP.
#[tokio::test]
async fn refuses_an_unreadable_shrink_confirmation() {
    let mut request = post("/api/declarations/refresh?accepter_chute=peut-etre");
    request
        .headers_mut()
        .insert("x-admin-token", token_of_today().parse().unwrap());

    assert_eq!(
        status_of(guarded_router(), request).await,
        StatusCode::BAD_REQUEST
    );
}

/// Sans `ADMIN_TOKEN_SECRET`, l'ecriture est fermee : 403, et aucun jeton ne
/// l'ouvre.
#[tokio::test]
async fn writes_are_closed_without_a_secret() {
    let router = create_router(state(), AdminGuard::closed());

    let mut request = post("/api/refresh");
    request
        .headers_mut()
        .insert("x-admin-token", token_of_today().parse().unwrap());

    assert_eq!(status_of(router, request).await, StatusCode::FORBIDDEN);
}

/// Le site public ne demande pas de jeton : une lecture non authentifiee ne
/// doit jamais rendre 401 ni 403 (README.md §2).
#[tokio::test]
async fn read_routes_stay_open() {
    for path in [
        "/api/scrutins",
        "/api/groupes",
        "/api/dossiers",
        "/api/dossiers/D1/lecture-groupes",
        "/api/dossiers/D1/en-bref",
        "/api/themes",
        "/api/votes-finaux",
    ] {
        let request = Request::builder()
            .method("GET")
            .uri(path)
            .body(Body::empty())
            .unwrap();

        let status = status_of(guarded_router(), request).await;
        assert_ne!(status, StatusCode::UNAUTHORIZED, "lecture fermée : {path}");
        assert_ne!(status, StatusCode::FORBIDDEN, "lecture fermée : {path}");
    }
}

/// La fraicheur des sources est une lecture publique cablee (RM-F6, RM-F7) :
/// le pied de page et le workflow l'interrogent. Le pool ne mene nulle part, la
/// requete atteint le handler et echoue en base ; ce qui compte est qu'elle ne
/// soit ni un 404 (route absente) ni refusee par la garde.
#[tokio::test]
async fn the_freshness_route_is_wired_and_open() {
    let request = Request::builder()
        .method("GET")
        .uri("/api/freshness")
        .body(Body::empty())
        .unwrap();

    let status = status_of(guarded_router(), request).await;

    assert_ne!(status, StatusCode::NOT_FOUND, "route non câblée");
    assert_ne!(status, StatusCode::UNAUTHORIZED, "lecture fermée");
    assert_ne!(status, StatusCode::FORBIDDEN, "lecture fermée");
}

/// Une methode inconnue sur un chemin d'ecriture est refusee par la garde
/// avant meme le controle de methode : 401, pas 405. C'est le comportement
/// voulu — un client anonyme n'apprend pas quelles methodes le chemin accepte.
#[tokio::test]
async fn unknown_method_on_a_write_path_is_rejected_before_the_405() {
    let request = Request::builder()
        .method("DELETE")
        .uri("/api/refresh")
        .body(Body::empty())
        .unwrap();

    assert_eq!(
        status_of(guarded_router(), request).await,
        StatusCode::UNAUTHORIZED
    );
}

/// En revanche un chemin inconnu reste un 404 : la garde ne couvre que les
/// routes d'ecriture declarees, elle n'avale pas tout le trafic.
#[tokio::test]
async fn an_unknown_path_returns_404() {
    let request = Request::builder()
        .method("POST")
        .uri("/api/inexistant")
        .body(Body::empty())
        .unwrap();

    assert_eq!(
        status_of(guarded_router(), request).await,
        StatusCode::NOT_FOUND
    );
}
