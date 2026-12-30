//! Routes de saisie des condamnations, `/api/admin/condamnations` : servies au
//! mainteneur qui présente le jeton du jour, et à personne d'autre.
//!
//! Pool Postgres en `connect_lazy` : seul le port des condamnations est doublé,
//! aucun autre port n'est lu par ces routes, le test tourne sans base.
//! Toutes les personnes et décisions sont fictives.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{Days, NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::conviction_repository::{
    ConvictionListing, ConvictionRepository, RepositoryError,
};
use quivotequoi::domain::candidate::CandidateId;
use quivotequoi::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, FicheRef};
use quivotequoi::domain::conviction::{Conviction, ConvictionId, PublishedVersion};
use quivotequoi::domain::conviction_trace::{ConvictionTrace, WithdrawalReason};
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
use quivotequoi::infrastructure::security::AdminTokenSecret;
use quivotequoi::AppState;

const SECRET: &str = "secret-factice-de-test-0123456789abcdef";
const BASE: &str = "/api/admin/condamnations";
const COURT: &str = "Tribunal fictif de Testville";
const SOURCE_URL: &str = "https://tribunal.exemple.invalid/communique";

// Local: seul ce test lit le port par les routes. Toute personne désignée par
// `PA000001` a une fiche député, les autres n'en ont aucune.
#[derive(Default)]
struct Convictions(Mutex<Vec<Conviction>>, Mutex<Vec<ConvictionTrace>>);

impl Convictions {
    fn entries(&self) -> Vec<Conviction> {
        self.0.lock().unwrap().clone()
    }

    fn traces(&self) -> Vec<ConvictionTrace> {
        self.1.lock().unwrap().clone()
    }

    fn fiches(person: &ConvictedPerson) -> Vec<Fiche> {
        person
            .actor()
            .filter(|uid| uid.as_str() == "PA000001")
            .map(|uid| Fiche {
                kind: FicheKind::Deputy,
                id: uid.as_str().to_string(),
                name: "Personne Fictive".into(),
            })
            .into_iter()
            .collect()
    }
}

#[async_trait]
impl ConvictionRepository for Convictions {
    async fn next_id(&self) -> Result<ConvictionId, RepositoryError> {
        let last = self.entries().iter().map(|entry| entry.id().0).max();
        Ok(ConvictionId(last.unwrap_or(0) + 1))
    }

    async fn add(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        self.0.lock().unwrap().push(conviction.clone());
        Ok(())
    }

    async fn load(&self, id: ConvictionId) -> Result<Option<Conviction>, RepositoryError> {
        Ok(self.entries().into_iter().find(|entry| entry.id() == id))
    }

    async fn save(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        let mut entries = self.0.lock().unwrap();
        let stored = entries
            .iter_mut()
            .find(|entry| entry.id() == conviction.id())
            .ok_or_else(|| RepositoryError::Database("entrée disparue".into()))?;
        *stored = conviction.clone();
        Ok(())
    }

    async fn erase_draft(&self, id: ConvictionId) -> Result<bool, RepositoryError> {
        let mut entries = self.0.lock().unwrap();
        let before = entries.len();
        entries.retain(|entry| entry.id() != id || entry.published().is_some());
        Ok(entries.len() < before)
    }

    async fn erase_correction(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        self.save(conviction).await
    }

    async fn publish_correction(
        &self,
        conviction: &Conviction,
        trace: &ConvictionTrace,
    ) -> Result<(), RepositoryError> {
        self.save(conviction).await?;
        self.1.lock().unwrap().push(*trace);
        Ok(())
    }

    async fn record_verification(
        &self,
        id: ConvictionId,
        verified_on: NaiveDate,
    ) -> Result<(), RepositoryError> {
        let mut entries = self.0.lock().unwrap();
        let stored = entries
            .iter_mut()
            .find(|entry| entry.id() == id)
            .ok_or_else(|| RepositoryError::Database("conviction not found".to_string()))?;
        let published = stored.published().cloned().map(|version| PublishedVersion {
            verified_on,
            ..version
        });
        *stored = Conviction::restore(
            id,
            published,
            stored.draft_version().cloned(),
            stored.reminder_on(),
            stored.last_revision(),
        );
        Ok(())
    }

    async fn record_reminder(
        &self,
        id: ConvictionId,
        reminder_on: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        let mut entries = self.0.lock().unwrap();
        let stored = entries
            .iter_mut()
            .find(|entry| entry.id() == id)
            .ok_or_else(|| RepositoryError::Database("conviction not found".to_string()))?;
        *stored = Conviction::restore(
            id,
            stored.published().cloned(),
            stored.draft_version().cloned(),
            reminder_on,
            stored.last_revision(),
        );
        Ok(())
    }

    async fn withdraw(
        &self,
        id: ConvictionId,
        trace: &ConvictionTrace,
    ) -> Result<bool, RepositoryError> {
        let mut entries = self.0.lock().unwrap();
        let Some(position) = entries.iter().position(|entry| entry.id() == id) else {
            return Ok(false);
        };
        entries.remove(position);
        self.1.lock().unwrap().push(*trace);
        Ok(true)
    }

    async fn decided_on(&self, date: NaiveDate) -> Result<Vec<Conviction>, RepositoryError> {
        Ok(self
            .entries()
            .into_iter()
            .filter(|entry| {
                entry
                    .draft_version()
                    .is_some_and(|draft| draft.record.decided_on() == date)
            })
            .collect())
    }

    async fn fiches_of(&self, person: &ConvictedPerson) -> Result<Vec<Fiche>, RepositoryError> {
        Ok(Self::fiches(person))
    }

    async fn linked_deputy(
        &self,
        _candidate: &CandidateId,
    ) -> Result<Option<Fiche>, RepositoryError> {
        Ok(None)
    }

    async fn list(&self) -> Result<Vec<ConvictionListing>, RepositoryError> {
        Ok(self
            .entries()
            .into_iter()
            .map(|conviction| {
                let fiches = conviction
                    .draft_version()
                    .map(|draft| Self::fiches(&draft.person))
                    .unwrap_or_default();
                ConvictionListing { conviction, fiches }
            })
            .collect())
    }

    async fn published_for(&self, _fiche: &FicheRef) -> Result<Vec<Conviction>, RepositoryError> {
        Ok(Vec::new())
    }
}

fn state(convictions: Arc<Convictions>) -> AppState {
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
        conviction_repository: convictions,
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

struct Answer {
    status: StatusCode,
    cache_control: Option<String>,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("corps JSON attendu")
    }

    fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }

    fn assert_is(&self, status: StatusCode) {
        assert_eq!(self.status, status, "{}", self.text());
        assert_eq!(self.cache_control.as_deref(), Some("no-store"));
    }
}

fn token_of_today() -> String {
    AdminTokenSecret::new(SECRET.to_string())
        .unwrap()
        .token_for(Utc::now().date_naive())
}

async fn send(
    convictions: &Arc<Convictions>,
    method: &str,
    uri: &str,
    token: Option<String>,
    body: Option<Value>,
) -> Answer {
    let secret = AdminTokenSecret::new(SECRET.to_string()).unwrap();
    let router = create_router(state(convictions.clone()), AdminGuard::new(Some(secret)));
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header("x-admin-token", token);
    }
    let request = match body {
        Some(body) => request
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();

    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let cache_control = response
        .headers()
        .get("cache-control")
        .map(|value| value.to_str().unwrap().to_string());
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();
    Answer {
        status,
        cache_control,
        body,
    }
}

async fn as_maintainer(
    convictions: &Arc<Convictions>,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> Answer {
    send(convictions, method, uri, Some(token_of_today()), body).await
}

fn entry(court: &str) -> Value {
    json!({
        "actor_uid": "PA000001",
        "wikidata_id": "Q42",
        "court": court,
        "decided_on": "2025-03-04",
        "offences": ["Infraction fictive"],
        "sentence": "Peine fictive",
        "sources": [{ "kind": "court_statement", "url": SOURCE_URL }],
        "author": "mainteneur",
    })
}

/// Dépôt portant le brouillon numéro 1, saisi par la route.
async fn with_a_draft() -> Arc<Convictions> {
    let convictions = Arc::new(Convictions::default());
    as_maintainer(&convictions, "POST", BASE, Some(entry(COURT)))
        .await
        .assert_is(StatusCode::OK);
    convictions
}

/// Relecture de la révision 1, les trois points confirmés.
fn review() -> Value {
    json!({
        "definitive": true,
        "sources_name_person": true,
        "right_person": true,
        "revision": 1,
        "reviewer": "relecteur",
    })
}

/// Dépôt portant l'entrée numéro 1, publiée par la route.
async fn with_a_published_entry() -> Arc<Convictions> {
    let convictions = with_a_draft().await;
    let uri = format!("{BASE}/1/publication");
    as_maintainer(&convictions, "POST", &uri, Some(review()))
        .await
        .assert_is(StatusCode::NO_CONTENT);
    convictions
}

#[tokio::test]
async fn publishes_a_draft_confirmed_on_the_three_points() {
    let convictions = with_a_draft().await;
    let uri = format!("{BASE}/1/publication");

    let refused = send(&convictions, "POST", &uri, None, Some(review())).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert!(convictions.entries()[0].published().is_none());

    let answer = as_maintainer(&convictions, "POST", &uri, Some(review())).await;

    answer.assert_is(StatusCode::NO_CONTENT);
    assert_eq!(answer.text(), "");
    let entries = convictions.entries();
    assert_eq!(entries[0].published().unwrap().reviewed_by, "relecteur");
    assert!(entries[0].draft_version().is_none());

    let unknown = format!("{BASE}/9/publication");
    let answer = as_maintainer(&convictions, "POST", &unknown, Some(review())).await;
    answer.assert_is(StatusCode::NOT_FOUND);
    assert_eq!(answer.text(), "entry: not found");
}

#[tokio::test]
async fn refuses_a_publication_naming_the_unconfirmed_point() {
    let convictions = with_a_draft().await;
    let uri = format!("{BASE}/1/publication");

    for point in ["definitive", "sources_name_person", "right_person"] {
        let mut unconfirmed = review();
        unconfirmed[point] = json!(false);

        let answer = as_maintainer(&convictions, "POST", &uri, Some(unconfirmed)).await;

        answer.assert_is(StatusCode::BAD_REQUEST);
        assert_eq!(answer.text(), format!("{point}: confirmation required"));
    }
    assert!(convictions.entries()[0].published().is_none());
    assert!(convictions.entries()[0].draft_version().is_some());
}

#[tokio::test]
async fn withdraws_a_published_entry() {
    let convictions = with_a_published_entry().await;
    let uri = format!("{BASE}/1/retrait");
    let body = json!({ "reason": "error" });

    let refused = send(&convictions, "POST", &uri, None, Some(body.clone())).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert_eq!(convictions.entries().len(), 1);

    let answer = as_maintainer(&convictions, "POST", &uri, Some(body.clone())).await;

    answer.assert_is(StatusCode::NO_CONTENT);
    assert_eq!(answer.text(), "");
    assert!(convictions.entries().is_empty());
    assert!(matches!(
        convictions.traces().as_slice(),
        [ConvictionTrace::Withdrawn {
            reason: WithdrawalReason::Error,
            ..
        }]
    ));

    let answer = as_maintainer(&convictions, "POST", &uri, Some(body)).await;
    answer.assert_is(StatusCode::NOT_FOUND);
    assert_eq!(answer.text(), "entry: not found");
}

#[tokio::test]
async fn refuses_a_withdrawal_without_an_admitted_reason() {
    let convictions = with_a_published_entry().await;
    let uri = format!("{BASE}/1/retrait");

    for (body, refusal) in [
        (json!({}), "reason: not admitted"),
        (json!({ "reason": "autre" }), "reason: not admitted"),
        (
            json!({ "reason": "out_of_scope" }),
            "reason: the person still has a fiche",
        ),
    ] {
        let answer = as_maintainer(&convictions, "POST", &uri, Some(body.clone())).await;

        answer.assert_is(StatusCode::BAD_REQUEST);
        assert_eq!(answer.text(), refusal, "{body}");
    }
    assert_eq!(convictions.entries().len(), 1);
    assert!(convictions.traces().is_empty());
}

#[tokio::test]
async fn saves_a_draft_and_returns_its_identifier() {
    let convictions = Arc::new(Convictions::default());

    let refused = send(&convictions, "POST", BASE, None, Some(entry(COURT))).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert!(convictions.entries().is_empty());

    let answer = as_maintainer(&convictions, "POST", BASE, Some(entry(COURT))).await;

    answer.assert_is(StatusCode::OK);
    assert_eq!(
        answer.json(),
        json!({ "saved_id": 1, "possible_duplicates": [] })
    );
    assert_eq!(convictions.entries().len(), 1);
}

#[tokio::test]
async fn answers_possible_duplicates_without_saving() {
    let convictions = with_a_draft().await;

    let answer = as_maintainer(&convictions, "POST", BASE, Some(entry(COURT))).await;

    answer.assert_is(StatusCode::OK);
    assert_eq!(
        answer.json(),
        json!({ "saved_id": null, "possible_duplicates": [1] })
    );
    assert_eq!(convictions.entries().len(), 1);
}

#[tokio::test]
async fn refuses_an_incomplete_entry_naming_the_field() {
    let convictions = Arc::new(Convictions::default());

    let answer = as_maintainer(&convictions, "POST", BASE, Some(entry(""))).await;

    answer.assert_is(StatusCode::BAD_REQUEST);
    assert_eq!(answer.text(), "court: required");

    let mut unknown = entry(COURT);
    unknown["actor_uid"] = json!("PA999999");
    let answer = as_maintainer(&convictions, "POST", BASE, Some(unknown)).await;

    answer.assert_is(StatusCode::BAD_REQUEST);
    assert_eq!(answer.text(), "person: unknown fiche");
    assert!(convictions.entries().is_empty());
}

#[tokio::test]
async fn revises_a_draft() {
    let convictions = with_a_draft().await;
    let uri = format!("{BASE}/1/brouillon");
    let revised = "Cour fictive d'appel";

    let refused = send(&convictions, "POST", &uri, None, Some(entry(revised))).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);

    let answer = as_maintainer(&convictions, "POST", &uri, Some(entry(revised))).await;

    answer.assert_is(StatusCode::OK);
    assert_eq!(
        answer.json(),
        json!({ "saved_id": 1, "possible_duplicates": [] })
    );
    let entries = convictions.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].draft_version().unwrap().record.court(), revised);
}

#[tokio::test]
async fn abandons_a_draft() {
    let convictions = with_a_draft().await;
    let uri = format!("{BASE}/1/abandon");

    let refused = send(&convictions, "POST", &uri, None, None).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert_eq!(convictions.entries().len(), 1);

    let answer = as_maintainer(&convictions, "POST", &uri, None).await;

    answer.assert_is(StatusCode::NO_CONTENT);
    assert!(convictions.entries().is_empty());
}

#[tokio::test]
async fn answers_not_found_for_an_unknown_entry() {
    let convictions = Arc::new(Convictions::default());

    for (uri, body) in [
        (format!("{BASE}/9/brouillon"), Some(entry(COURT))),
        (format!("{BASE}/9/abandon"), None),
    ] {
        let answer = as_maintainer(&convictions, "POST", &uri, body).await;

        answer.assert_is(StatusCode::NOT_FOUND);
        assert_eq!(answer.text(), "entry: not found", "{uri}");
    }
}

#[tokio::test]
async fn proposes_a_correction_of_a_published_entry() {
    let convictions = with_a_published_entry().await;
    let uri = format!("{BASE}/1/correction");
    let corrected = "Cour fictive d'appel";

    let refused = send(&convictions, "POST", &uri, None, Some(entry(corrected))).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert!(convictions.entries()[0].draft_version().is_none());

    let answer = as_maintainer(&convictions, "POST", &uri, Some(entry(corrected))).await;

    answer.assert_is(StatusCode::OK);
    assert_eq!(
        answer.json(),
        json!({ "saved_id": 1, "possible_duplicates": [] })
    );
    let entries = convictions.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].draft_version().unwrap().record.court(), corrected);
    assert_eq!(entries[0].published().unwrap().record.court(), COURT);
}

#[tokio::test]
async fn verifies_a_published_entry() {
    let convictions = with_a_published_entry().await;
    let uri = format!("{BASE}/1/verification");
    let long_ago = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    convictions
        .record_verification(ConvictionId(1), long_ago)
        .await
        .unwrap();

    let refused = send(&convictions, "POST", &uri, None, None).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        convictions.entries()[0].published().unwrap().verified_on,
        long_ago
    );

    let before = Utc::now().date_naive();
    let answer = as_maintainer(&convictions, "POST", &uri, None).await;

    answer.assert_is(StatusCode::NO_CONTENT);
    assert_eq!(answer.text(), "");
    assert!(convictions.entries()[0].published().unwrap().verified_on >= before);
    assert!(convictions.traces().is_empty());

    let unknown = format!("{BASE}/9/verification");
    let answer = as_maintainer(&convictions, "POST", &unknown, None).await;
    answer.assert_is(StatusCode::NOT_FOUND);
    assert_eq!(answer.text(), "entry: not found");
}

#[tokio::test]
async fn changes_and_removes_the_reminder_date() {
    let convictions = with_a_published_entry().await;
    let uri = format!("{BASE}/1/rappel");
    let first = Utc::now().date_naive() + Days::new(30);
    let second = first + Days::new(30);
    let dated = |date: NaiveDate| json!({ "reminder_on": date.to_string() });

    let refused = send(&convictions, "POST", &uri, None, Some(dated(first))).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert_eq!(convictions.entries()[0].reminder_on(), None);

    for (body, kept) in [
        (dated(first), Some(first)),
        (dated(second), Some(second)),
        (json!({ "reminder_on": "" }), None),
    ] {
        let answer = as_maintainer(&convictions, "POST", &uri, Some(body)).await;

        answer.assert_is(StatusCode::NO_CONTENT);
        assert_eq!(answer.text(), "");
        assert_eq!(convictions.entries()[0].reminder_on(), kept);
    }
    assert!(convictions.traces().is_empty());

    let unreadable = json!({ "reminder_on": "x" });
    let answer = as_maintainer(&convictions, "POST", &uri, Some(unreadable)).await;
    answer.assert_is(StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn lists_the_entries_without_allowing_any_cache() {
    let convictions = with_a_draft().await;

    let refused = send(&convictions, "GET", BASE, None, None).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);

    let answer = as_maintainer(&convictions, "GET", BASE, None).await;

    answer.assert_is(StatusCode::OK);
    assert_eq!(
        answer.json(),
        json!({
            "entries": [{
                "id": 1,
                "fiches": [{ "kind": "deputy", "id": "PA000001", "name": "Personne Fictive" }],
                "draft": {
                    "actor_uid": "PA000001",
                    "candidate_id": null,
                    "wikidata_id": "Q42",
                    "court": COURT,
                    "decided_on": "2025-03-04",
                    "offences": ["Infraction fictive"],
                    "sentence": "Peine fictive",
                    "sources": [{ "kind": "court_statement", "url": SOURCE_URL }],
                    "entered_by": "mainteneur",
                    "revision": 1
                },
                "published": null,
                "reminder_on": null,
                "verification_due": false,
                "reminder_due": false,
                "without_fiche": false
            }]
        })
    );
}
