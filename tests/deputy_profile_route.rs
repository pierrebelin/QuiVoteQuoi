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
use chrono::NaiveDate;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::deputy_profile_repository::{
    DeputyProfileRepository, RepositoryError,
};
use quivotequoi::domain::actor::{
    Actor, ActorRole, ActorUid, GroupUid, MembershipPeriod, MembershipQuality,
};
use quivotequoi::domain::deputy::{
    DeputyGroupMembership, DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate,
};
use quivotequoi::domain::deputy_roster::{DeputyRoster, RosterEntry};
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

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn actor(uid: &str, first: &str, last: &str) -> Actor {
    Actor::new(
        ActorUid::new(uid.to_string()).unwrap(),
        None,
        first.to_string(),
        last.to_string(),
        ActorRole::Deputy,
    )
    .unwrap()
}

fn mandate(uid: &str, actor_uid: &str, ended: Option<NaiveDate>) -> DeputyMandate {
    DeputyMandate::new(NewDeputyMandate {
        uid: MandateUid::new(uid.to_string()).unwrap(),
        actor_uid: ActorUid::new(actor_uid.to_string()).unwrap(),
        legislature: 17,
        constituency: None,
        took_office: NaiveDate::from_ymd_opt(2024, 7, 8),
        ended,
        entry_cause: None,
        end_cause: None,
        resumed_mandate: None,
        substitute: None,
    })
}

fn membership(group: &str, start: NaiveDate, end: Option<NaiveDate>) -> DeputyGroupMembership {
    DeputyGroupMembership {
        group_uid: GroupUid::new(group.to_string()).unwrap(),
        group_label: format!("Groupe {group}"),
        quality: MembershipQuality::new("Membre".to_string()).unwrap(),
        period: MembershipPeriod::new(start, end).unwrap(),
    }
}

/// PA1 : groupe en cours depuis 2024, precede d'un groupe termine.
fn martin_memberships() -> Vec<DeputyGroupMembership> {
    vec![
        membership("PO700", day(2022, 6, 22), Some(day(2024, 6, 9))),
        membership("PO800", day(2024, 7, 18), None),
    ]
}

// Local: seul ce test lit le port par la route ; les fiches connues sont
// rebaties a chaque appel, le domaine ne se clone pas. Trois deputes, dont
// l'ordre alphabetique (Bernard, Durand, Martin) differe de l'ordre des uid :
// PA1 Martin en cours, PA2 Durand au mandat et au groupe termines, PA3 Bernard
// sans appartenance.
struct KnownDeputy;

#[async_trait]
impl DeputyProfileRepository for KnownDeputy {
    async fn list_deputies(&self, legislature: u16) -> Result<DeputyRoster, RepositoryError> {
        let entries = vec![
            RosterEntry::from_records(
                legislature,
                actor("PA1", "Jeanne", "Martin"),
                vec![mandate("PM1", "PA1", None)],
                martin_memberships(),
            ),
            RosterEntry::from_records(
                legislature,
                actor("PA2", "Paul", "Durand"),
                vec![mandate("PM2", "PA2", Some(day(2025, 1, 5)))],
                vec![membership("PO700", day(2024, 7, 8), Some(day(2025, 1, 5)))],
            ),
            RosterEntry::from_records(
                legislature,
                actor("PA3", "Alice", "Bernard"),
                vec![mandate("PM3", "PA3", None)],
                Vec::new(),
            ),
        ];
        Ok(DeputyRoster::from_entries(
            legislature,
            entries.into_iter().flatten().collect(),
        ))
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
            .unwrap()
            .with_group_memberships(martin_memberships()),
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
        deputy_initiatives: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_initiative_repository::PgDeputyInitiativeRepository::new(db.clone()),
        ),
        deputy_profiles: Arc::new(KnownDeputy),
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

async fn list() -> Vec<serde_json::Value> {
    let (status, bytes) = get("/api/deputes").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    json["deputies"].as_array().unwrap().clone()
}

#[tokio::test]
async fn serves_every_deputy_of_the_legislature_in_alphabetical_order_with_official_urls() {
    let deputies = list().await;

    let uids: Vec<&str> = deputies.iter().map(|d| d["uid"].as_str().unwrap()).collect();
    assert_eq!(uids, vec!["PA3", "PA2", "PA1"]);
    assert_eq!(
        deputies[0]["official_url"],
        "https://www.assemblee-nationale.fr/dyn/deputes/PA3"
    );
    assert_eq!(
        deputies[2]["official_url"],
        "https://www.assemblee-nationale.fr/dyn/deputes/PA1"
    );
}

#[tokio::test]
async fn serves_an_ended_mandate_and_the_last_group_with_its_end_date_in_the_list() {
    let deputies = list().await;

    let durand = &deputies[1];
    assert_eq!(durand["uid"], "PA2");
    assert_eq!(durand["mandate"]["ended"], "2025-01-05");
    assert_eq!(durand["group"]["status"], "ended");
    assert_eq!(durand["group"]["uid"], "PO700");
    assert_eq!(durand["group"]["ended"], "2025-01-05");
    let martin = &deputies[2];
    assert_eq!(martin["mandate"]["ended"], serde_json::Value::Null);
    assert_eq!(martin["group"]["status"], "ongoing");
    assert_eq!(martin["group"]["uid"], "PO800");
}

#[tokio::test]
async fn serves_group_status_unpublished_when_a_listed_deputy_has_no_membership() {
    let deputies = list().await;

    let bernard = &deputies[0];
    assert_eq!(bernard["uid"], "PA3");
    assert_eq!(bernard["group"]["status"], "unpublished");
    assert_eq!(bernard["group"]["uid"], serde_json::Value::Null);
}

#[tokio::test]
async fn serves_dated_group_memberships_on_the_deputy_profile() {
    let (status, bytes) = get("/api/deputes/PA1").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let memberships = json["group_memberships"].as_array().unwrap();
    assert_eq!(memberships.len(), 2);
    assert_eq!(memberships[0]["group_uid"], "PO800");
    assert_eq!(memberships[0]["quality"], "Membre");
    assert_eq!(memberships[0]["start"], "2024-07-18");
    assert_eq!(memberships[0]["end"], serde_json::Value::Null);
    assert_eq!(memberships[0]["ongoing"], true);
    assert_eq!(memberships[1]["group_uid"], "PO700");
    assert_eq!(memberships[1]["start"], "2022-06-22");
    assert_eq!(memberships[1]["end"], "2024-06-09");
    assert_eq!(memberships[1]["ongoing"], false);
}

#[tokio::test]
async fn serves_the_deputy_list_with_no_rate_rank_or_score_field() {
    let deputies = list().await;

    let mut keys: Vec<&str> = deputies[0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "civility",
            "constituency",
            "first_name",
            "group",
            "last_name",
            "mandate",
            "official_url",
            "uid"
        ]
    );
}
