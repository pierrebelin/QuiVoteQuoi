//! Les décrets de la migration rattachés à la composition réelle des
//! gouvernements : instantané public de l'Assemblée au 23/12/2026
//! (`fixtures/government_memberships_2026-12-23.tsv`).
//!
//! La base visée doit être jetable, les migrations y sont jouées :
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test government_decrees_read_back -- --ignored --test-threads=1
//! ```

use chrono::NaiveDate;
use quivotequoi::application::ports::actor_repository::ActorRepository;
use quivotequoi::application::ports::government_decree_repository::GovernmentDecreeRepository;
use quivotequoi::domain::government::{GovernmentHistory, GovernmentMember};
use quivotequoi::domain::government_decree::GovernmentDecree;
use quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository;
use quivotequoi::infrastructure::persistence::pg_government_decree_repository::PgGovernmentDecreeRepository;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const MEMBERSHIPS: &str = include_str!("fixtures/government_memberships_2026-12-23.tsv");
/// Dernière archive JORF lue pour produire la migration.
const LAST_ARCHIVE: &str = "JORF_20261223-095133.tar.gz";

async fn pool() -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must point to a disposable database");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    pool
}

fn day(raw: &str) -> Option<NaiveDate> {
    (!raw.is_empty()).then(|| NaiveDate::parse_from_str(raw, "%Y-%m-%d").unwrap())
}

async fn real_history(pool: &PgPool) -> GovernmentHistory {
    for line in MEMBERSHIPS.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        sqlx::query("INSERT INTO governments (uid, name, start_date, end_date) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING")
            .bind(f[0]).bind(f[1]).bind(day(f[2])).bind(day(f[3]))
            .execute(pool).await.unwrap();
        sqlx::query("INSERT INTO actors (uid, first_name, last_name, role) VALUES ($1, $2, $3, 'other') ON CONFLICT DO NOTHING")
            .bind(f[5]).bind(f[6]).bind(f[7])
            .execute(pool).await.unwrap();
        sqlx::query("INSERT INTO government_offices (uid, government_uid, label, short_label, start_date, end_date) VALUES ($1, $2, $3, $3, $4, $5) ON CONFLICT DO NOTHING")
            .bind(f[8]).bind(f[0]).bind(f[9]).bind(day(f[12])).bind(day(f[13]))
            .execute(pool).await.unwrap();
        sqlx::query("INSERT INTO government_memberships (source_uid, actor_uid, office_uid, quality, label, start_date, end_date) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT DO NOTHING")
            .bind(f[4]).bind(f[5]).bind(f[8]).bind(f[10]).bind(f[11]).bind(day(f[12])).bind(day(f[13]))
            .execute(pool).await.unwrap();
    }
    PgActorRepository::new(pool.clone()).load_government_history().await.unwrap()
}

fn members(history: &GovernmentHistory) -> Vec<(&str, &GovernmentMember)> {
    history
        .governments()
        .iter()
        .flat_map(|g| history.members_of(g.uid()).into_iter().map(move |m| (g.name(), m)))
        .collect()
}

fn last_name<'a>(history: &'a GovernmentHistory, member: &GovernmentMember) -> &'a str {
    history.actor(member.actor_uid()).unwrap().last_name()
}

fn nors(decrees: &[&GovernmentDecree]) -> Vec<String> {
    decrees.iter().map(|d| d.nor().to_string()).collect()
}

#[tokio::test]
#[ignore]
async fn every_membership_of_the_legislature_finds_its_appointment_decree() {
    let history = real_history(&pool().await).await;

    assert_eq!(members(&history).len(), 176);
    let missing: Vec<&str> = history
        .members_without_appointment_decree()
        .into_iter()
        .map(|m| last_name(&history, m))
        .collect();
    assert_eq!(missing, Vec::<&str>::new());
}

#[tokio::test]
#[ignore]
async fn every_early_departure_finds_the_decree_that_ends_it() {
    let history = real_history(&pool().await).await;

    let early: Vec<(&str, Option<&str>)> = history
        .governments()
        .iter()
        .flat_map(|g| {
            history
                .members_of(g.uid())
                .into_iter()
                .filter(|m| m.period().end().is_some() && m.period().end() != g.period().end())
        })
        .map(|m| (last_name(&history, m), history.end_decree_of(m).map(|d| d.nor())))
        .collect();

    assert_eq!(early.len(), 8);
    assert!(early.iter().all(|(_, nor)| nor.is_some()), "{early:?}");
}

#[tokio::test]
#[ignore]
async fn each_ended_government_finds_the_decree_that_accepted_its_resignation() {
    let history = real_history(&pool().await).await;

    let ended: Vec<(&str, Option<String>)> = history
        .governments()
        .iter()
        .map(|g| (g.name(), history.cessation_decree_of(g).map(|d| d.signed_on().to_string())))
        .collect();

    let on = |date: &str| Some(date.to_string());
    assert_eq!(
        ended,
        vec![
            ("LECORNU II", None),
            ("LECORNU", on("2025-10-06")),
            ("BAYROU", on("2025-09-09")),
            ("BARNIER", on("2024-12-05")),
            ("ATTAL", on("2024-07-16")),
        ]
    );
}

#[tokio::test]
#[ignore]
async fn attribution_decrees_are_linked_except_where_none_was_published() {
    let history = real_history(&pool().await).await;

    // Le gouvernement Lecornu I a démissionné avant tout décret d'attributions,
    // et un Premier ministre n'en a jamais.
    let missing: Vec<(&str, &str)> = members(&history)
        .into_iter()
        .filter(|(government, m)| *government != "LECORNU" && m.quality().as_str() != "Premier ministre")
        .filter(|(_, m)| history.attribution_decrees_of(m).is_empty())
        .map(|(government, m)| (government, last_name(&history, m)))
        .collect();

    // Double fonction que le titre du décret résume autrement que la nomination.
    assert_eq!(missing, vec![("LECORNU II", "Bregeon")]);
    assert!(members(&history)
        .into_iter()
        .filter(|(government, _)| *government == "LECORNU")
        .all(|(_, m)| history.attribution_decrees_of(m).is_empty()));
}

#[tokio::test]
#[ignore]
async fn two_successive_holders_of_an_office_keep_their_own_attribution_decrees() {
    let history = real_history(&pool().await).await;
    let of = |name: &str| {
        members(&history)
            .into_iter()
            .find(|(g, m)| *g == "LECORNU II" && last_name(&history, m) == name)
            .map(|(_, m)| history.attribution_decrees_of(m))
            .unwrap()
    };

    let (fournier, viala) = (of("Fournier"), of("Viala"));

    assert_eq!(fournier.len(), 1);
    assert_eq!(viala.len(), 1);
    assert_ne!(nors(&fournier), nors(&viala));
}

#[tokio::test]
#[ignore]
async fn the_watch_resumes_after_the_last_archive_of_the_migration() {
    let pool = pool().await;
    let repository = PgGovernmentDecreeRepository::new(pool);

    assert_eq!(repository.last_archive().await.unwrap().as_deref(), Some(LAST_ARCHIVE));

    // Rejouer la même archive ne duplique rien et n'avance pas le curseur.
    repository.save_archive(LAST_ARCHIVE, &[]).await.unwrap();
    assert_eq!(repository.last_archive().await.unwrap().as_deref(), Some(LAST_ARCHIVE));
}

#[tokio::test]
#[ignore]
async fn the_assembly_and_the_journal_agree_on_every_departure_and_appointee() {
    let history = real_history(&pool().await).await;

    let departures: Vec<&str> = history
        .members_without_end_decree()
        .into_iter()
        .map(|m| last_name(&history, m))
        .collect();
    let unknown: Vec<(&str, &str)> = history
        .appointees_without_membership()
        .into_iter()
        .map(|(decree, name)| (decree.nor(), name))
        .collect();

    assert_eq!(departures, Vec::<&str>::new());
    assert_eq!(unknown, Vec::<(&str, &str)>::new());
}

/// Garde du test precedent : sans aucun mandat, chaque nomination ressort.
#[tokio::test]
#[ignore]
async fn every_appointee_is_reported_when_the_assembly_publishes_no_membership() {
    let pool = pool().await;
    real_history(&pool).await;
    sqlx::query("DELETE FROM government_memberships").execute(&pool).await.unwrap();

    let history = PgActorRepository::new(pool.clone()).load_government_history().await.unwrap();

    // 176 mandats, et Sabrina Agresti-Roubache citee deux fois par le decret du
    // 8 fevrier 2024 (ville, puis citoyennete).
    assert_eq!(history.appointees_without_membership().len(), 177);
}
