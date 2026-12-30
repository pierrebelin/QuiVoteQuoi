//! Routes des votes et de la participation d'un depute :
//! `/api/deputes/{uid}/votes` et `/api/deputes/{uid}/participation`
//! (DEPUTES-VOTES RM-02, RM-08, RM-10, RM-13, CU-03, CU-04).
//!
//! Pool Postgres en `connect_lazy` : les ports des fiches, des votes et des
//! themes sont doubles, aucun autre port n'est lu par ces routes, le test
//! tourne sans base.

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
use quivotequoi::application::ports::deputy_vote_repository::{
    DeputyVote, DeputyVotePage, DeputyVoteQuery, DeputyVoteRepository,
};
use quivotequoi::application::ports::theme_repository::{
    AssignedFamily, AttemptOutcome, MethodReport, PendingDossier, ScrutinSubject, TextLink,
    TextPage, TextScrutin, TextSummary, ThemeRepository,
};
use quivotequoi::domain::actor::{Actor, ActorRole, ActorUid, GroupUid};
use quivotequoi::domain::deputy::{
    DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate, PublishedGroup,
};
use quivotequoi::domain::deputy_participation::{LedgerEntry, PARTICIPATION_RULE};
use quivotequoi::domain::deputy_roster::DeputyRoster;
use quivotequoi::domain::scrutin::VotePosition;
use quivotequoi::domain::theme::{
    DebatedText, FamilyCode, SubjectRef, TextKey, ThemeAssignment, ThemeProposal,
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
use quivotequoi::infrastructure::persistence::pg_vote_explanation_repository::PgVoteExplanationRepository;
use quivotequoi::AppState;

const KNOWN_UID: &str = "PA1";
const SILENT_UID: &str = "PA2";
const TOTAL_VOTES: i64 = 25;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

// Local: seul ce test lit le port des fiches par ces routes ; PA1 a un mandat
// en cours depuis le 8 juillet 2024, PA2 un mandat d'un mois clos par une
// nomination au Gouvernement, sans aucun vote.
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
        let silent = uid.as_str() == SILENT_UID;
        if uid.as_str() != KNOWN_UID && !silent {
            return Ok(None);
        }
        let actor = Actor::new(
            ActorUid::new(uid.as_str().to_string()).unwrap(),
            Some("Mme".to_string()),
            "Jeanne".to_string(),
            "Martin".to_string(),
            ActorRole::Deputy,
        )
        .unwrap();
        let mandate = DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new("PM1".to_string()).unwrap(),
            actor_uid: ActorUid::new(uid.as_str().to_string()).unwrap(),
            legislature,
            constituency: None,
            took_office: NaiveDate::from_ymd_opt(2024, 7, 8),
            ended: silent.then(|| day(2024, 8, 8)),
            entry_cause: None,
            end_cause: silent.then(|| "Nomination comme membre du Gouvernement".to_string()),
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

fn vote() -> DeputyVote {
    DeputyVote {
        scrutin_uid: "VTANR5L17V42".into(),
        number: "42".into(),
        legislature: 17,
        date: day(2024, 10, 1),
        subject: "l'ensemble du projet de loi de finances".into(),
        ballot_type_label: "SOR".into(),
        outcome_label: "adopté".into(),
        position: VotePosition::For,
        cause: None,
        by_delegation: false,
        group: PublishedGroup::Known {
            uid: GroupUid::new("PO800".to_string()).unwrap(),
            label: Some("Groupe PO800".into()),
        },
        correction: None,
    }
}

// Local: seul ce test sert des votes et un registre par ces routes ; la page
// 1 porte un vote sur 25, les suivantes sont vides.
struct SeededVotes;

#[async_trait]
impl DeputyVoteRepository for SeededVotes {
    async fn votes_of(
        &self,
        uid: &ActorUid,
        query: &DeputyVoteQuery,
    ) -> Result<DeputyVotePage, RepositoryError> {
        if uid.as_str() == SILENT_UID {
            return Ok(DeputyVotePage {
                items: Vec::new(),
                total: 0,
                without_theme: Some(0),
            });
        }
        let items = if query.page() == 1 {
            vec![vote()]
        } else {
            Vec::new()
        };
        Ok(DeputyVotePage {
            items,
            total: TOTAL_VOTES,
            without_theme: Some(2),
        })
    }

    async fn participation_ledger(
        &self,
        uid: &ActorUid,
        _legislature: u16,
    ) -> Result<Vec<LedgerEntry>, RepositoryError> {
        if uid.as_str() == SILENT_UID {
            return Ok(Vec::new());
        }
        Ok(vec![
            LedgerEntry {
                date: day(2024, 8, 1),
                position: Some(VotePosition::For),
                cause: None,
            },
            LedgerEntry {
                date: day(2024, 8, 2),
                position: None,
                cause: None,
            },
        ])
    }
}

// Local: seul `families_of_scrutins` est lu par ces routes ; tout autre appel
// est un oubli du test.
struct SeededThemes;

#[async_trait]
impl ThemeRepository for SeededThemes {
    async fn scrutin_subjects(&self) -> Result<Vec<ScrutinSubject>, RepositoryError> {
        unimplemented!()
    }
    async fn save_texts(&self, _texts: &[DebatedText]) -> Result<usize, RepositoryError> {
        unimplemented!()
    }
    async fn link_scrutins(&self, _links: &[TextLink]) -> Result<usize, RepositoryError> {
        unimplemented!()
    }
    async fn link_dossiers_through_scrutins(&self) -> Result<usize, RepositoryError> {
        unimplemented!()
    }
    async fn texts_awaiting_proposal(
        &self,
        _limit: i64,
    ) -> Result<Vec<DebatedText>, RepositoryError> {
        unimplemented!()
    }
    async fn dossiers_awaiting_proposal(
        &self,
        _limit: i64,
    ) -> Result<Vec<PendingDossier>, RepositoryError> {
        unimplemented!()
    }
    async fn record_attempt(
        &self,
        _subject: &SubjectRef,
        _on: NaiveDate,
        _outcome: AttemptOutcome,
    ) -> Result<(), RepositoryError> {
        unimplemented!()
    }
    async fn save_proposal(&self, _proposal: &ThemeProposal) -> Result<(), RepositoryError> {
        unimplemented!()
    }
    async fn latest_proposal(
        &self,
        _subject: &SubjectRef,
    ) -> Result<Option<ThemeProposal>, RepositoryError> {
        unimplemented!()
    }
    async fn replace_assignments(
        &self,
        _subject: &SubjectRef,
        _closed_on: NaiveDate,
        _opened: &[ThemeAssignment],
    ) -> Result<(), RepositoryError> {
        unimplemented!()
    }
    async fn assignment_history(
        &self,
        _subject: &SubjectRef,
    ) -> Result<Vec<ThemeAssignment>, RepositoryError> {
        unimplemented!()
    }
    async fn text_by_key(&self, _key: &TextKey) -> Result<Option<TextSummary>, RepositoryError> {
        unimplemented!()
    }
    async fn scrutins_of_text(
        &self,
        _key: &TextKey,
        _limit: i64,
        _offset: i64,
    ) -> Result<Vec<TextScrutin>, RepositoryError> {
        unimplemented!()
    }
    async fn texts_by_family(
        &self,
        _family: FamilyCode,
        _limit: i64,
        _offset: i64,
    ) -> Result<TextPage, RepositoryError> {
        unimplemented!()
    }
    async fn unassigned_texts(
        &self,
        _limit: i64,
        _offset: i64,
    ) -> Result<TextPage, RepositoryError> {
        unimplemented!()
    }
    async fn families_of_scrutins(
        &self,
        scrutin_uids: &[String],
    ) -> Result<HashMap<String, Vec<AssignedFamily>>, RepositoryError> {
        Ok(scrutin_uids
            .iter()
            .map(|uid| {
                (
                    uid.clone(),
                    vec![AssignedFamily {
                        family: FamilyCode::Logement,
                        opened_on: day(2024, 11, 1),
                        motive: None,
                    }],
                )
            })
            .collect())
    }
    async fn families_of_dossier(
        &self,
        _dossier_uid: &str,
    ) -> Result<Vec<AssignedFamily>, RepositoryError> {
        unimplemented!()
    }
    async fn method_report(&self) -> Result<MethodReport, RepositoryError> {
        unimplemented!()
    }
    async fn text_count(&self) -> Result<i64, RepositoryError> {
        unimplemented!()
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
        deputy_votes: Arc::new(SeededVotes),
        deputy_initiatives: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_initiative_repository::PgDeputyInitiativeRepository::new(db.clone()),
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
        theme_repository: Arc::new(SeededThemes),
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn serves_votes_with_the_scrutin_official_url_the_published_group_and_the_position() {
    let (status, bytes) = get("/api/deputes/PA1/votes?per_page=10").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let first = &json["votes"][0];
    assert_eq!(
        first["official_url"],
        "https://www.assemblee-nationale.fr/dyn/17/scrutins/42"
    );
    assert_eq!(first["group"]["published"], true);
    assert_eq!(first["group"]["uid"], "PO800");
    assert_eq!(first["position"], "for");
    assert_eq!(first["themes"][0], "logement");
    assert_eq!(json["total"], TOTAL_VOTES);
    assert_eq!(json["total_pages"], 3);
}

#[tokio::test]
async fn serves_an_empty_list_beyond_the_last_page() {
    let (status, bytes) = get("/api/deputes/PA1/votes?per_page=10&page=4").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["votes"].as_array().unwrap().len(), 0);
    assert_eq!(json["total_pages"], 3);
}

#[tokio::test]
async fn serves_an_empty_list_and_the_closed_mandate_for_a_deputy_without_votes() {
    let (status, bytes) = get("/api/deputes/PA2/votes").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["votes"].as_array().unwrap().len(), 0);
    assert_eq!(json["total"], 0);
    let period = &json["mandate_periods"][0];
    assert_eq!(period["took_office"], "2024-07-08");
    assert_eq!(period["ended"], "2024-08-08");
    assert_eq!(
        period["end_cause"],
        "Nomination comme membre du Gouvernement"
    );
}

#[tokio::test]
async fn serves_zero_participation_with_the_rule_for_a_deputy_without_votes() {
    let (status, bytes) = get("/api/deputes/PA2/participation").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["took_part"], 0);
    assert_eq!(json["rule"], PARTICIPATION_RULE);
    assert_eq!(json["mandate_periods"][0]["ended"], "2024-08-08");
}

#[tokio::test]
async fn refuses_an_unknown_theme_with_the_admitted_values() {
    let (status, bytes) = get("/api/deputes/PA1/votes?theme=astrologie").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let message = text(&bytes);
    for family in FamilyCode::ALL {
        assert!(
            message.contains(family.as_str()),
            "valeur admise absente du message : {} dans {message}",
            family.as_str()
        );
    }
}

#[tokio::test]
async fn refuses_an_unknown_position_with_the_admitted_values() {
    let (status, bytes) = get("/api/deputes/PA1/votes?position=peut-etre").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let message = text(&bytes);
    for admitted in ["for", "against", "abstention", "not_voting"] {
        assert!(
            message.contains(admitted),
            "valeur admise absente du message : {admitted} dans {message}"
        );
    }
}

#[tokio::test]
async fn serves_participation_as_raw_counts_with_its_rule_and_no_rate_rank_or_score_field() {
    let (status, bytes) = get("/api/deputes/PA1/participation").await;

    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["took_part"], 1);
    assert_eq!(json["held"], 2);
    assert_eq!(json["rule"], PARTICIPATION_RULE);
    let mut keys: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "coverage_note",
            "held",
            "mandate_periods",
            "not_voting",
            "rule",
            "took_part"
        ]
    );
}

#[tokio::test]
async fn answers_not_found_with_the_same_message_for_an_unknown_deputy_on_votes_and_participation()
{
    let (votes_status, votes) = get("/api/deputes/PA999/votes").await;
    let (participation_status, participation) = get("/api/deputes/PA999/participation").await;
    let (_, profile) = get("/api/deputes/PA999").await;

    assert_eq!(votes_status, StatusCode::NOT_FOUND);
    assert_eq!(participation_status, StatusCode::NOT_FOUND);
    assert!(!votes.is_empty(), "message constant attendu");
    assert_eq!(votes, participation);
    assert_eq!(votes, profile);
}
