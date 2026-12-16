//! Les dossiers, amendements et explications de vote d'un député se relisent
//! depuis Postgres (`DeputyInitiativeRepository`), du plus récent au plus ancien.
//!
//! Les migrations sont jouées sur la base visée, qui doit donc être jetable :
//!
//! ```text
//! DATABASE_URL=postgresql://... \
//!   cargo test --test deputy_initiatives_read_back -- --ignored
//! ```
//!
//! Chaque test pose ses lignes sous un préfixe propre : les tests tournent en parallèle.

use chrono::NaiveDate;
use quivotequoi::application::ports::deputy_initiative_repository::{
    AmendmentAuthorView, DeputyInitiativeRepository, ExplainedScrutin, InitiativePageRequest,
};
use quivotequoi::domain::actor::{ActorUid, GroupUid};
use quivotequoi::domain::amendment::{GroupOrigin, SignatoryRole};
use quivotequoi::domain::deputy::PublishedGroup;
use quivotequoi::domain::sitting_record::{SittingRecordUid, SpeechAnchor};
use quivotequoi::infrastructure::persistence::pg_deputy_initiative_repository::PgDeputyInitiativeRepository;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const LEGISLATURE: u16 = 97;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn actor_uid(prefix: &str) -> ActorUid {
    ActorUid::new(format!("{prefix}-D")).unwrap()
}

fn known(uid: &str, label: &str) -> PublishedGroup {
    PublishedGroup::Known {
        uid: GroupUid::new(uid.to_string()).unwrap(),
        label: Some(label.to_string()),
    }
}

fn page() -> InitiativePageRequest {
    InitiativePageRequest::new(LEGISLATURE, 1, 50)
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
        "DELETE FROM legislative_dossiers WHERE uid LIKE $1",
        "DELETE FROM amendments WHERE uid LIKE $1",
        "DELETE FROM sitting_records WHERE uid LIKE $1",
        "DELETE FROM scrutins WHERE uid LIKE $1",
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

async fn insert_actor(pool: &PgPool, uid: &str, first: &str, last: &str) {
    sqlx::query("INSERT INTO actors (uid, first_name, last_name, role) VALUES ($1, $2, $3, 'deputy')")
        .bind(uid)
        .bind(first)
        .bind(last)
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

async fn insert_dossier(pool: &PgPool, uid: &str, title: &str, deposit: Option<NaiveDate>) {
    sqlx::query(
        "INSERT INTO legislative_dossiers
            (uid, title, procedure_label, last_activity_date, last_activity_label,
             score_progress, score_magnitude, score_momentum, score_total,
             legislature, deposit_date)
         VALUES ($1, $2, 'Proposition de loi', '2096-01-01', 'Dépôt', 0, 0, 0, 0, $3, $4)",
    )
    .bind(uid)
    .bind(title)
    .bind(LEGISLATURE as i16)
    .bind(deposit)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_initiator(
    pool: &PgPool,
    dossier: &str,
    actor: &str,
    group: Option<(&str, &str)>,
    url: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO dossier_initiators
            (dossier_uid, full_name, actor_uid, group_uid, group_label, reference_date, official_url)
         VALUES ($1, 'Camille Testeur', $2, $3, $4, '2095-03-01', $5)",
    )
    .bind(dossier)
    .bind(actor)
    .bind(group.map(|g| g.0))
    .bind(group.map(|g| g.1))
    .bind(url)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_amendment(
    pool: &PgPool,
    uid: &str,
    number: &str,
    deposited_on: Option<NaiveDate>,
    author: (&str, &str, &str),
) {
    sqlx::query(
        "INSERT INTO amendments
            (uid, legislature, number, number_key, target_title, author_kind, author_actor_uid,
             author_group_uid, author_group_origin, fate_code, fate_label, deposited_on)
         VALUES ($1, $2, $3, $3, 'Article 1er', 'deputy', $4, $5, $6, 'adopted', 'Adopté', $7)",
    )
    .bind(uid)
    .bind(LEGISLATURE as i16)
    .bind(number)
    .bind(author.0)
    .bind(author.1)
    .bind(author.2)
    .bind(deposited_on)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_signatory(
    pool: &PgPool,
    amendment: &str,
    actor: &str,
    role: &str,
    group: (&str, &str),
    deposited_on: Option<NaiveDate>,
) {
    sqlx::query(
        "INSERT INTO amendment_signatories
            (amendment_uid, actor_uid, role, rank, group_uid, group_origin, deposited_on)
         VALUES ($1, $2, $3, 0, $4, $5, $6)",
    )
    .bind(amendment)
    .bind(actor)
    .bind(role)
    .bind(group.0)
    .bind(group.1)
    .bind(deposited_on)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_scrutin(pool: &PgPool, uid: &str, number: &str) {
    sqlx::query(
        "INSERT INTO scrutins
            (uid, number, legislature, scrutin_date, ballot_type_code, ballot_type_label,
             outcome_code, outcome_label, subject, voters, expressed, required,
             announcement, votes_for, votes_against, abstentions, not_voting,
             voluntary_not_voting)
         VALUES ($1, $2, $3, '2095-04-01', 'SPO', 'Scrutin public ordinaire', 'adopté',
                 'L''Assemblée a adopté', 'objet de test', 10, 10, 6, 'Adopté', 6, 4, 0, 0, 0)",
    )
    .bind(uid)
    .bind(number)
    .bind(LEGISLATURE as i16)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_sitting(pool: &PgPool, uid: &str, day: NaiveDate) {
    sqlx::query(
        "INSERT INTO sitting_records
            (uid, sitting_ref, sitting_date, version, generated_at, keys_fingerprint,
             results_attached, results_unmatched, results_ambiguous, blocks_unattached,
             headings_unrecognized)
         VALUES ($1, $1, $2, 'v-test', NOW(), 'fp', 0, 0, 0, 0, 0)",
    )
    .bind(uid)
    .bind(day)
    .execute(pool)
    .await
    .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_explanation(
    pool: &PgPool,
    sitting: &str,
    scrutin: &str,
    rank: i32,
    speaker: &str,
    basis: &str,
    group: Option<&str>,
    anchor: &str,
    text: &str,
) {
    sqlx::query(
        "INSERT INTO vote_explanations
            (sitting_record_uid, scrutin_uid, rank, speaker_uid, group_basis, group_uid,
             anchor, heading, text)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'Explications de vote', $8)",
    )
    .bind(sitting)
    .bind(scrutin)
    .bind(rank)
    .bind(speaker)
    .bind(basis)
    .bind(group)
    .bind(anchor)
    .bind(text)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_dossiers_the_deputy_initiated_with_the_group_at_reference_date() {
    let prefix = "DIRB1";
    let pool = pool(prefix).await;
    let me = format!("{prefix}-D");
    let other = format!("{prefix}-X");
    let group = format!("{prefix}-G");
    insert_actor(&pool, &me, "Camille", "Testeur").await;
    insert_actor(&pool, &other, "Autre", "Député").await;
    insert_group(&pool, &group, "Groupe de test").await;
    insert_dossier(&pool, &format!("{prefix}-L1"), "Dossier du député", Some(date(2095, 3, 1))).await;
    insert_dossier(&pool, &format!("{prefix}-L2"), "Dossier d'un autre", Some(date(2095, 3, 2))).await;
    let url = "https://www.assemblee-nationale.fr/dyn/97/dossiers/test";
    sqlx::query("UPDATE legislative_dossiers SET url = $2 WHERE uid = $1")
        .bind(format!("{prefix}-L1"))
        .bind(url)
        .execute(&pool)
        .await
        .unwrap();
    // Le lien d'un initiateur est celui de sa fiche, jamais celui du dossier.
    let deputy_url = "https://www.assemblee-nationale.fr/dyn/deputes/test";
    insert_initiator(&pool, &format!("{prefix}-L1"), &me, Some((&group, "Groupe de test")), Some(deputy_url)).await;
    // Aucune contrainte d'unicité : le même couple dossier × acteur peut revenir.
    insert_initiator(&pool, &format!("{prefix}-L1"), &me, Some((&group, "Groupe de test")), Some(deputy_url)).await;
    insert_initiator(&pool, &format!("{prefix}-L2"), &other, None, None).await;
    let repository = PgDeputyInitiativeRepository::new(pool.clone());

    let result = repository.dossiers_of(&actor_uid(prefix), &page()).await;
    remove_fixture(&pool, prefix).await;
    let result = result.unwrap();

    assert_eq!(result.total, 1);
    assert_eq!(result.items.len(), 1);
    let dossier = &result.items[0];
    assert_eq!(dossier.dossier_uid, format!("{prefix}-L1"));
    assert_eq!(dossier.title, "Dossier du député");
    assert_eq!(dossier.deposited_on, Some(date(2095, 3, 1)));
    assert_eq!(dossier.group, known(&group, "Groupe de test"));
    assert_eq!(dossier.reference_date, Some(date(2095, 3, 1)));
    assert_eq!(dossier.official_url.as_deref(), Some(url));
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_an_authored_amendment_with_the_author_group_origin() {
    let prefix = "DIRB2";
    let pool = pool(prefix).await;
    let me = format!("{prefix}-D");
    let group = format!("{prefix}-G");
    insert_actor(&pool, &me, "Camille", "Testeur").await;
    insert_group(&pool, &group, "Groupe de test").await;
    let amendment = format!("{prefix}-A1");
    insert_amendment(&pool, &amendment, "CF12", Some(date(2095, 5, 4)), (&me, &group, "published")).await;
    insert_signatory(&pool, &amendment, &me, "author", (&group, "published"), Some(date(2095, 5, 4))).await;
    let repository = PgDeputyInitiativeRepository::new(pool.clone());

    let result = repository.amendments_of(&actor_uid(prefix), &page()).await;
    remove_fixture(&pool, prefix).await;
    let result = result.unwrap();

    assert_eq!(result.total, 1);
    let item = &result.items[0];
    assert_eq!(item.amendment_uid, amendment);
    assert_eq!(item.number, "CF12");
    assert_eq!(item.deposited_on, Some(date(2095, 5, 4)));
    assert_eq!(item.role, SignatoryRole::Author);
    assert_eq!(item.target_title, "Article 1er");
    assert_eq!(item.fate_label, "Adopté");
    assert_eq!(item.deputy_group, known(&group, "Groupe de test"));
    assert_eq!(item.deputy_group_origin, GroupOrigin::Published);
    assert_eq!(item.author, None);
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_a_cosigned_amendment_with_the_cosignatory_group_and_the_author_beside() {
    let prefix = "DIRB3";
    let pool = pool(prefix).await;
    let me = format!("{prefix}-D");
    let writer = format!("{prefix}-W");
    let my_group = format!("{prefix}-G1");
    let writer_group = format!("{prefix}-G2");
    insert_actor(&pool, &me, "Camille", "Testeur").await;
    insert_actor(&pool, &writer, "Alice", "Auteure").await;
    insert_group(&pool, &my_group, "Groupe du cosignataire").await;
    insert_group(&pool, &writer_group, "Groupe de l'auteure").await;
    let amendment = format!("{prefix}-A1");
    insert_amendment(&pool, &amendment, "CF30", Some(date(2095, 6, 1)), (&writer, &writer_group, "published")).await;
    insert_signatory(&pool, &amendment, &writer, "author", (&writer_group, "published"), Some(date(2095, 6, 1))).await;
    insert_signatory(&pool, &amendment, &me, "cosignatory", (&my_group, "resolved_at_deposit"), Some(date(2095, 6, 1))).await;
    let repository = PgDeputyInitiativeRepository::new(pool.clone());

    let result = repository.amendments_of(&actor_uid(prefix), &page()).await;
    remove_fixture(&pool, prefix).await;
    let result = result.unwrap();

    assert_eq!(result.total, 1);
    let item = &result.items[0];
    assert_eq!(item.role, SignatoryRole::Cosignatory);
    assert_eq!(item.deputy_group, known(&my_group, "Groupe du cosignataire"));
    assert_eq!(item.deputy_group_origin, GroupOrigin::ResolvedAtDeposit);
    assert_eq!(
        item.author,
        Some(AmendmentAuthorView {
            uid: writer,
            name: "Alice Auteure".to_string(),
            group: known(&writer_group, "Groupe de l'auteure"),
        })
    );
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_vote_explanations_spoken_by_the_deputy_verbatim_with_group_basis_and_anchor() {
    let prefix = "DIRB4";
    let pool = pool(prefix).await;
    let me = format!("{prefix}-D");
    let group = format!("{prefix}-G");
    insert_group(&pool, &group, "Groupe de test").await;
    let sitting = format!("{prefix}-CR1");
    let scrutin = format!("{prefix}-S1");
    insert_sitting(&pool, &sitting, date(2095, 4, 1)).await;
    insert_scrutin(&pool, &scrutin, "42").await;
    let text = "Madame la présidente,\n  « nous voterons POUR », dit-il — mot pour mot.";
    insert_explanation(&pool, &sitting, &scrutin, 0, &me, "membership", Some(&group), "ANCHOR-1", text).await;
    insert_explanation(&pool, &sitting, &scrutin, 1, &format!("{prefix}-X"), "undetermined", None, "ANCHOR-2", "Autre orateur.").await;
    let repository = PgDeputyInitiativeRepository::new(pool.clone());

    let result = repository.explanations_of(&actor_uid(prefix), &page()).await;
    remove_fixture(&pool, prefix).await;
    let result = result.unwrap();

    assert_eq!(result.total, 1);
    let item = &result.items[0];
    assert_eq!(item.sitting_record_uid, sitting);
    assert_eq!(item.sitting_date, date(2095, 4, 1));
    assert_eq!(
        item.scrutins,
        vec![ExplainedScrutin { uid: scrutin, number: Some("42".to_string()) }]
    );
    assert_eq!(item.heading, "Explications de vote");
    assert_eq!(item.text, text);
    assert_eq!(item.group, known(&group, "Groupe de test"));
    assert_eq!(item.group_basis, "membership");
    let anchor = SpeechAnchor::new("ANCHOR-1".to_string()).unwrap();
    assert_eq!(
        item.official_url,
        SittingRecordUid::new(sitting).unwrap().official_url(Some(&anchor))
    );
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_a_joint_vote_explanation_once_with_each_of_its_scrutins() {
    let prefix = "DIRB9";
    let pool = pool(prefix).await;
    let me = format!("{prefix}-D");
    let sitting = format!("{prefix}-CR1");
    let (first, second) = (format!("{prefix}-S1"), format!("{prefix}-S2"));
    insert_sitting(&pool, &sitting, date(2095, 4, 1)).await;
    insert_scrutin(&pool, &first, "41").await;
    insert_scrutin(&pool, &second, "42").await;
    insert_explanation(&pool, &sitting, &second, 0, &me, "undetermined", None, "ANCHOR-1", "Commune.").await;
    insert_explanation(&pool, &sitting, &first, 0, &me, "undetermined", None, "ANCHOR-1", "Commune.").await;
    let repository = PgDeputyInitiativeRepository::new(pool.clone());

    let result = repository.explanations_of(&actor_uid(prefix), &page()).await;
    remove_fixture(&pool, prefix).await;
    let result = result.unwrap();

    assert_eq!(result.total, 1);
    assert_eq!(
        result.items[0].scrutins,
        vec![
            ExplainedScrutin { uid: first, number: Some("41".to_string()) },
            ExplainedScrutin { uid: second, number: Some("42".to_string()) },
        ]
    );
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn orders_each_initiative_list_from_the_most_recent() {
    let prefix = "DIRB5";
    let pool = pool(prefix).await;
    let me = format!("{prefix}-D");
    let group = format!("{prefix}-G");
    insert_actor(&pool, &me, "Camille", "Testeur").await;
    insert_group(&pool, &group, "Groupe de test").await;
    for (suffix, deposit) in [
        ("L1", Some(date(2095, 1, 10))),
        ("L2", Some(date(2095, 3, 10))),
        ("L3", None),
        ("L4", Some(date(2095, 2, 10))),
    ] {
        let uid = format!("{prefix}-{suffix}");
        insert_dossier(&pool, &uid, suffix, deposit).await;
        insert_initiator(&pool, &uid, &me, Some((&group, "Groupe de test")), None).await;
    }
    for (suffix, deposit) in [
        ("A1", Some(date(2095, 1, 10))),
        ("A2", Some(date(2095, 3, 10))),
        ("A3", None),
        ("A4", Some(date(2095, 2, 10))),
    ] {
        let uid = format!("{prefix}-{suffix}");
        insert_amendment(&pool, &uid, suffix, deposit, (&me, &group, "published")).await;
        insert_signatory(&pool, &uid, &me, "author", (&group, "published"), deposit).await;
    }
    insert_scrutin(&pool, &format!("{prefix}-S1"), "1").await;
    for (suffix, day) in [("CR1", date(2095, 1, 5)), ("CR2", date(2095, 3, 5)), ("CR3", date(2095, 2, 5))] {
        let sitting = format!("{prefix}-{suffix}");
        insert_sitting(&pool, &sitting, day).await;
        insert_explanation(&pool, &sitting, &format!("{prefix}-S1"), 0, &me, "undetermined", None, suffix, suffix).await;
    }
    let repository = PgDeputyInitiativeRepository::new(pool.clone());

    let dossiers = repository.dossiers_of(&actor_uid(prefix), &page()).await;
    let amendments = repository.amendments_of(&actor_uid(prefix), &page()).await;
    let explanations = repository.explanations_of(&actor_uid(prefix), &page()).await;
    remove_fixture(&pool, prefix).await;

    let dossiers: Vec<String> = dossiers.unwrap().items.into_iter().map(|d| d.title).collect();
    let amendments: Vec<String> = amendments.unwrap().items.into_iter().map(|a| a.number).collect();
    let explanations: Vec<String> = explanations.unwrap().items.into_iter().map(|e| e.text).collect();
    assert_eq!(dossiers, ["L2", "L4", "L1", "L3"]);
    assert_eq!(amendments, ["A2", "A4", "A1", "A3"]);
    assert_eq!(explanations, ["CR2", "CR3", "CR1"]);
}

#[tokio::test]
#[ignore = "base Postgres jetable à poser dans DATABASE_URL"]
async fn reads_back_an_empty_page_when_the_deputy_has_no_initiative_of_that_kind() {
    let prefix = "DIRB6";
    let pool = pool(prefix).await;
    let me = format!("{prefix}-D");
    insert_actor(&pool, &me, "Camille", "Testeur").await;
    // Seuls des dossiers existent : les deux autres listes restent vides.
    insert_dossier(&pool, &format!("{prefix}-L1"), "Seul dossier", Some(date(2095, 3, 1))).await;
    insert_initiator(&pool, &format!("{prefix}-L1"), &me, None, None).await;
    let repository = PgDeputyInitiativeRepository::new(pool.clone());

    let dossiers = repository.dossiers_of(&actor_uid(prefix), &page()).await;
    let amendments = repository.amendments_of(&actor_uid(prefix), &page()).await;
    let explanations = repository.explanations_of(&actor_uid(prefix), &page()).await;
    remove_fixture(&pool, prefix).await;

    let (dossiers, amendments, explanations) =
        (dossiers.unwrap(), amendments.unwrap(), explanations.unwrap());
    assert_eq!((dossiers.items.len(), dossiers.total), (1, 1));
    assert_eq!(dossiers.items[0].group, PublishedGroup::Unpublished);
    assert_eq!((amendments.items.len(), amendments.total), (0, 0));
    assert_eq!((explanations.items.len(), explanations.total), (0, 0));
}
