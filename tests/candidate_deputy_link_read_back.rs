//! Le lien d'une candidature à sa fiche de député de la 17e législature est
//! relu tel quel avec sa source, ou absent quand la candidature n'en porte pas.
//! Un lien incomplet, une source non `https://`, un libellé vide, ou un député
//! sans mandat de 17e sont refusés à l'enregistrement, sans empêcher la
//! candidature sans lien.
//!
//! Seul un vrai Postgres relit la migration, les contraintes et le déclencheur.
//! La CI n'en a pas, d'où `#[ignore]`. Les migrations sont jouées sur la base
//! visée, qui doit donc être jetable :
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test candidate_deputy_link_read_back -- --ignored --test-threads=1
//! ```

use quivotequoi::application::ports::candidate_repository::CandidateRepository;
use quivotequoi::domain::actor::ActorUid;
use quivotequoi::domain::deputy_link::DeputyLink;
use quivotequoi::infrastructure::persistence::pg_candidate_repository::PgCandidateRepository;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const HOST: &str = "https://candidate-deputy-link.test";
const CANDIDATE_ID: &str = "test-deputy-link";
const NO_LINK_CANDIDATE_ID: &str = "test-deputy-link-none";
const CHECK_CANDIDATE_ID: &str = "test-deputy-link-check";
const NO_MANDATE_CANDIDATE_ID: &str = "test-deputy-link-no-mandate";
const UNKNOWN_DEPUTY_CANDIDATE_ID: &str = "test-deputy-link-unknown";
const DEPUTY_UID: &str = "PA-TEST-LINK-17";
const SIXTEENTH_DEPUTY_UID: &str = "PA-TEST-LINK-16";
const UNKNOWN_DEPUTY_UID: &str = "PA-TEST-LINK-UNKNOWN";
const SOURCE_LABEL: &str = "Assemblee nationale — fiche depute";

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

async fn remove_fixture(pool: &PgPool) {
    sqlx::query("DELETE FROM presidential_candidates WHERE id LIKE 'test-deputy-link%'")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM deputy_mandates WHERE actor_uid LIKE 'PA-TEST-LINK%'")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM actors WHERE uid LIKE 'PA-TEST-LINK%'")
        .execute(pool)
        .await
        .unwrap();
}

async fn insert_actor(pool: &PgPool, uid: &str) {
    sqlx::query(
        "INSERT INTO actors (uid, first_name, last_name, role)
         VALUES ($1, 'Depute', 'De test', 'deputy')",
    )
    .bind(uid)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_mandate(pool: &PgPool, source_uid: &str, actor_uid: &str, legislature: i16) {
    sqlx::query(
        "INSERT INTO deputy_mandates (source_uid, actor_uid, legislature)
         VALUES ($1, $2, $3)",
    )
    .bind(source_uid)
    .bind(actor_uid)
    .bind(legislature)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_candidate(pool: &PgPool, id: &str) {
    insert_candidate_with_link(pool, id, None, None, None)
        .await
        .unwrap();
}

async fn insert_candidate_with_link(
    pool: &PgPool,
    id: &str,
    deputy_uid: Option<&str>,
    source_url: Option<&str>,
    source_label: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO presidential_candidates
             (id, display_name, declared_on, declaration_source_url, declaration_source_label,
              deputy_uid, deputy_source_url, deputy_source_label)
         VALUES ($1, 'Candidature de test', '2026-09-01', $2, 'Article de presse', $3, $4, $5)",
    )
    .bind(id)
    .bind(format!("{HOST}/presse/declaration"))
    .bind(deputy_uid)
    .bind(source_url)
    .bind(source_label)
    .execute(pool)
    .await
    .map(|_| ())
}

async fn set_link(
    pool: &PgPool,
    id: &str,
    deputy_uid: &str,
    source_url: &str,
    source_label: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE presidential_candidates
            SET deputy_uid = $2, deputy_source_url = $3, deputy_source_label = $4
          WHERE id = $1",
    )
    .bind(id)
    .bind(deputy_uid)
    .bind(source_url)
    .bind(source_label)
    .execute(pool)
    .await
    .map(|_| ())
}

fn sqlstate(error: sqlx::Error) -> Option<String> {
    match error {
        sqlx::Error::Database(db) => db.code().map(|code| code.to_string()),
        _ => None,
    }
}

async fn deputy_link_of(pool: &PgPool, id: &str) -> Option<DeputyLink> {
    PgCandidateRepository::new(pool.clone())
        .list_candidates()
        .await
        .unwrap()
        .into_iter()
        .find(|record| record.id.as_str() == id)
        .expect("candidate in registry")
        .deputy_link
}

fn source_url(uid: &str) -> String {
    format!("{HOST}/deputes/{uid}")
}

// [RM CANDIDATS/RM-02]
// [RM CANDIDATS/RM-03]
// [RM CANDIDATS/RM-04]
// [RM CANDIDATS/RM-06]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn reads_back_the_deputy_link_and_its_source() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    insert_actor(&pool, DEPUTY_UID).await;
    insert_mandate(&pool, "PM-TEST-LINK-17", DEPUTY_UID, 17).await;
    let url = source_url(DEPUTY_UID);
    insert_candidate_with_link(
        &pool,
        CANDIDATE_ID,
        Some(DEPUTY_UID),
        Some(&url),
        Some(SOURCE_LABEL),
    )
    .await
    .unwrap();

    let link = deputy_link_of(&pool, CANDIDATE_ID).await;
    remove_fixture(&pool).await;

    let expected = DeputyLink::new(
        ActorUid::new(DEPUTY_UID.into()).unwrap(),
        url,
        SOURCE_LABEL.into(),
    )
    .unwrap();
    assert_eq!(link, Some(expected));
}

// [RM CANDIDATS/RM-02]
// [RM CANDIDATS/RM-04]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn reads_no_link_for_a_candidate_without_one() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    insert_candidate(&pool, NO_LINK_CANDIDATE_ID).await;

    let link = deputy_link_of(&pool, NO_LINK_CANDIDATE_ID).await;
    remove_fixture(&pool).await;

    assert_eq!(link, None);
}

// [RM CANDIDATS/RM-02]
// [RM CANDIDATS/RM-06]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn refuses_a_link_missing_its_source() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    insert_actor(&pool, DEPUTY_UID).await;
    insert_mandate(&pool, "PM-TEST-LINK-17", DEPUTY_UID, 17).await;

    let result = insert_candidate_with_link(
        &pool,
        CHECK_CANDIDATE_ID,
        Some(DEPUTY_UID),
        None,
        Some(SOURCE_LABEL),
    )
    .await;
    remove_fixture(&pool).await;

    assert_eq!(
        sqlstate(result.unwrap_err()).as_deref(),
        Some("23514"),
        "le lien sans sa source est rejete par le CHECK"
    );
}

// [RM CANDIDATS/RM-02]
// [RM CANDIDATS/RM-06]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn refuses_a_link_missing_its_deputy() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    let url = source_url(DEPUTY_UID);

    let result = insert_candidate_with_link(
        &pool,
        CHECK_CANDIDATE_ID,
        None,
        Some(&url),
        Some(SOURCE_LABEL),
    )
    .await;
    remove_fixture(&pool).await;

    assert_eq!(
        sqlstate(result.unwrap_err()).as_deref(),
        Some("23514"),
        "la source sans son depute est rejetee par le CHECK"
    );
}

// [RM CANDIDATS/RM-02]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn refuses_a_source_that_is_not_https() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    insert_actor(&pool, DEPUTY_UID).await;
    insert_mandate(&pool, "PM-TEST-LINK-17", DEPUTY_UID, 17).await;
    let url = format!("http://candidate-deputy-link.test/deputes/{DEPUTY_UID}");

    let result = insert_candidate_with_link(
        &pool,
        CHECK_CANDIDATE_ID,
        Some(DEPUTY_UID),
        Some(&url),
        Some(SOURCE_LABEL),
    )
    .await;
    remove_fixture(&pool).await;

    assert_eq!(
        sqlstate(result.unwrap_err()).as_deref(),
        Some("23514"),
        "une source qui n'est pas https est rejetee par le CHECK"
    );
}

// [RM CANDIDATS/RM-02]
// [RM CANDIDATS/RM-06]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn refuses_a_blank_source_label() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    insert_actor(&pool, DEPUTY_UID).await;
    insert_mandate(&pool, "PM-TEST-LINK-17", DEPUTY_UID, 17).await;
    let url = source_url(DEPUTY_UID);

    let result = insert_candidate_with_link(
        &pool,
        CHECK_CANDIDATE_ID,
        Some(DEPUTY_UID),
        Some(&url),
        Some("   "),
    )
    .await;
    remove_fixture(&pool).await;

    assert_eq!(
        sqlstate(result.unwrap_err()).as_deref(),
        Some("23514"),
        "un libelle de source vide est rejete par le CHECK"
    );
}

// [RM CANDIDATS/RM-03]
// [RM CANDIDATS/RM-04]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn refuses_a_link_when_the_deputy_has_no_17e_mandate() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    insert_actor(&pool, SIXTEENTH_DEPUTY_UID).await;
    insert_mandate(&pool, "PM-TEST-LINK-16", SIXTEENTH_DEPUTY_UID, 16).await;
    let url = source_url(SIXTEENTH_DEPUTY_UID);

    let insert = insert_candidate_with_link(
        &pool,
        NO_MANDATE_CANDIDATE_ID,
        Some(SIXTEENTH_DEPUTY_UID),
        Some(&url),
        Some(SOURCE_LABEL),
    )
    .await;
    insert_candidate(&pool, NO_MANDATE_CANDIDATE_ID).await;
    let update = set_link(
        &pool,
        NO_MANDATE_CANDIDATE_ID,
        SIXTEENTH_DEPUTY_UID,
        &url,
        SOURCE_LABEL,
    )
    .await;
    let link = deputy_link_of(&pool, NO_MANDATE_CANDIDATE_ID).await;
    remove_fixture(&pool).await;

    assert_eq!(
        sqlstate(insert.unwrap_err()).as_deref(),
        Some("P0001"),
        "l'insertion d'un lien vers un acteur sans mandat de 17e est rejetee par le declencheur"
    );
    assert_eq!(
        sqlstate(update.unwrap_err()).as_deref(),
        Some("P0001"),
        "la mise a jour d'un lien vers un acteur sans mandat de 17e est rejetee par le declencheur"
    );
    assert_eq!(link, None);
}

// [RM CANDIDATS/RM-03]
#[tokio::test]
#[ignore = "requires DATABASE_URL pointing at a disposable Postgres"]
async fn refuses_a_link_when_the_deputy_is_unknown_to_the_actor_registry() {
    let pool = connect().await;
    remove_fixture(&pool).await;
    let url = source_url(UNKNOWN_DEPUTY_UID);

    let insert = insert_candidate_with_link(
        &pool,
        UNKNOWN_DEPUTY_CANDIDATE_ID,
        Some(UNKNOWN_DEPUTY_UID),
        Some(&url),
        Some(SOURCE_LABEL),
    )
    .await;
    insert_candidate(&pool, UNKNOWN_DEPUTY_CANDIDATE_ID).await;
    let update = set_link(
        &pool,
        UNKNOWN_DEPUTY_CANDIDATE_ID,
        UNKNOWN_DEPUTY_UID,
        &url,
        SOURCE_LABEL,
    )
    .await;
    let link = deputy_link_of(&pool, UNKNOWN_DEPUTY_CANDIDATE_ID).await;
    remove_fixture(&pool).await;

    assert_eq!(
        sqlstate(insert.unwrap_err()).as_deref(),
        Some("P0001"),
        "l'insertion d'un lien vers un acteur inconnu est rejetee par le declencheur"
    );
    assert_eq!(
        sqlstate(update.unwrap_err()).as_deref(),
        Some("P0001"),
        "la mise a jour d'un lien vers un acteur inconnu est rejetee par le declencheur"
    );
    assert_eq!(link, None);
}
