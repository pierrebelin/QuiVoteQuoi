//! Routes des initiatives d'un depute : `/api/deputes/{uid}/dossiers`,
//! `/amendements`, `/explications` servent chaque nature avec ses liens
//! officiels, et repondent 404 au meme message sans fiche
//! (DEPUTES-VOTES RM-02, RM-08, RM-13 / CU-05).
//!
//! Pool Postgres en `connect_lazy` : seuls les ports de fiches et
//! d'initiatives sont doubles, le test tourne sans base.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::NaiveDate;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::deputy_initiative_repository::{
    AmendmentAuthorView, DeputyAmendment, DeputyDossier, DeputyExplanation, ExplainedScrutin,
    DeputyInitiativeRepository, InitiativePage, InitiativePageRequest, RepositoryError,
};
use quivotequoi::application::ports::deputy_profile_repository::DeputyProfileRepository;
use quivotequoi::domain::actor::{Actor, ActorRole, ActorUid, GroupUid};
use quivotequoi::domain::amendment::{GroupOrigin, SignatoryRole};
use quivotequoi::domain::deputy::{
    DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate, PublishedGroup,
};
use quivotequoi::domain::deputy_roster::DeputyRoster;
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
const AMENDMENT_UID: &str = "AMANR5L17PO59047BTC1376P0D1N000005";
const EXPLANATION_TEXT: &str = "  Je vote pour,\nmais « avec réserve » & sans <balise>. ";

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn known_group(uid: &str) -> PublishedGroup {
    PublishedGroup::Known {
        uid: GroupUid::new(uid.to_string()).unwrap(),
        label: Some(format!("Groupe {uid}")),
    }
}

// Local: seul ce test lit le port de fiches par ces routes ; PA1 est le seul
// depute de la legislature.
struct KnownDeputy;

#[async_trait]
impl DeputyProfileRepository for KnownDeputy {
    async fn list_deputies(&self, legislature: u16) -> Result<DeputyRoster, RepositoryError> {
        Ok(DeputyRoster::from_entries(legislature, Vec::new()))
    }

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
            took_office: NaiveDate::from_ymd_opt(2024, 7, 8),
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

// Local: initiatives semees, rebaties a chaque appel (le domaine ne se clone
// pas toujours). Un dossier, deux amendements (auteur puis cosignataire),
// une explication de vote.
struct SeededInitiatives;

fn page_of<T>(items: Vec<T>) -> InitiativePage<T> {
    let total = items.len() as i64;
    InitiativePage { items, total }
}

#[async_trait]
impl DeputyInitiativeRepository for SeededInitiatives {
    async fn dossiers_of(
        &self,
        _uid: &ActorUid,
        _page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyDossier>, RepositoryError> {
        Ok(page_of(vec![DeputyDossier {
            dossier_uid: "DLR5L17N50000".to_string(),
            title: "Projet de loi de finances".to_string(),
            deposited_on: Some(day(2025, 3, 4)),
            group: known_group("PO800"),
            reference_date: Some(day(2025, 3, 4)),
            official_url: Some(
                "https://www.assemblee-nationale.fr/dyn/17/dossiers/DLR5L17N50000".to_string(),
            ),
        }]))
    }

    async fn amendments_of(
        &self,
        _uid: &ActorUid,
        _page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyAmendment>, RepositoryError> {
        Ok(page_of(vec![
            DeputyAmendment {
                amendment_uid: AMENDMENT_UID.to_string(),
                number: "AE5".to_string(),
                deposited_on: Some(day(2025, 3, 4)),
                role: SignatoryRole::Author,
                target_title: "Projet de loi de finances".to_string(),
                fate_label: "Adopte".to_string(),
                deputy_group: known_group("PO800"),
                deputy_group_origin: GroupOrigin::Published,
                author: None,
            },
            DeputyAmendment {
                amendment_uid: "AMANR5L17PO59047BTC1376P0D1N000006".to_string(),
                number: "AE6".to_string(),
                deposited_on: Some(day(2025, 3, 3)),
                role: SignatoryRole::Cosignatory,
                target_title: "Projet de loi de finances".to_string(),
                fate_label: "Rejete".to_string(),
                deputy_group: PublishedGroup::Unpublished,
                deputy_group_origin: GroupOrigin::Unknown,
                author: Some(AmendmentAuthorView {
                    uid: "PA2".to_string(),
                    name: "Paul Durand".to_string(),
                    group: known_group("PO700"),
                }),
            },
        ]))
    }

    async fn explanations_of(
        &self,
        _uid: &ActorUid,
        _page: &InitiativePageRequest,
    ) -> Result<InitiativePage<DeputyExplanation>, RepositoryError> {
        Ok(page_of(vec![DeputyExplanation {
            sitting_record_uid: "CRSANR5L17S2025O1N001".to_string(),
            sitting_date: day(2025, 3, 5),
            scrutins: vec![
                ExplainedScrutin {
                    uid: "VTANR5L17V100".to_string(),
                    number: Some("100".to_string()),
                },
                ExplainedScrutin {
                    uid: "VTANR5L17V101".to_string(),
                    number: Some("101".to_string()),
                },
            ],
            heading: "Explications de vote".to_string(),
            text: EXPLANATION_TEXT.to_string(),
            group: known_group("PO800"),
            group_basis: "scrutin".to_string(),
            official_url: "https://www.assemblee-nationale.fr/dyn/17/comptes-rendus/CRSANR5L17S2025O1N001".to_string(),
        }]))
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
        deputy_votes: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_vote_repository::PgDeputyVoteRepository::new(db.clone()),
        ),
        deputy_initiatives: Arc::new(SeededInitiatives),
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

async fn get_json(uri: &str) -> serde_json::Value {
    let (status, bytes) = get(uri).await;
    assert_eq!(status, StatusCode::OK);
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn serves_initiated_dossiers_with_their_official_url() {
    let json = get_json("/api/deputes/PA1/dossiers").await;

    assert_eq!(json["total"], 1);
    let dossier = &json["items"][0];
    assert_eq!(dossier["dossier_uid"], "DLR5L17N50000");
    assert_eq!(dossier["title"], "Projet de loi de finances");
    assert_eq!(dossier["group"]["uid"], "PO800");
    assert_eq!(
        dossier["official_url"],
        "https://www.assemblee-nationale.fr/dyn/17/dossiers/DLR5L17N50000"
    );
}

#[tokio::test]
async fn serves_amendments_with_role_groups_and_official_url() {
    let json = get_json("/api/deputes/PA1/amendements").await;

    assert_eq!(json["total"], 2);
    let author = &json["items"][0];
    assert_eq!(author["role"], "author");
    assert_eq!(author["number"], "AE5");
    assert_eq!(author["deputy_group"]["uid"], "PO800");
    assert_eq!(
        author["official_url"],
        format!("https://www.assemblee-nationale.fr/dyn/17/amendements/{AMENDMENT_UID}")
    );
    let cosignatory = &json["items"][1];
    assert_eq!(cosignatory["role"], "cosignatory");
    assert_eq!(cosignatory["deputy_group"]["uid"], serde_json::Value::Null);
    assert_eq!(cosignatory["author"]["uid"], "PA2");
    assert_eq!(cosignatory["author"]["group"]["uid"], "PO700");
}

#[tokio::test]
async fn serves_vote_explanations_verbatim_with_the_sitting_record_link() {
    let json = get_json("/api/deputes/PA1/explications").await;

    assert_eq!(json["total"], 1);
    let explanation = &json["items"][0];
    assert_eq!(explanation["text"], EXPLANATION_TEXT);
    assert_eq!(explanation["group"]["uid"], "PO800");
    assert_eq!(explanation["group_basis"], "scrutin");
    assert_eq!(explanation["scrutins"][0]["uid"], "VTANR5L17V100");
    assert_eq!(explanation["scrutins"][1]["number"], "101");
    assert_eq!(
        explanation["official_url"],
        "https://www.assemblee-nationale.fr/dyn/17/comptes-rendus/CRSANR5L17S2025O1N001"
    );
}

#[tokio::test]
async fn answers_not_found_with_the_same_message_for_an_unknown_deputy_on_each_initiative_route() {
    let (reference_status, reference) = get("/api/deputes/PA999/dossiers").await;
    assert_eq!(reference_status, StatusCode::NOT_FOUND);
    assert!(!reference.is_empty(), "message constant attendu");

    for uri in [
        "/api/deputes/PA999/amendements",
        "/api/deputes/PA999/explications",
        "/api/deputes/%20%20%20/dossiers",
        "/api/deputes/%20%20%20/amendements",
        "/api/deputes/%20%20%20/explications",
    ] {
        let (status, body) = get(uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body, reference, "{uri}");
    }
    let profile_missing = get("/api/deputes/PA999").await.1;
    assert_eq!(reference, profile_missing);
}
