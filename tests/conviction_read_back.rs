//! Un brouillon du registre des condamnations écrit en base se relit à
//! l'identique, et son abandon n'en laisse aucune ligne (`ConvictionRepository`).
//!
//! Seul un vrai Postgres met à l'épreuve la migration, la transaction et les
//! clés. La CI n'en a pas, d'où `#[ignore]`. Les migrations sont jouées sur la
//! base visée, qui doit donc être jetable :
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test conviction_read_back -- --ignored --test-threads=1
//! ```

use chrono::NaiveDate;
use quivotequoi::application::ports::conviction_repository::ConvictionRepository;
use quivotequoi::domain::actor::ActorUid;
use quivotequoi::domain::candidate::CandidateId;
use quivotequoi::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, WikidataId};
use quivotequoi::domain::conviction::{
    Conviction, ConvictionId, DraftEntry, DraftVersion, PublishedVersion,
};
use quivotequoi::domain::conviction_record::{ConvictionRecord, OfficialSource, SourceKind};
use quivotequoi::domain::conviction_trace::{ConvictionTrace, WithdrawalReason};
use quivotequoi::infrastructure::persistence::pg_conviction_repository::PgConvictionRepository;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const DEPUTY: &str = "PA996001";
const OTHER_DEPUTY: &str = "PA996002";
const DRAFTED_DEPUTY: &str = "PA996003";
const CANDIDATE: &str = "test-conviction-candidate";
const WIKIDATA: &str = "Q999000001";

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn today() -> NaiveDate {
    date(2026, 3, 2)
}

fn person(actor: Option<&str>, candidate: Option<&str>) -> ConvictedPerson {
    ConvictedPerson::new(
        actor.map(|uid| ActorUid::new(uid.to_string()).unwrap()),
        candidate.map(|id| CandidateId::new(id.to_string()).unwrap()),
        WikidataId::parse(WIKIDATA).unwrap(),
    )
    .unwrap()
}

fn source(kind: SourceKind, path: &str) -> OfficialSource {
    OfficialSource::new(kind, format!("https://conviction.test/{path}")).unwrap()
}

fn record(court: &str, decided_on: NaiveDate) -> ConvictionRecord {
    ConvictionRecord::new(
        court.to_string(),
        Some(decided_on),
        vec![
            "Première infraction fictive".to_string(),
            "Seconde infraction, \"citée\" mot pour mot".to_string(),
        ],
        "Peine fictive : 12 mois".to_string(),
        vec![
            source(SourceKind::CourtStatement, "communique"),
            source(SourceKind::OfficialGazette, "journal"),
        ],
        today(),
    )
    .unwrap()
}

fn entry(person: ConvictedPerson, record: ConvictionRecord, author: &str) -> DraftEntry {
    DraftEntry {
        person,
        record,
        author: author.to_string(),
    }
}

async fn draft(
    repo: &PgConvictionRepository,
    person: ConvictedPerson,
    decided_on: NaiveDate,
) -> Conviction {
    Conviction::draft(
        repo.next_id().await.unwrap(),
        entry(
            person,
            record("Tribunal fictif", decided_on),
            "Saisie Fictive",
        ),
        Some(date(2026, 6, 1)),
        today(),
    )
    .unwrap()
}

/// L'ordre des fiches n'est pas promis par le port.
fn sorted(mut fiches: Vec<Fiche>) -> Vec<Fiche> {
    fiches.sort_by(|a, b| (a.kind.as_str(), &a.id).cmp(&(b.kind.as_str(), &b.id)));
    fiches
}

fn fiche(kind: FicheKind, id: &str, name: &str) -> Fiche {
    Fiche {
        kind,
        id: id.to_string(),
        name: name.to_string(),
    }
}

async fn execute(pool: &PgPool, sql: &str) {
    sqlx::raw_sql(sql).execute(pool).await.unwrap();
}

async fn remove_fixture(pool: &PgPool) {
    execute(
        pool,
        "DELETE FROM convictions WHERE id IN
             (SELECT conviction_id FROM conviction_versions WHERE wikidata_id = 'Q999000001');
         DELETE FROM presidential_candidates WHERE id LIKE 'test-conviction%';
         DELETE FROM deputy_mandates WHERE actor_uid LIKE 'PA996%';
         DELETE FROM actors WHERE uid LIKE 'PA996%';",
    )
    .await;
}

/// Trois députés fictifs, et une candidature liée au premier.
async fn pool() -> PgPool {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL required");
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    remove_fixture(&pool).await;
    execute(
        &pool,
        "INSERT INTO actors (uid, first_name, last_name, role) VALUES
             ('PA996001', 'Camille', 'Testeur', 'deputy'),
             ('PA996002', 'Camille', 'Autre', 'deputy'),
             ('PA996003', 'Camille', 'Brouillon', 'deputy');
         INSERT INTO deputy_mandates (source_uid, actor_uid, legislature) VALUES
             ('PM996001', 'PA996001', 17),
             ('PM996002', 'PA996002', 17),
             ('PM996003', 'PA996003', 17);
         INSERT INTO presidential_candidates
             (id, display_name, declared_on, declaration_source_url, declaration_source_label,
              deputy_uid, deputy_source_url, deputy_source_label)
         VALUES ('test-conviction-candidate', 'Candidature Fictive', '2026-01-10',
                 'https://conviction.test/declaration', 'Déclaration fictive',
                 'PA996001', 'https://conviction.test/depute', 'Fiche fictive');",
    )
    .await;
    pool
}

async fn count(pool: &PgPool, sql: &str, id: ConvictionId) -> i64 {
    sqlx::query_scalar(sql)
        .bind(id.0)
        .fetch_one(pool)
        .await
        .unwrap()
}

// [RM CONDAMNATIONS/RM-05]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_a_draft_back_as_written() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let written = draft(
        &repo,
        person(Some(DEPUTY), Some(CANDIDATE)),
        date(2025, 1, 14),
    )
    .await;

    repo.add(&written).await.unwrap();
    let read = repo.load(written.id()).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(read, Some(written));
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn replaces_the_draft_content_on_save() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let mut conviction = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 14)).await;
    repo.add(&conviction).await.unwrap();
    conviction
        .revise_draft(
            entry(
                person(None, Some(CANDIDATE)),
                record("Cour fictive", date(2025, 2, 3)),
                "Autre Saisie",
            ),
            None,
            today(),
        )
        .unwrap();

    repo.save(&conviction).await.unwrap();
    let read = repo.load(conviction.id()).await.unwrap();
    let versions = count(
        &pool,
        "SELECT COUNT(*) FROM conviction_versions WHERE conviction_id = $1",
        conviction.id(),
    )
    .await;
    remove_fixture(&pool).await;

    assert_eq!(read, Some(conviction));
    assert_eq!(versions, 1);
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn refuses_to_save_an_erased_entry() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let conviction = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 14)).await;
    repo.add(&conviction).await.unwrap();
    repo.erase_draft(conviction.id()).await.unwrap();

    let outcome = repo.save(&conviction).await;
    let read = repo.load(conviction.id()).await.unwrap();
    remove_fixture(&pool).await;

    assert!(outcome.is_err());
    assert_eq!(read, None);
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn leaves_no_row_after_an_abandoned_draft() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let traces = "SELECT COUNT(*) FROM conviction_traces WHERE $1::BIGINT IS NOT NULL";
    let conviction = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 14)).await;
    let id = conviction.id();
    let traces_before = count(&pool, traces, id).await;
    let entry_rows = "SELECT COUNT(*) FROM convictions WHERE id = $1";
    let version_rows = "SELECT COUNT(*) FROM conviction_versions WHERE conviction_id = $1";
    repo.add(&conviction).await.unwrap();
    let written = (
        count(&pool, entry_rows, id).await,
        count(&pool, version_rows, id).await,
    );

    repo.erase_draft(id).await.unwrap();
    let left = (
        count(&pool, entry_rows, id).await,
        count(&pool, version_rows, id).await,
    );
    let traces_after = count(&pool, traces, id).await;
    remove_fixture(&pool).await;

    assert_eq!(written, (1, 1));
    assert_eq!(left, (0, 0));
    assert_eq!(traces_after, traces_before);
}

/// Lignes de `convictions` et de `conviction_versions` de l'entrée.
async fn entry_rows(pool: &PgPool, id: ConvictionId) -> (i64, i64) {
    (
        count(pool, "SELECT COUNT(*) FROM convictions WHERE id = $1", id).await,
        count(
            pool,
            "SELECT COUNT(*) FROM conviction_versions WHERE conviction_id = $1",
            id,
        )
        .await,
    )
}

async fn last_trace(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT COALESCE(MAX(id), 0) FROM conviction_traces")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Traces écrites depuis `after`, ligne entière sauf la clé.
async fn traces_since(pool: &PgPool, after: i64) -> Vec<serde_json::Value> {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT (to_jsonb(t) - 'id')::TEXT FROM conviction_traces t WHERE id > $1 ORDER BY id",
    )
    .bind(after)
    .fetch_all(pool)
    .await
    .unwrap();
    rows.iter()
        .map(|row| serde_json::from_str(row).unwrap())
        .collect()
}

/// Entrée publiée, correction en attente comprise.
async fn publish_with_pending_correction(repo: &PgConvictionRepository) -> Conviction {
    let pending = DraftVersion {
        person: person(Some(DEPUTY), None),
        record: record("Cour fictive", date(2025, 2, 3)),
        entered_by: "Autre Saisie".to_string(),
        revision: 1,
    };
    let publication = published(
        repo.next_id().await.unwrap(),
        person(Some(DEPUTY), None),
        Some(pending),
    );
    repo.add(&publication).await.unwrap();
    publication
}

fn withdrawal(reason: WithdrawalReason) -> ConvictionTrace {
    ConvictionTrace::Withdrawn {
        reason,
        on: today(),
    }
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn leaves_only_the_kind_reason_and_date_of_a_withdrawal() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let publication = publish_with_pending_correction(&repo).await;
    let id = publication.id();
    let written = entry_rows(&pool, id).await;
    let before = last_trace(&pool).await;

    let outcome = repo
        .withdraw(id, &withdrawal(WithdrawalReason::Amnesty))
        .await;
    let left = entry_rows(&pool, id).await;
    let traces = traces_since(&pool, before).await;
    remove_fixture(&pool).await;

    assert!(outcome.is_ok(), "{outcome:?}");
    assert_eq!(written, (1, 2));
    assert_eq!(left, (0, 0));
    assert_eq!(
        traces,
        vec![serde_json::json!({
            "kind": "withdrawn",
            "reason": "amnesty",
            "recorded_on": "2026-03-02",
        })]
    );
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn writes_no_trace_when_the_entry_is_already_gone() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let id = publish_with_pending_correction(&repo).await.id();
    let first = repo
        .withdraw(id, &withdrawal(WithdrawalReason::Amnesty))
        .await;
    let before = last_trace(&pool).await;

    let second = repo
        .withdraw(id, &withdrawal(WithdrawalReason::Error))
        .await;
    let traces = traces_since(&pool, before).await;
    remove_fixture(&pool).await;

    assert!(first.is_ok(), "{first:?}");
    assert!(second.is_err());
    assert_eq!(traces, Vec::<serde_json::Value>::new());
}

// [RM CONDAMNATIONS/RM-04]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn finds_the_entries_decided_on_a_date() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let first = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 14)).await;
    let second = draft(&repo, person(Some(OTHER_DEPUTY), None), date(2025, 1, 14)).await;
    let elsewhen = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 15)).await;
    for conviction in [&first, &second, &elsewhen] {
        repo.add(conviction).await.unwrap();
    }

    let mut found = repo.decided_on(date(2025, 1, 14)).await.unwrap();
    found.sort_by_key(|conviction| conviction.id().0);
    remove_fixture(&pool).await;

    assert_eq!(found, vec![first, second]);
}

// [RM CONDAMNATIONS/RM-04]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn names_every_fiche_of_a_person_including_the_linked_deputy() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());

    let fiches = repo
        .fiches_of(&person(None, Some(CANDIDATE)))
        .await
        .unwrap();
    remove_fixture(&pool).await;

    assert_eq!(
        sorted(fiches),
        vec![
            fiche(FicheKind::Candidate, CANDIDATE, "Candidature Fictive"),
            fiche(FicheKind::Deputy, DEPUTY, "Camille Testeur"),
        ]
    );
}

/// Version publiée à la révision 1, celle du brouillon dont elle est issue.
fn published(id: ConvictionId, person: ConvictedPerson, draft: Option<DraftVersion>) -> Conviction {
    let version = PublishedVersion {
        person,
        record: record("Tribunal fictif", date(2025, 1, 14)),
        entered_by: "Saisie Fictive".to_string(),
        reviewed_by: "Relecture Fictive".to_string(),
        first_published_on: today(),
        verified_on: today(),
    };
    Conviction::restore(id, Some(version), draft, None, 1)
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn refuses_a_second_save_of_the_same_revision() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let original = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 14)).await;
    repo.add(&original).await.unwrap();
    let revised = |author: &str| {
        let mut conviction = original.clone();
        conviction
            .revise_draft(
                entry(
                    person(Some(DEPUTY), None),
                    record("Cour fictive", date(2025, 2, 3)),
                    author,
                ),
                None,
                today(),
            )
            .unwrap();
        conviction
    };
    let first = revised("Première Saisie");

    repo.save(&first).await.unwrap();
    let second = repo.save(&revised("Seconde Saisie")).await;
    let read = repo.load(original.id()).await.unwrap();
    remove_fixture(&pool).await;

    assert!(second.is_err());
    assert_eq!(read, Some(first));
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn saves_a_first_publication_once_at_the_revision_of_its_draft() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let drafted = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 14)).await;
    repo.add(&drafted).await.unwrap();
    let publication = published(drafted.id(), person(Some(DEPUTY), None), None);

    let first = repo.save(&publication).await;
    let second = repo.save(&publication).await;
    let read = repo.load(drafted.id()).await.unwrap();
    remove_fixture(&pool).await;

    assert!(first.is_ok());
    assert!(second.is_err());
    assert_eq!(read, Some(publication));
}

// [RM CONDAMNATIONS/RM-09]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn refuses_to_save_a_revision_loaded_before_the_publication() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let drafted = draft(&repo, person(Some(DEPUTY), None), date(2025, 1, 14)).await;
    repo.add(&drafted).await.unwrap();
    let mut stale = drafted.clone();
    stale
        .revise_draft(
            entry(
                person(Some(DEPUTY), None),
                record("Cour fictive", date(2025, 2, 3)),
                "Saisie Tardive",
            ),
            None,
            today(),
        )
        .unwrap();
    let publication = published(drafted.id(), person(Some(DEPUTY), None), None);
    repo.save(&publication).await.unwrap();

    let late = repo.save(&stale).await;
    let read = repo.load(drafted.id()).await.unwrap();
    remove_fixture(&pool).await;

    assert!(late.is_err());
    assert_eq!(read, Some(publication));
}

// [RM CONDAMNATIONS/RM-04]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn lists_drafts_and_published_entries_with_their_fiches() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let drafted = draft(&repo, person(Some(OTHER_DEPUTY), None), date(2025, 1, 14)).await;
    repo.add(&drafted).await.unwrap();
    // Le brouillon en attente désigne une autre personne : les fiches sont celles du publié.
    let pending = DraftVersion {
        person: person(Some(DRAFTED_DEPUTY), None),
        record: record("Cour fictive", date(2025, 2, 3)),
        entered_by: "Autre Saisie".to_string(),
        revision: 1,
    };
    let publication = published(
        repo.next_id().await.unwrap(),
        person(None, Some(CANDIDATE)),
        Some(pending),
    );
    repo.add(&publication).await.unwrap();

    let listed = repo.list().await.unwrap();
    let read = repo.load(publication.id()).await.unwrap();
    remove_fixture(&pool).await;

    let found = |id: ConvictionId| {
        let listing = listed
            .iter()
            .find(|listing| listing.conviction.id() == id)
            .unwrap();
        (listing.conviction.clone(), sorted(listing.fiches.clone()))
    };
    assert_eq!(
        found(drafted.id()),
        (
            drafted.clone(),
            vec![fiche(FicheKind::Deputy, OTHER_DEPUTY, "Camille Autre")]
        )
    );
    assert_eq!(
        found(publication.id()),
        (
            publication.clone(),
            vec![
                fiche(FicheKind::Candidate, CANDIDATE, "Candidature Fictive"),
                fiche(FicheKind::Deputy, DEPUTY, "Camille Testeur"),
            ]
        )
    );
    assert_eq!(read, Some(publication));
}

// [RM CONDAMNATIONS/RM-04]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn gives_the_deputy_linked_to_a_candidacy() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let candidacy = |id: &str| CandidateId::new(id.to_string()).unwrap();

    let linked = repo.linked_deputy(&candidacy(CANDIDATE)).await.unwrap();
    let unknown = repo
        .linked_deputy(&candidacy("test-conviction-unknown"))
        .await
        .unwrap();
    remove_fixture(&pool).await;

    assert_eq!(
        linked,
        Some(fiche(FicheKind::Deputy, DEPUTY, "Camille Testeur"))
    );
    assert_eq!(unknown, None);
}

// [RM CONDAMNATIONS/RM-05]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn keeps_an_entry_whose_candidate_was_removed() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    let written = draft(&repo, person(None, Some(CANDIDATE)), date(2025, 1, 14)).await;
    repo.add(&written).await.unwrap();

    execute(
        &pool,
        "DELETE FROM presidential_candidates WHERE id = 'test-conviction-candidate'",
    )
    .await;
    let read = repo.load(written.id()).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(read, Some(written));
}

// [RM CONDAMNATIONS/RM-04]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn names_the_fiches_designated_by_another_published_entry_of_the_same_person() {
    let pool = pool().await;
    let repo = PgConvictionRepository::new(pool.clone());
    execute(
        &pool,
        "WITH published AS (
             INSERT INTO convictions (last_revision, first_published_on, verified_on, reviewed_by)
             VALUES (1, '2026-02-01', '2026-02-01', 'Relecture Fictive')
             RETURNING id
         )
         INSERT INTO conviction_versions
             (conviction_id, status, actor_uid, wikidata_id, court, decided_on, offences,
              sentence, sources, entered_by, revision)
         SELECT id, 'published', 'PA996002', 'Q999000001', 'Tribunal fictif', '2024-05-06',
                ARRAY['Infraction fictive'], 'Peine fictive', '[]'::JSONB, 'Saisie Fictive', 1
         FROM published",
    )
    .await;
    // Un brouillon ne rattache aucune fiche à la personne.
    let unpublished = draft(&repo, person(Some(DRAFTED_DEPUTY), None), date(2025, 1, 14)).await;
    repo.add(&unpublished).await.unwrap();

    let fiches = repo
        .fiches_of(&person(None, Some(CANDIDATE)))
        .await
        .unwrap();
    remove_fixture(&pool).await;

    assert_eq!(
        sorted(fiches),
        vec![
            fiche(FicheKind::Candidate, CANDIDATE, "Candidature Fictive"),
            fiche(FicheKind::Deputy, DEPUTY, "Camille Testeur"),
            fiche(FicheKind::Deputy, OTHER_DEPUTY, "Camille Autre"),
        ]
    );
}
