//! Condamnations d'une fiche : `/api/acteurs/{uid}/condamnations` et
//! `/api/candidats-2027/{id}/condamnations` servent les seules versions
//! publiées, sans champ interne ni cache, et taisent le détail d'une panne.
//!
//! Pool Postgres en `connect_lazy` : seul le dépôt des condamnations est
//! doublé, aucun autre port n'est lu par ces routes, le test tourne sans base.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, HeaderMap, Request, StatusCode};
use chrono::NaiveDate;
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use quivotequoi::api::error::INTERNAL_ERROR_MESSAGE;
use quivotequoi::api::routes::create_router;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::conviction_repository::{
    ConvictionListing, ConvictionRepository, RepositoryError,
};
use quivotequoi::domain::actor::ActorUid;
use quivotequoi::domain::candidate::CandidateId;
use quivotequoi::domain::convicted_person::{
    ConvictedPerson, Fiche, FicheRef, WikidataId,
};
use quivotequoi::domain::conviction::{
    Conviction, ConvictionId, DraftVersion, PublishedVersion,
};
use quivotequoi::domain::conviction_record::{ConvictionRecord, OfficialSource, SourceKind};
use quivotequoi::domain::conviction_trace::ConvictionTrace;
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
use quivotequoi::infrastructure::persistence::pg_interest_declaration_repository::PgInterestDeclarationRepository;
use quivotequoi::infrastructure::persistence::pg_scrutin_repository::PgScrutinRepository;
use quivotequoi::infrastructure::persistence::pg_text_version_repository::PgTextVersionRepository;
use quivotequoi::infrastructure::persistence::pg_theme_repository::PgThemeRepository;
use quivotequoi::infrastructure::persistence::pg_vote_explanation_repository::PgVoteExplanationRepository;
use quivotequoi::AppState;

const STORE_FAILURE: &str = "relation \"convictions\" does not exist";
const COURT: &str = "Tribunal fictif de Testville";
const STATEMENT_URL: &str = "https://tribunal.exemple.invalid/communique";
const GAZETTE_URL: &str = "https://journal.exemple.invalid/texte";

// Local : seul ce test lit le port par la route. `Some` porte les entrées de la
// seule fiche connue, `None` simule un dépôt en panne.
struct Registry(Option<(FicheRef, Vec<Conviction>)>);

#[async_trait]
impl ConvictionRepository for Registry {
    async fn published_for(&self, fiche: &FicheRef) -> Result<Vec<Conviction>, RepositoryError> {
        let (known, entries) = self
            .0
            .as_ref()
            .ok_or_else(|| RepositoryError::Database(STORE_FAILURE.to_string()))?;
        Ok(if known == fiche {
            entries.clone()
        } else {
            Vec::new()
        })
    }

    async fn next_id(&self) -> Result<ConvictionId, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn add(&self, _conviction: &Conviction) -> Result<(), RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn load(&self, _id: ConvictionId) -> Result<Option<Conviction>, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn save(&self, _conviction: &Conviction) -> Result<(), RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn erase_draft(&self, _id: ConvictionId) -> Result<bool, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn erase_correction(&self, _conviction: &Conviction) -> Result<(), RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn publish_correction(
        &self,
        _conviction: &Conviction,
        _trace: &ConvictionTrace,
    ) -> Result<(), RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn record_verification(
        &self,
        _id: ConvictionId,
        _verified_on: NaiveDate,
    ) -> Result<(), RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn record_reminder(
        &self,
        _id: ConvictionId,
        _reminder_on: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn withdraw(
        &self,
        _id: ConvictionId,
        _trace: &ConvictionTrace,
    ) -> Result<bool, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn decided_on(&self, _date: NaiveDate) -> Result<Vec<Conviction>, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn fiches_of(&self, _person: &ConvictedPerson) -> Result<Vec<Fiche>, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn linked_deputy(
        &self,
        _candidate: &CandidateId,
    ) -> Result<Option<Fiche>, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }

    async fn list(&self) -> Result<Vec<ConvictionListing>, RepositoryError> {
        unreachable!("la route ne fait que lire une fiche")
    }
}

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn actor(uid: &str) -> FicheRef {
    FicheRef::Actor(ActorUid::new(uid.to_string()).unwrap())
}

fn candidate(id: &str) -> FicheRef {
    FicheRef::Candidate(CandidateId::new(id.to_string()).unwrap())
}

fn person() -> ConvictedPerson {
    ConvictedPerson::new(
        Some(ActorUid::new("PA1".to_string()).unwrap()),
        Some(CandidateId::new("personne-fictive".to_string()).unwrap()),
        WikidataId::parse("Q42").unwrap(),
    )
    .unwrap()
}

fn source(kind: SourceKind, url: &str) -> OfficialSource {
    OfficialSource::new(kind, url.to_string()).unwrap()
}

fn version(decided_on: NaiveDate, sentence: &str) -> PublishedVersion {
    PublishedVersion {
        person: person(),
        record: ConvictionRecord::restore(
            COURT.to_string(),
            decided_on,
            vec!["infraction fictive".to_string()],
            sentence.to_string(),
            vec![source(SourceKind::CourtStatement, STATEMENT_URL)],
        ),
        entered_by: "Saisie Fictive".to_string(),
        reviewed_by: "Relecture Fictive".to_string(),
        first_published_on: day(2025, 1, 10),
        verified_on: day(2025, 6, 2),
    }
}

fn published(id: i64, version: PublishedVersion) -> Conviction {
    Conviction::restore(ConvictionId(id), Some(version), None, None, 1)
}

fn public_entry(decided_on: &str, sentence: &str) -> Value {
    json!({
        "offences": ["infraction fictive"],
        "court": COURT,
        "decided_on": decided_on,
        "sentence": sentence,
        "sources": [{ "kind": "court_statement", "url": STATEMENT_URL }],
        "verified_on": "2025-06-02"
    })
}

fn state(registry: Registry) -> AppState {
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
        conviction_repository: Arc::new(registry),
        interest_declaration_source: Arc::new(
            quivotequoi::infrastructure::hatvp::declaration_client::HatvpDeclarationClient::new(),
        ),
        interest_declaration_repository: Arc::new(PgInterestDeclarationRepository::new(db.clone())),
        government_decree_source: Arc::new(
            quivotequoi::infrastructure::journal_officiel::decree_client::DilaGovernmentDecreeSource::new(),
        ),
        government_decree_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_government_decree_repository::PgGovernmentDecreeRepository::new(db),
        ),
    }
}

async fn get(registry: Registry, uri: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let router = create_router(state(registry), AdminGuard::closed());
    let request = Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, headers, bytes.to_vec())
}

fn body(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

#[tokio::test]
async fn serves_the_published_convictions_of_an_actor() {
    let registry = Registry(Some((
        actor("PA1"),
        vec![
            published(1, version(day(2019, 3, 1), "peine ancienne")),
            published(2, version(day(2023, 3, 1), "peine récente")),
        ],
    )));

    let (status, _, bytes) = get(registry, "/api/acteurs/PA1/condamnations").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body(&bytes),
        json!({ "convictions": [
            public_entry("2023-03-01", "peine récente"),
            public_entry("2019-03-01", "peine ancienne")
        ] })
    );
}

#[tokio::test]
async fn serves_the_published_convictions_of_a_candidate() {
    let registry = Registry(Some((
        candidate("personne-fictive"),
        vec![published(1, version(day(2022, 3, 1), "peine fictive"))],
    )));

    let (status, _, bytes) = get(
        registry,
        "/api/candidats-2027/personne-fictive/condamnations",
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body(&bytes),
        json!({ "convictions": [public_entry("2022-03-01", "peine fictive")] })
    );
}

#[tokio::test]
async fn serves_only_the_public_fields() {
    let mut current = version(day(2022, 3, 1), "peine publiée");
    current.record = ConvictionRecord::restore(
        COURT.to_string(),
        day(2022, 3, 1),
        vec![
            "première infraction fictive".to_string(),
            "seconde infraction fictive".to_string(),
        ],
        "peine publiée".to_string(),
        vec![
            source(SourceKind::CourtStatement, STATEMENT_URL),
            source(SourceKind::OfficialGazette, GAZETTE_URL),
        ],
    );
    let correction = DraftVersion {
        person: person(),
        record: version(day(2021, 1, 1), "correction en attente").record,
        entered_by: "Saisie Fictive".to_string(),
        revision: 2,
    };
    let registry = Registry(Some((
        actor("PA1"),
        vec![Conviction::restore(
            ConvictionId(7),
            Some(current),
            Some(correction),
            Some(day(2030, 1, 1)),
            2,
        )],
    )));

    let (status, _, bytes) = get(registry, "/api/acteurs/PA1/condamnations").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body(&bytes),
        json!({ "convictions": [{
            "offences": ["première infraction fictive", "seconde infraction fictive"],
            "court": COURT,
            "decided_on": "2022-03-01",
            "sentence": "peine publiée",
            "sources": [
                { "kind": "court_statement", "url": STATEMENT_URL },
                { "kind": "official_gazette", "url": GAZETTE_URL }
            ],
            "verified_on": "2025-06-02"
        }] })
    );
}

#[tokio::test]
async fn serves_an_empty_list_without_an_entry() {
    let registry = Registry(Some((actor("PA1"), Vec::new())));

    let (status, _, bytes) = get(registry, "/api/acteurs/PA1/condamnations").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body(&bytes), json!({ "convictions": [] }));
}

#[tokio::test]
async fn forbids_any_cache() {
    let entries = vec![published(1, version(day(2022, 3, 1), "peine fictive"))];
    let requests = [
        (
            Registry(Some((actor("PA1"), entries.clone()))),
            "/api/acteurs/PA1/condamnations",
        ),
        (
            Registry(Some((candidate("personne-fictive"), entries))),
            "/api/candidats-2027/personne-fictive/condamnations",
        ),
        (Registry(None), "/api/acteurs/PA1/condamnations"),
    ];

    let mut answered = Vec::new();
    for (registry, uri) in requests {
        let (status, headers, _) = get(registry, uri).await;
        let cache = headers
            .get(header::CACHE_CONTROL)
            .map(|value| value.to_str().unwrap().to_string());
        answered.push((status, cache));
    }

    let no_store = Some("no-store".to_string());
    assert_eq!(
        answered,
        vec![
            (StatusCode::OK, no_store.clone()),
            (StatusCode::OK, no_store.clone()),
            (StatusCode::INTERNAL_SERVER_ERROR, no_store),
        ]
    );
}

#[tokio::test]
async fn hides_the_detail_of_a_registry_failure() {
    let (status, _, bytes) = get(Registry(None), "/api/acteurs/PA1/condamnations").await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(String::from_utf8(bytes).unwrap(), INTERNAL_ERROR_MESSAGE);
}
