//! L'instantané des déclarations d'intérêts écrit en base se relit à
//! l'identique et remplace le précédent (`InterestDeclarationRepository`).
//!
//! Seul un vrai Postgres met à l'épreuve la transaction, le document JSONB et
//! les clés. La CI n'en a pas, d'où `#[ignore]`. Les migrations sont jouées sur
//! la base visée et l'instantané y est remplacé : elle doit être jetable.
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test interest_declarations_read_back -- --ignored --test-threads=1
//! ```

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use quivotequoi::application::ports::actor_repository::ActorRepository;
use quivotequoi::application::ports::interest_declaration_repository::InterestDeclarationRepository;
use quivotequoi::domain::actor::{Actor, ActorRegistry, ActorRole, ActorUid};
use quivotequoi::domain::declaration_listing::{DeclarantCapacity, DeclarationKind, DocumentName};
use quivotequoi::domain::interest_declaration::{
    DeclarantRecord, DeclarationState, DeclaredEntry, DeclaredSection, Holding,
    InterestDeclaration, Remuneration, SectionContent, SectionKind, StoredDeclaration,
    YearlyAmount,
};
use quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository;
use quivotequoi::infrastructure::persistence::pg_interest_declaration_repository::PgInterestDeclarationRepository;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const DEPUTY: &str = "PA995001";
const MINISTER: &str = "PA995002";
const OTHER: &str = "PA995003";
const UNKNOWN: &str = "PA995999";

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn read_at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 2, 8, 30, 0).unwrap()
}

fn uid(raw: &str) -> ActorUid {
    ActorUid::new(raw.to_string()).unwrap()
}

fn actor(raw: &str, last: &str, role: ActorRole) -> Actor {
    Actor::new(uid(raw), None, "Camille".to_string(), last.to_string(), role).unwrap()
}

fn text(value: &str) -> Option<String> {
    Some(value.to_string())
}

/// Chaque champ d'une rubrique, et chacun des trois contenus possibles.
fn sections() -> Vec<DeclaredSection> {
    let full = DeclaredEntry {
        title: text("Gérante"),
        detail: text("SARL Les Trois Chênes"),
        comment: text("[Données non publiées]"),
        start: text("03/2019"),
        end: text("06/2024"),
        kept: Some(false),
        remuneration: Some(Remuneration {
            basis: text("Net"),
            years: vec![
                YearlyAmount {
                    year: "2023".to_string(),
                    amount: "42 000".to_string(),
                },
                YearlyAmount {
                    year: "2024".to_string(),
                    amount: "0".to_string(),
                },
            ],
        }),
        holding: Some(Holding {
            valuation: text("12 500,50"),
            income: text("néant"),
            capital_share: text("33 %"),
            shares: text("125"),
            consulting: text("Non"),
            consulting_body: text("Cabinet des Tilleuls"),
        }),
    };
    vec![
        DeclaredSection {
            kind: SectionKind::ProfessionalActivities,
            content: SectionContent::Entries(vec![full, DeclaredEntry::default()]),
        },
        DeclaredSection {
            kind: SectionKind::ConsultingActivities,
            content: SectionContent::DeclaredNothing,
        },
        DeclaredSection {
            kind: SectionKind::Observations,
            content: SectionContent::LeftBlank,
        },
    ]
}

fn published(
    actor_uid: &str,
    capacity: DeclarantCapacity,
    document: &str,
    pending_since: Option<NaiveDate>,
) -> DeclarantRecord {
    DeclarantRecord {
        actor_uid: uid(actor_uid),
        capacity,
        state: DeclarationState::Published {
            declaration: InterestDeclaration::restore(StoredDeclaration {
                document: DocumentName::parse(document),
                kind: DeclarationKind::Amended,
                deposited_on: Some(date(2025, 1, 14)),
                published_on: Some(date(2025, 2, 3)),
                page_path: "/pages_nominatives/testeur-camille".to_string(),
                read_at: read_at(),
                sections: sections(),
            }),
            pending_since,
        },
    }
}

fn record(actor_uid: &str, state: DeclarationState) -> DeclarantRecord {
    DeclarantRecord {
        actor_uid: uid(actor_uid),
        capacity: DeclarantCapacity::Deputy,
        state,
    }
}

/// L'ordre de relecture n'est pas promis par le port.
fn sorted(mut records: Vec<DeclarantRecord>) -> Vec<DeclarantRecord> {
    records.sort_by(|a, b| {
        (a.actor_uid.as_str(), a.capacity.as_str())
            .cmp(&(b.actor_uid.as_str(), b.capacity.as_str()))
    });
    records
}

async fn pool() -> PgPool {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL required");
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    remove_fixture(&pool).await;
    PgActorRepository::new(pool.clone())
        .save_registry(&ActorRegistry {
            actors: vec![
                actor(DEPUTY, "Testeur", ActorRole::Deputy),
                actor(MINISTER, "Ministre", ActorRole::Minister),
                actor(OTHER, "Autre", ActorRole::Deputy),
            ],
            groups: vec![],
            memberships: vec![],
            mandates: vec![],
            functions: vec![],
            professions: vec![],
            governments: vec![],
            offices: vec![],
            members: vec![],
        })
        .await
        .unwrap();
    pool
}

/// La suppression des personnes emporte leurs déclarations.
async fn remove_fixture(pool: &PgPool) {
    sqlx::query("DELETE FROM actors WHERE uid = ANY($1)")
        .bind(vec![DEPUTY, MINISTER, OTHER])
        .execute(pool)
        .await
        .unwrap();
}

// [RM HATVP/RM-05]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_a_published_declaration_with_its_sections() {
    let pool = pool().await;
    let repo = PgInterestDeclarationRepository::new(pool.clone());
    let records = vec![published(
        DEPUTY,
        DeclarantCapacity::Deputy,
        "testeur-camille-dim-1.xml",
        Some(date(2026, 1, 5)),
    )];

    repo.replace_all(&records).await.unwrap();
    let all = repo.load_all().await.unwrap();
    let one = repo.load_for(&uid(DEPUTY)).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(all, records);
    assert_eq!(one, records);
}

// [RM HATVP/RM-05]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_one_record_per_capacity_for_a_deputy_who_is_a_government_member() {
    let pool = pool().await;
    let repo = PgInterestDeclarationRepository::new(pool.clone());
    let records = vec![
        published(
            MINISTER,
            DeclarantCapacity::Deputy,
            "ministre-camille-di-depute.xml",
            None,
        ),
        published(
            MINISTER,
            DeclarantCapacity::GovernmentMember,
            "ministre-camille-di-gouvernement.xml",
            None,
        ),
    ];

    repo.replace_all(&records).await.unwrap();
    let all = repo.load_all().await.unwrap();
    let one = repo.load_for(&uid(MINISTER)).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(sorted(all), records);
    assert_eq!(sorted(one), records);
}

// [RM HATVP/RM-06]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_a_person_with_nothing_published_and_a_waiting_deposit() {
    let pool = pool().await;
    let repo = PgInterestDeclarationRepository::new(pool.clone());
    let records = vec![
        record(
            DEPUTY,
            DeclarationState::NothingPublished {
                pending_since: Some(date(2026, 1, 5)),
            },
        ),
        record(
            OTHER,
            DeclarationState::NothingPublished {
                pending_since: None,
            },
        ),
    ];

    repo.replace_all(&records).await.unwrap();
    let all = repo.load_all().await.unwrap();
    let one = repo.load_for(&uid(DEPUTY)).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(sorted(all), records);
    assert_eq!(one, records[..1]);
}

// [RM HATVP/RM-06]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_a_person_whose_declarations_are_not_carried() {
    let pool = pool().await;
    let repo = PgInterestDeclarationRepository::new(pool.clone());
    let records = vec![record(DEPUTY, DeclarationState::NotCarried)];

    repo.replace_all(&records).await.unwrap();
    let all = repo.load_all().await.unwrap();
    let one = repo.load_for(&uid(DEPUTY)).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(all, records);
    assert_eq!(one, records);
}

// [RM HATVP/RM-05]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn removes_the_content_of_a_declaration_no_longer_published() {
    let pool = pool().await;
    let repo = PgInterestDeclarationRepository::new(pool.clone());
    repo.replace_all(&[
        published(DEPUTY, DeclarantCapacity::Deputy, "testeur.xml", None),
        published(OTHER, DeclarantCapacity::Deputy, "autre.xml", None),
    ])
    .await
    .unwrap();
    let next = vec![record(
        DEPUTY,
        DeclarationState::NothingPublished {
            pending_since: None,
        },
    )];

    repo.replace_all(&next).await.unwrap();
    let all = repo.load_all().await.unwrap();
    let withdrawn = repo.load_for(&uid(OTHER)).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(all, next);
    assert_eq!(withdrawn, vec![]);
}

// [RM HATVP/RM-05]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn keeps_the_previous_snapshot_when_a_write_fails() {
    let pool = pool().await;
    let repo = PgInterestDeclarationRepository::new(pool.clone());
    let previous = vec![published(
        DEPUTY,
        DeclarantCapacity::Deputy,
        "testeur.xml",
        None,
    )];
    repo.replace_all(&previous).await.unwrap();

    // La derniere ligne vise une personne absente du referentiel.
    let outcome = repo
        .replace_all(&[
            record(OTHER, DeclarationState::NotCarried),
            record(UNKNOWN, DeclarationState::NotCarried),
        ])
        .await;
    let all = repo.load_all().await.unwrap();
    remove_fixture(&pool).await;

    assert!(outcome.is_err());
    assert_eq!(all, previous);
}

// [RM HATVP/RM-06]
#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn finds_nothing_for_an_unknown_person() {
    let pool = pool().await;
    let repo = PgInterestDeclarationRepository::new(pool.clone());
    let records = vec![record(DEPUTY, DeclarationState::NotCarried)];
    repo.replace_all(&records).await.unwrap();

    let known = repo.load_for(&uid(DEPUTY)).await.unwrap();
    let unknown = repo.load_for(&uid(UNKNOWN)).await.unwrap();
    remove_fixture(&pool).await;

    assert_eq!(known, records);
    assert_eq!(unknown, vec![]);
}
