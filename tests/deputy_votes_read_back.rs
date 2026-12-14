//! Les votes d'un député et son registre de participation se relisent depuis
//! Postgres (`DeputyVoteRepository`).
//!
//! Seul un vrai Postgres met à l'épreuve les jointures, le tri sur le numéro de
//! scrutin en entier et les deux décomptes. La CI n'en a pas, d'où `#[ignore]`.
//! Les migrations sont jouées sur la base visée, qui doit donc être jetable :
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test deputy_votes_read_back -- --ignored
//! ```
//!
//! Chaque test pose ses scrutins en 2095 sous un préfixe propre : les tests
//! tournent en parallèle et d'autres suites posent aussi des scrutins en 2095.

use chrono::NaiveDate;
use quivotequoi::application::ports::deputy_vote_repository::{
    DeputyVoteQuery, DeputyVoteRepository, VoteCorrectionView,
};
use quivotequoi::domain::actor::{ActorUid, GroupUid};
use quivotequoi::domain::deputy::PublishedGroup;
use quivotequoi::domain::deputy_participation::LedgerEntry;
use quivotequoi::domain::scrutin::{NonVotingCause, VotePosition};
use quivotequoi::domain::theme::FamilyCode;
use quivotequoi::infrastructure::persistence::pg_deputy_vote_repository::PgDeputyVoteRepository;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const LEGISLATURE: u16 = 98;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn actor_uid(prefix: &str) -> ActorUid {
    ActorUid::new(format!("{prefix}-D")).unwrap()
}

fn group_uid(raw: &str) -> GroupUid {
    GroupUid::new(raw.to_string()).unwrap()
}

fn query(family: Option<FamilyCode>, position: Option<VotePosition>) -> DeputyVoteQuery {
    DeputyVoteQuery::new(LEGISLATURE, 1, 50, family, position)
}

async fn pool(prefix: &str) -> PgPool {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL required");
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    remove_fixture(&pool, prefix).await;
    pool
}

async fn remove_fixture(pool: &PgPool, prefix: &str) {
    let like = format!("{prefix}%");
    for statement in [
        "DELETE FROM scrutins WHERE uid LIKE $1",
        "DELETE FROM debated_texts WHERE text_key LIKE $1",
        "DELETE FROM theme_assignments WHERE subject_id LIKE $1",
        "DELETE FROM actors WHERE uid LIKE $1",
        "DELETE FROM parliamentary_groups WHERE uid LIKE $1",
    ] {
        sqlx::query(statement)
            .bind(&like)
            .execute(pool)
            .await
            .unwrap();
    }
}

async fn insert_actor(pool: &PgPool, uid: &str) {
    sqlx::query(
        "INSERT INTO actors (uid, first_name, last_name, role) VALUES ($1, 'Camille', 'Testeur', 'deputy')",
    )
    .bind(uid)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_group(pool: &PgPool, uid: &str, label: &str) {
    sqlx::query(
        "INSERT INTO parliamentary_groups (uid, legislature, label, abbrev) VALUES ($1, $2, $3, 'TST')",
    )
    .bind(uid)
    .bind(LEGISLATURE as i16)
    .bind(label)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_membership(pool: &PgPool, source_uid: &str, actor: &str, group: &str) {
    sqlx::query(
        "INSERT INTO group_memberships (source_uid, actor_uid, group_uid, legislature, start_date, quality)
         VALUES ($1, $2, $3, $4, $5, 'Membre')",
    )
    .bind(source_uid)
    .bind(actor)
    .bind(group)
    .bind(LEGISLATURE as i16)
    .bind(date(2095, 1, 1))
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_scrutin(pool: &PgPool, uid: &str, number: &str, day: NaiveDate) {
    sqlx::query(
        "INSERT INTO scrutins
            (uid, number, legislature, scrutin_date, ballot_type_code, ballot_type_label,
             outcome_code, outcome_label, subject, voters, expressed, required,
             announcement, votes_for, votes_against, abstentions, not_voting,
             voluntary_not_voting)
         VALUES ($1, $2, $3, $4, 'SPO', 'Scrutin public ordinaire', 'adopté', 'L''Assemblée a adopté',
                 'objet de test', 10, 10, 6, 'Adopté', 6, 4, 0, 0, 0)",
    )
    .bind(uid)
    .bind(number)
    .bind(LEGISLATURE as i16)
    .bind(day)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_vote(
    pool: &PgPool,
    scrutin: &str,
    actor: &str,
    group: Option<&str>,
    position: &str,
    cause: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO scrutin_votes (scrutin_uid, actor_uid, group_uid, position, cause_code, by_delegation)
         VALUES ($1, $2, $3, $4, $5, false)",
    )
    .bind(scrutin)
    .bind(actor)
    .bind(group)
    .bind(position)
    .bind(cause)
    .execute(pool)
    .await
    .unwrap();
}

async fn link_theme(pool: &PgPool, scrutin: &str, text_key: &str, family: &str) {
    sqlx::query("INSERT INTO debated_texts (text_key, label) VALUES ($1, 'texte de test')")
        .bind(text_key)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO scrutin_debated_texts (scrutin_uid, text_key) VALUES ($1, $2)")
        .bind(scrutin)
        .bind(text_key)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO theme_assignments (subject_kind, subject_id, family_code, opened_on, author)
         VALUES ('text', $1, $2, $3, 'test')",
    )
    .bind(text_key)
    .bind(family)
    .bind(date(2095, 1, 1))
    .execute(pool)
    .await
    .unwrap();
}

fn uids(page: &quivotequoi::application::ports::deputy_vote_repository::DeputyVotePage) -> Vec<&str> {
    page.items.iter().map(|v| v.scrutin_uid.as_str()).collect()
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_votes_from_the_most_recent_with_the_group_published_in_each_scrutin() {
    const P: &str = "DVRA";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    insert_actor(&pool, &deputy).await;
    insert_group(&pool, "DVRA-G1", "Groupe un").await;
    insert_group(&pool, "DVRA-G2", "Groupe deux").await;
    // Le groupe d'aujourd'hui n'est pas celui du scrutin (RM-04).
    insert_membership(&pool, "DVRA-M1", &deputy, "DVRA-G2").await;
    insert_scrutin(&pool, "DVRA-S1", "1", date(2095, 6, 1)).await;
    insert_scrutin(&pool, "DVRA-S2", "2", date(2095, 6, 3)).await;
    insert_scrutin(&pool, "DVRA-S3", "3", date(2095, 6, 2)).await;
    insert_vote(&pool, "DVRA-S1", &deputy, Some("DVRA-G1"), "for", None).await;
    insert_vote(&pool, "DVRA-S2", &deputy, Some("DVRA-G1"), "against", None).await;
    insert_vote(&pool, "DVRA-S3", &deputy, Some("DVRA-G2"), "abstention", None).await;
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(&actor_uid(P), &query(None, None))
        .await
        .unwrap();

    assert_eq!(uids(&page), ["DVRA-S2", "DVRA-S3", "DVRA-S1"]);
    assert_eq!(page.total, 3);
    assert_eq!(page.without_theme, None);
    assert_eq!(
        page.items[0].group,
        PublishedGroup::Known {
            uid: group_uid("DVRA-G1"),
            label: Some("Groupe un".to_string())
        }
    );
    assert_eq!(
        page.items[1].group,
        PublishedGroup::Known {
            uid: group_uid("DVRA-G2"),
            label: Some("Groupe deux".to_string())
        }
    );
    assert_eq!(page.items[0].position, VotePosition::Against);
    assert_eq!(page.items[0].date, date(2095, 6, 3));
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_group_unpublished_when_the_scrutin_gives_no_group_even_with_a_dated_membership() {
    const P: &str = "DVRB";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    insert_actor(&pool, &deputy).await;
    insert_group(&pool, "DVRB-G1", "Groupe un").await;
    insert_membership(&pool, "DVRB-M1", &deputy, "DVRB-G1").await;
    insert_scrutin(&pool, "DVRB-S1", "1", date(2095, 6, 1)).await;
    insert_vote(&pool, "DVRB-S1", &deputy, None, "for", None).await;
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(&actor_uid(P), &query(None, None))
        .await
        .unwrap();

    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].group, PublishedGroup::Unpublished);
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_a_known_group_without_label_when_the_group_registry_lacks_it() {
    const P: &str = "DVRC";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    insert_scrutin(&pool, "DVRC-S1", "1", date(2095, 6, 1)).await;
    insert_vote(&pool, "DVRC-S1", &deputy, Some("DVRC-GHOST"), "for", None).await;
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(&actor_uid(P), &query(None, None))
        .await
        .unwrap();

    assert_eq!(page.items.len(), 1);
    assert_eq!(
        page.items[0].group,
        PublishedGroup::Known {
            uid: group_uid("DVRC-GHOST"),
            label: None
        }
    );
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_a_not_voting_entry_with_its_published_cause() {
    const P: &str = "DVRD";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    insert_scrutin(&pool, "DVRD-S1", "1", date(2095, 6, 1)).await;
    insert_vote(&pool, "DVRD-S1", &deputy, None, "not_voting", Some("MG")).await;
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(&actor_uid(P), &query(None, None))
        .await
        .unwrap();

    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].position, VotePosition::NotVoting);
    assert_eq!(
        page.items[0].cause,
        Some(NonVotingCause::new("MG".to_string()).unwrap())
    );
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_the_correction_beside_the_vote_without_changing_its_position() {
    const P: &str = "DVRE";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    insert_scrutin(&pool, "DVRE-S1", "1", date(2095, 6, 1)).await;
    insert_scrutin(&pool, "DVRE-S2", "2", date(2095, 5, 1)).await;
    insert_vote(&pool, "DVRE-S1", &deputy, None, "for", None).await;
    insert_vote(&pool, "DVRE-S2", &deputy, None, "for", None).await;
    sqlx::query(
        "INSERT INTO scrutin_vote_corrections (scrutin_uid, actor_uid, claimed_position, malfunction)
         VALUES ('DVRE-S1', $1, 'against', true)",
    )
    .bind(&deputy)
    .execute(&pool)
    .await
    .unwrap();
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(&actor_uid(P), &query(None, None))
        .await
        .unwrap();

    assert_eq!(uids(&page), ["DVRE-S1", "DVRE-S2"]);
    assert_eq!(page.items[0].position, VotePosition::For);
    assert_eq!(
        page.items[0].correction,
        Some(VoteCorrectionView {
            claimed_position: VotePosition::Against,
            malfunction: true
        })
    );
    assert_eq!(page.items[1].correction, None);
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn keeps_only_votes_on_texts_of_the_theme_and_counts_those_without_theme() {
    const P: &str = "DVRF";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    for (uid, number, day) in [
        ("DVRF-S1", "1", 1),
        ("DVRF-S2", "2", 2),
        ("DVRF-S3", "3", 3),
        ("DVRF-S4", "4", 4),
    ] {
        insert_scrutin(&pool, uid, number, date(2095, 6, day)).await;
        insert_vote(&pool, uid, &deputy, None, "for", None).await;
    }
    link_theme(&pool, "DVRF-S1", "DVRF-text-1", "logement").await;
    link_theme(&pool, "DVRF-S2", "DVRF-text-2", "sante").await;
    // S3 n'a aucun texte, S4 un texte sans rattachement ouvert.
    sqlx::query("INSERT INTO debated_texts (text_key, label) VALUES ('DVRF-text-4', 'sans thème')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO scrutin_debated_texts (scrutin_uid, text_key) VALUES ('DVRF-S4', 'DVRF-text-4')")
        .execute(&pool)
        .await
        .unwrap();
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(&actor_uid(P), &query(Some(FamilyCode::Logement), None))
        .await
        .unwrap();

    assert_eq!(uids(&page), ["DVRF-S1"]);
    assert_eq!(page.total, 1);
    assert_eq!(page.without_theme, Some(2));
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn counts_votes_without_theme_under_the_position_filter() {
    const P: &str = "DVRG";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    for (uid, number, day, position) in [
        ("DVRG-S1", "1", 1, "for"),
        ("DVRG-S2", "2", 2, "for"),
        ("DVRG-S3", "3", 3, "against"),
        ("DVRG-S4", "4", 4, "for"),
    ] {
        insert_scrutin(&pool, uid, number, date(2095, 6, day)).await;
        insert_vote(&pool, uid, &deputy, None, position, None).await;
    }
    link_theme(&pool, "DVRG-S1", "DVRG-text-1", "logement").await;
    link_theme(&pool, "DVRG-S4", "DVRG-text-4", "sante").await;
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(
            &actor_uid(P),
            &query(Some(FamilyCode::Logement), Some(VotePosition::For)),
        )
        .await
        .unwrap();

    assert_eq!(uids(&page), ["DVRG-S1"]);
    assert_eq!(page.total, 1);
    // S2 seul : S3 est sans thème mais « contre », S4 a un thème.
    assert_eq!(page.without_theme, Some(1));
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn orders_scrutins_of_the_same_day_by_number_as_an_integer() {
    const P: &str = "DVRH";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    for (uid, number) in [("DVRH-S1", "9"), ("DVRH-S2", "10"), ("DVRH-S3", "100")] {
        insert_scrutin(&pool, uid, number, date(2095, 6, 1)).await;
        insert_vote(&pool, uid, &deputy, None, "for", None).await;
    }
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let page = repository
        .votes_of(&actor_uid(P), &query(None, None))
        .await
        .unwrap();

    assert_eq!(uids(&page), ["DVRH-S3", "DVRH-S2", "DVRH-S1"]);
    remove_fixture(&pool, P).await;
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_one_ledger_entry_per_scrutin_of_the_legislature() {
    const P: &str = "DVRI";
    let pool = pool(P).await;
    let deputy = format!("{P}-D");
    // Dates propres à ce test : le registre lit toute la législature, et
    // d'autres suites y posent aussi des scrutins. Seules les entrées du
    // préfixe sont comparées.
    insert_scrutin(&pool, "DVRI-S1", "1", date(2095, 3, 10)).await;
    insert_scrutin(&pool, "DVRI-S2", "2", date(2095, 3, 11)).await;
    insert_scrutin(&pool, "DVRI-S3", "3", date(2095, 3, 12)).await;
    insert_scrutin(&pool, "DVRI-S4", "4", date(2095, 3, 13)).await;
    insert_vote(&pool, "DVRI-S1", &deputy, None, "for", None).await;
    insert_vote(&pool, "DVRI-S2", &deputy, None, "not_voting", Some("MG")).await;
    // S3 : le député n'est pas au décompte. S4 : un autre député seulement.
    insert_vote(&pool, "DVRI-S4", "DVRI-OTHER", None, "against", None).await;
    let repository = PgDeputyVoteRepository::new(pool.clone());

    let ledger = repository
        .participation_ledger(&actor_uid(P), LEGISLATURE)
        .await
        .unwrap();

    let mut mine: Vec<LedgerEntry> = ledger
        .into_iter()
        .filter(|e| e.date >= date(2095, 3, 10) && e.date <= date(2095, 3, 13))
        .collect();
    mine.sort_by_key(|e| e.date);
    assert_eq!(
        mine,
        vec![
            LedgerEntry {
                date: date(2095, 3, 10),
                position: Some(VotePosition::For),
                cause: None
            },
            LedgerEntry {
                date: date(2095, 3, 11),
                position: Some(VotePosition::NotVoting),
                cause: Some(NonVotingCause::new("MG".to_string()).unwrap())
            },
            LedgerEntry {
                date: date(2095, 3, 12),
                position: None,
                cause: None
            },
            LedgerEntry {
                date: date(2095, 3, 13),
                position: None,
                cause: None
            },
        ]
    );
    remove_fixture(&pool, P).await;
}
