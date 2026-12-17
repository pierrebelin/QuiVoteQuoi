//! Mandats, fonctions et professions écrits avec le référentiel se relisent
//! depuis Postgres en parcours de député (`DeputyProfileRepository`).
//!
//! Seul un vrai Postgres met à l'épreuve l'écriture `UNNEST`, la suppression
//! des lignes absentes de l'instantané et le décodage des colonnes. La CI n'en
//! a pas, d'où `#[ignore]`. Les migrations sont jouées sur la base visée, qui
//! doit donc être jetable :
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test deputy_records_read_back -- --ignored --test-threads=1
//! ```

use chrono::NaiveDate;
use quivotequoi::application::ports::actor_repository::ActorRepository;
use quivotequoi::application::ports::deputy_profile_repository::DeputyProfileRepository;
use quivotequoi::domain::actor::{
    Actor, ActorRegistry, ActorRole, ActorUid, GroupMembership, GroupUid, MembershipPeriod,
    MembershipQuality, ParliamentaryGroup,
};
use quivotequoi::domain::deputy::{
    Body, BodyUid, Constituency, DeputyFunction, DeputyMandate, DeputyProfession, MandateUid,
    NewDeputyMandate, Profession, Substitute,
};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const LEGISLATURE: u16 = 17;
const DEPUTY: &str = "PA990001";
const SUBSTITUTE: &str = "PA990002";
const UNKNOWN_SUBSTITUTE: &str = "PA990003";
const MINISTER: &str = "PA990004";
const GROUP: &str = "PO990001";

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn uid(raw: &str) -> ActorUid {
    ActorUid::new(raw.to_string()).unwrap()
}

fn actor(raw: &str, first: &str, last: &str, role: ActorRole) -> Actor {
    Actor::new(uid(raw), None, first.to_string(), last.to_string(), role).unwrap()
}

fn mandate(
    raw: &str,
    actor_uid: &str,
    legislature: u16,
    took_office: Option<NaiveDate>,
    ended: Option<NaiveDate>,
    end_cause: Option<&str>,
    substitute: Option<&str>,
) -> DeputyMandate {
    DeputyMandate::new(NewDeputyMandate {
        uid: MandateUid::new(raw.to_string()).unwrap(),
        actor_uid: uid(actor_uid),
        legislature,
        constituency: Some(Constituency::new(
            "75".to_string(),
            Some("Paris".to_string()),
            Some(3),
        )),
        took_office,
        ended,
        entry_cause: Some("Élection générale".to_string()),
        end_cause: end_cause.map(str::to_string),
        resumed_mandate: None,
        substitute: substitute.map(|s| Substitute::new(uid(s), Some(date(2024, 8, 1)), None)),
    })
}

fn function(raw: &str, body_uid: &str, body_label: &str, label: &str) -> DeputyFunction {
    DeputyFunction::new(
        raw.to_string(),
        uid(DEPUTY),
        Body::new(
            BodyUid::new(body_uid.to_string()).unwrap(),
            "COMPER".to_string(),
            body_label.to_string(),
        ),
        MembershipQuality::new("Membre".to_string()).unwrap(),
        label.to_string(),
        MembershipPeriod::new(date(2024, 7, 18), None).unwrap(),
    )
}

fn president_membership() -> GroupMembership {
    GroupMembership::new(
        "PM990900".to_string(),
        uid(DEPUTY),
        GroupUid::new(GROUP.to_string()).unwrap(),
        LEGISLATURE,
        MembershipPeriod::new(date(2025, 1, 10), Some(date(2025, 12, 31))).unwrap(),
        MembershipQuality::new("Président".to_string()).unwrap(),
    )
}

fn base_registry() -> ActorRegistry {
    ActorRegistry {
        actors: vec![
            actor(DEPUTY, "Camille", "Testeur", ActorRole::Deputy),
            actor(SUBSTITUTE, "Sam", "Suppléant", ActorRole::Deputy),
            actor(MINISTER, "Max", "Ministre", ActorRole::Minister),
        ],
        groups: vec![ParliamentaryGroup::new(
            GroupUid::new(GROUP.to_string()).unwrap(),
            LEGISLATURE,
            "Groupe de test".to_string(),
            "TEST".to_string(),
            None,
            None,
            None,
        )
        .unwrap()],
        memberships: vec![president_membership()],
        mandates: vec![mandate(
            "PM990001",
            DEPUTY,
            LEGISLATURE,
            Some(date(2024, 7, 8)),
            None,
            None,
            Some(SUBSTITUTE),
        )],
        functions: vec![function("PM990101", "PO990101", "Commission test", "Membre")],
        professions: vec![DeputyProfession {
            actor_uid: uid(DEPUTY),
            profession: Profession::new(
                Some("Avocate".to_string()),
                Some("Professions libérales".to_string()),
                Some("Cadres".to_string()),
            ),
        }],
        governments: vec![],
        offices: vec![],
        members: vec![],
    }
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
    pool
}

async fn remove_fixture(pool: &PgPool) {
    sqlx::query("DELETE FROM actors WHERE uid = ANY($1)")
        .bind(vec![DEPUTY, SUBSTITUTE, UNKNOWN_SUBSTITUTE, MINISTER])
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM parliamentary_groups WHERE uid = $1")
        .bind(GROUP)
        .execute(pool)
        .await
        .unwrap();
}

async fn count(pool: &PgPool, table: &str, actor_uid: &str) -> i64 {
    sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM {table} WHERE actor_uid = $1"
    ))
    .bind(actor_uid)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_the_mandates_functions_and_profession_saved_with_the_registry() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    repo.save_registry(&base_registry()).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let profile = profile.expect("profile");
    assert_eq!(profile.actor().last_name(), "Testeur");
    assert_eq!(profile.mandates().len(), 1);
    let m = &profile.mandates()[0];
    assert_eq!(m.uid().as_str(), "PM990001");
    assert_eq!(m.took_office(), Some(date(2024, 7, 8)));
    assert!(m.is_ongoing());
    let c = m.constituency().unwrap();
    assert_eq!(c.department_code(), "75");
    assert_eq!(c.department_name(), Some("Paris"));
    assert_eq!(c.number(), Some(3));
    assert_eq!(profile.functions().len(), 1);
    assert_eq!(profile.functions()[0].body().label(), "Commission test");
    assert_eq!(profile.functions()[0].label(), "Membre");
    let p = profile.profession().unwrap();
    assert_eq!(p.label(), Some("Avocate"));
    assert_eq!(p.category(), Some("Professions libérales"));
    assert_eq!(p.family(), Some("Cadres"));
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn keeps_a_closed_mandate_with_its_published_end_cause() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.mandates.push(mandate(
        "PM990000",
        DEPUTY,
        16,
        Some(date(2022, 6, 22)),
        Some(date(2024, 6, 9)),
        Some("Dissolution"),
        None,
    ));
    repo.save_registry(&registry).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let profile = profile.expect("profile");
    let uids: Vec<&str> = profile.mandates().iter().map(|m| m.uid().as_str()).collect();
    assert_eq!(uids, vec!["PM990001", "PM990000"]);
    let closed = &profile.mandates()[1];
    assert_eq!(closed.ended(), Some(date(2024, 6, 9)));
    assert_eq!(closed.end_cause(), Some("Dissolution"));
    assert!(!closed.is_ongoing());
    assert_eq!(profile.mandates()[0].end_cause(), None);
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn names_the_substitute_only_when_the_registry_knows_them() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.mandates.push(mandate(
        "PM990002",
        DEPUTY,
        LEGISLATURE,
        Some(date(2023, 1, 1)),
        Some(date(2024, 1, 1)),
        None,
        Some(UNKNOWN_SUBSTITUTE),
    ));
    repo.save_registry(&registry).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let profile = profile.expect("profile");
    assert_eq!(
        profile.substitute_name(&uid(SUBSTITUTE)),
        Some("Sam Suppléant")
    );
    assert_eq!(profile.substitute_name(&uid(UNKNOWN_SUBSTITUTE)), None);
    let kept = profile
        .mandates()
        .iter()
        .find(|m| m.uid().as_str() == "PM990002")
        .unwrap();
    assert_eq!(kept.substitute().unwrap().actor_uid(), &uid(UNKNOWN_SUBSTITUTE));
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_group_presidency_from_group_memberships() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.memberships.push(GroupMembership::new(
        "PM990901".to_string(),
        uid(DEPUTY),
        GroupUid::new(GROUP.to_string()).unwrap(),
        LEGISLATURE,
        MembershipPeriod::new(date(2024, 7, 18), None).unwrap(),
        MembershipQuality::new("Membre".to_string()).unwrap(),
    ));
    repo.save_registry(&registry).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let profile = profile.expect("profile");
    assert_eq!(profile.group_presidencies().len(), 1);
    let presidency = &profile.group_presidencies()[0];
    assert_eq!(presidency.group_uid.as_str(), GROUP);
    assert_eq!(presidency.group_label, "Groupe de test");
    assert_eq!(presidency.period.start(), date(2025, 1, 10));
    assert_eq!(presidency.period.end(), Some(date(2025, 12, 31)));
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn finds_no_profile_for_an_actor_without_a_current_mandate() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.mandates.push(mandate(
        "PM990003",
        MINISTER,
        16,
        Some(date(2022, 6, 22)),
        Some(date(2024, 6, 9)),
        None,
        None,
    ));
    repo.save_registry(&registry).await.unwrap();

    let minister = repo.load_profile(&uid(MINISTER), LEGISLATURE).await.unwrap();
    let unknown = repo.load_profile(&uid("PA990999"), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    assert!(minister.is_none());
    assert!(unknown.is_none());
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn removes_a_mandate_no_longer_published() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.mandates.push(mandate(
        "PM990004",
        DEPUTY,
        LEGISLATURE,
        Some(date(2020, 1, 1)),
        Some(date(2021, 1, 1)),
        None,
        None,
    ));
    registry.functions.push(function(
        "PM990102",
        "PO990102",
        "Délégation test",
        "Vice-président",
    ));
    repo.save_registry(&registry).await.unwrap();
    assert_eq!(count(&pool, "deputy_mandates", DEPUTY).await, 2);
    assert_eq!(count(&pool, "deputy_functions", DEPUTY).await, 2);

    registry.mandates.retain(|m| m.uid().as_str() != "PM990004");
    registry.functions.retain(|f| f.source_uid() != "PM990102");
    registry.professions.clear();
    repo.save_registry(&registry).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    let professions = count(&pool, "deputy_professions", DEPUTY).await;
    remove_fixture(&pool).await;

    let profile = profile.expect("profile");
    let uids: Vec<&str> = profile.mandates().iter().map(|m| m.uid().as_str()).collect();
    assert_eq!(uids, vec!["PM990001"]);
    assert_eq!(profile.functions().len(), 1);
    assert_eq!(professions, 0);
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn saving_the_same_registry_twice_keeps_one_row_per_published_id() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let registry = base_registry();
    repo.save_registry(&registry).await.unwrap();
    repo.save_registry(&registry).await.unwrap();

    let mandates = count(&pool, "deputy_mandates", DEPUTY).await;
    let functions = count(&pool, "deputy_functions", DEPUTY).await;
    let professions = count(&pool, "deputy_professions", DEPUTY).await;
    remove_fixture(&pool).await;

    assert_eq!((mandates, functions, professions), (1, 1, 1));
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_an_unpublished_profession_as_absent() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.professions.clear();
    repo.save_registry(&registry).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    assert!(profile.expect("profile").profession().is_none());
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn keeps_the_age_bureau_apart_from_the_bureau() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.functions = vec![
        function("PM990111", "PO990111", "Bureau de l'Assemblée nationale", "Secrétaire"),
        function("PM990112", "PO990112", "Bureau d'âge", "Secrétaire"),
    ];
    repo.save_registry(&registry).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let profile = profile.expect("profile");
    let mut bodies: Vec<(&str, &str)> = profile
        .functions()
        .iter()
        .map(|f| (f.body().uid().as_str(), f.body().label()))
        .collect();
    bodies.sort();
    assert_eq!(
        bodies,
        vec![
            ("PO990111", "Bureau de l'Assemblée nationale"),
            ("PO990112", "Bureau d'âge"),
        ]
    );
}

fn roster_uids(roster: &quivotequoi::domain::deputy_roster::DeputyRoster) -> Vec<String> {
    roster
        .entries()
        .iter()
        .map(|e| e.actor().uid().as_str().to_string())
        .collect()
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn lists_every_deputy_of_the_legislature_including_ended_mandates() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.mandates.push(mandate(
        "PM990005",
        SUBSTITUTE,
        LEGISLATURE,
        Some(date(2023, 1, 1)),
        Some(date(2024, 1, 1)),
        Some("Démission"),
        None,
    ));
    repo.save_registry(&registry).await.unwrap();

    let roster = repo.list_deputies(LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let uids = roster_uids(&roster);
    assert!(uids.contains(&DEPUTY.to_string()));
    assert!(uids.contains(&SUBSTITUTE.to_string()));
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn leaves_out_of_the_list_an_actor_with_mandates_of_older_legislatures_only() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.mandates.push(mandate(
        "PM990006",
        MINISTER,
        16,
        Some(date(2022, 6, 22)),
        Some(date(2024, 6, 9)),
        None,
        None,
    ));
    repo.save_registry(&registry).await.unwrap();

    let roster = repo.list_deputies(LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let uids = roster_uids(&roster);
    assert!(uids.contains(&DEPUTY.to_string()));
    assert!(!uids.contains(&MINISTER.to_string()));
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_dated_group_memberships_including_closed_ones_on_the_profile() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.memberships.push(GroupMembership::new(
        "PM990902".to_string(),
        uid(DEPUTY),
        GroupUid::new(GROUP.to_string()).unwrap(),
        LEGISLATURE,
        MembershipPeriod::new(date(2022, 6, 22), Some(date(2024, 6, 9))).unwrap(),
        MembershipQuality::new("Membre".to_string()).unwrap(),
    ));
    repo.save_registry(&registry).await.unwrap();

    let profile = repo.load_profile(&uid(DEPUTY), LEGISLATURE).await.unwrap();
    remove_fixture(&pool).await;

    let profile = profile.expect("profile");
    let periods: Vec<(NaiveDate, Option<NaiveDate>)> = profile
        .group_memberships()
        .iter()
        .map(|m| (m.period.start(), m.period.end()))
        .collect();
    assert_eq!(
        periods,
        vec![
            (date(2025, 1, 10), Some(date(2025, 12, 31))),
            (date(2022, 6, 22), Some(date(2024, 6, 9))),
        ]
    );
    assert_eq!(profile.group_memberships()[1].group_uid.as_str(), GROUP);
    assert_eq!(profile.group_memberships()[1].group_label, "Groupe de test");
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn removes_a_group_membership_the_source_replaced_under_another_uid() {
    let pool = pool().await;
    let repo = quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(pool.clone());
    let mut registry = base_registry();
    registry.memberships.push(GroupMembership::new(
        "PM990901".to_string(),
        uid(DEPUTY),
        GroupUid::new(GROUP.to_string()).unwrap(),
        LEGISLATURE,
        MembershipPeriod::new(date(2026, 1, 1), None).unwrap(),
        MembershipQuality::new("Membre".to_string()).unwrap(),
    ));
    repo.save_registry(&registry).await.unwrap();
    assert_eq!(count(&pool, "group_memberships", DEPUTY).await, 2);

    registry.memberships.retain(|m| m.source_uid() != "PM990901");
    registry.memberships.push(GroupMembership::new(
        "PM990902".to_string(),
        uid(DEPUTY),
        GroupUid::new(GROUP.to_string()).unwrap(),
        LEGISLATURE,
        MembershipPeriod::new(date(2026, 1, 1), Some(date(2026, 6, 30))).unwrap(),
        MembershipQuality::new("Membre".to_string()).unwrap(),
    ));
    repo.save_registry(&registry).await.unwrap();

    let open: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM group_memberships WHERE actor_uid = $1 AND end_date IS NULL",
    )
    .bind(DEPUTY)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(open, 0);
    assert_eq!(count(&pool, "group_memberships", DEPUTY).await, 2);
    remove_fixture(&pool).await;
}
