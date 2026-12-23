# CANDIDATS-PLAN-F1 — Le lien sourcé porté par la candidature — ✅ DONE (2026-12-23)

> Lot F1 du plan `CANDIDATS-PLAN.md`. Spec : `todo/candidats-2027/SPEC-liens-candidature-depute.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail des signatures ; **Cycles** les tests, les chemins exacts et l'ordre des cycles TDD.

## Intention <!-- kit:intent -->

Porter sur chaque candidature son lien sourcé vers la fiche d'un député de la 17e législature, ou aucun, et l'enregistrer par le script de seed (CU-01). **RM** : RM-02, RM-03, RM-04, RM-06 | **CU** : CU-01

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-04, DDD-05, DDD-09, DDD-10, DDD-11, APP-04, PERF-01 |
| Owning aggregate | aucune mutation applicative : le lien est porté par `CandidateRecord`, gardé par le value object `DeputyLink`, écrit par le script de seed |
| Invariants | RM-02 : source `https://` et libellé non blanc → `DeputyLink::new` et `CHECK` refusent ; RM-06 : `Option<DeputyLink>` et contrainte des trois colonnes ensemble ou aucune ; RM-03 : le déclencheur de la migration refuse tout `deputy_uid` sans mandat de 17e |
| Consistency | écriture dans la transaction du seed (`BEGIN … COMMIT`), annulée par le déclencheur si un lien viole RM-03 ; lecture par `list_candidates` en une requête |
| Events | N/A — le registre est un état de lecture semé, sans événement de domaine |
| Access cost | `list_candidates` : mêmes 2 requêtes constantes ; colonnes du lien lues dans la requête candidat, aucun accès supplémentaire |

## Décisions <!-- kit:decisions -->

### ADR-012 — Le lien candidature → député vit sur la candidature en trois colonnes liées
Choice: la table `presidential_candidates` reçoit `deputy_uid`, `deputy_source_url` et `deputy_source_label`, toutes nulles ou toutes renseignées par contrainte `CHECK` (`https://`, libellé non blanc) ; un déclencheur `BEFORE INSERT OR UPDATE` refuse un `deputy_uid` sans mandat `legislature = 17`, sans clé étrangère vers `actors` ni `deputy_mandates` ; la défense en lecture est en F2.
Why: D-03 (le lien est porté par la candidature), RM-02 et RM-06 (les trois données vont ensemble), RM-03 (refus à l'enregistrement pour tout chemin d'écriture) ; le référentiel des acteurs est un instantané remplacé au rafraîchissement et un mandat peut se terminer, une clé étrangère bloquerait le rafraîchissement ou effacerait la candidature.
Rejected: table dédiée candidature → acteur (rejetée par D-03) ; clé étrangère vers `actors` (mine le rafraîchissement du référentiel et ne prouve pas le mandat 17e) ; garde dans le seul script de seed (contournée par toute autre écriture SQL, non testable sur base).
Consequences: toute écriture future du lien pose ou retire les trois colonnes ensemble et passe le déclencheur ; toute lecture doit filtrer l'existence de la fiche 17e ; aucun lien n'est créé par rapprochement de nom.
Links: T1, RM-02, RM-03, RM-06, D-03

### Validation du lien aux trois frontières
Choice: `DeputyLink::new(ActorUid, String, String)` valide `https://` et libellé non blanc côté Rust ; la migration `20261223120000_add_candidate_deputy_link.sql` porte le `CHECK` explicite des trois colonnes (les trois `NULL`, ou les trois `NOT NULL` avec leurs validations de forme) et le déclencheur RM-03 ; le script de seed accepte `deputyLink: { deputyUid, sourceUrl, sourceLabel }`, vérifie la forme en JS avant de générer le SQL.
Why: CU-01 erreurs et RM-02, RM-03, RM-06 ; l'enregistrement passe par le seed, aucune route d'écriture de candidature n'existe ; la règle RM-03 doit tenir pour toute écriture SQL.
Rejected: route d'écriture admin (hors spec) ; validation seulement en JS (une insertion SQL directe contournerait RM-06 et RM-03) ; garde seulement dans le SQL du seed (contournée par une insertion directe).
Links: T1, CU-01, RM-02, RM-03, RM-06

### Aucun lien prérempli dans le seed
Choice: le seed sait enregistrer `deputyLink`, mais aucune candidature n'en porte dans ce lot ; l'éditeur les renseigne un par un après vérification de la source.
Why: D-01, RM-04 et H1 — source vérifiée candidature par candidature, aucun rapprochement par nom.
Rejected: préremplir des liens à partir des noms de candidatures (interdit RM-01).
Links: RM-01, RM-04, H1

### Fichiers préexistants hors lot
Choice: le lot ne modifie ni `.opencode/.gitignore` ni `opencode.json`, présents avant le démarrage du lot (configuration de l'outillage) et enregistrés comme préexistants ; ils sont isolés du commit.
Why: la vérification de périmètre les signale hors du lot, sans qu'ils portent de changement du lot.
Links: aucun

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : value object `DeputyLink` testé dans son module ; persistance, contrainte `CHECK` et déclencheur RM-03 testés en intégration sur Postgres réel (`#[ignore]`, `DATABASE_URL`), comme `tests/dossier_summary_read_back.rs`. Le script de seed n'a pas de harnais JS : vérifié par `node scripts/seed-candidates-2027.mjs --dry-run` (le refus RM-03 qu'il déclenche est testé sur la base par le déclencheur).

**Périmètre de non-régression** : `cargo test --lib domain::deputy_link` ; `cargo test --test candidate_deputy_link_read_back -- --ignored --test-threads=1` avec `DATABASE_URL` ; `cargo test --test candidate_proposal_changes_read_back -- --ignored --test-threads=1` (même table).

**Vert global** : `cargo test` ; `cargo clippy --all-targets -- -D warnings` ; `node scripts/seed-candidates-2027.mjs --dry-run` ; `cd frontend && npm run lint && npm run build` ; tests ignorés non joués sans base.

**E2E** : omis — écriture et relecture couvertes par l'intégration.

## Éléments de code <!-- kit:code-elements -->

### Domaine

**`DeputyLink`** (`src/domain/deputy_link.rs`) — _nouveau_
- `new(deputy_uid: ActorUid, source_url: String, source_label: String) -> Result<Self, DeputyLinkError>` : refuse une source ne commençant pas par `https://` (`InvalidSourceUrl`) et un libellé vide après `trim` (`EmptySourceLabel`) — RM-02, RM-06
- accesseurs `deputy_uid() -> &ActorUid`, `source_url() -> &str`, `source_label() -> &str`
- **Invariants** : trois données non vides ensemble, aucun état partiel
- **Reuses** : `ActorUid`, `ActorError` (uid vide déjà refusé par `ActorUid::new`)

**`DeputyLinkError`** — `InvalidSourceUrl`, `EmptySourceLabel` ; `Debug, thiserror::Error, PartialEq, Eq`, messages en anglais

### Application

**`CandidateRecord`** (`src/application/ports/candidate_repository.rs`) — _modifié_
- champ `pub deputy_link: Option<DeputyLink>` : absent = aucun lien (DDD-11), au plus un lien (D-03)

**`candidate()`** (`src/application/use_cases/candidate_fakes.rs`) — _modifié_
- pose `deputy_link: None` ; une doublure de test qui veut un lien modifie le record rendu

### Infrastructure

**`migrations/20261223120000_add_candidate_deputy_link.sql`** — _nouveau_
- `ALTER TABLE presidential_candidates ADD COLUMN deputy_uid TEXT, ADD COLUMN deputy_source_url TEXT, ADD COLUMN deputy_source_label TEXT`
- contrainte `CHECK` : `(deputy_uid IS NULL AND deputy_source_url IS NULL AND deputy_source_label IS NULL) OR (deputy_uid IS NOT NULL AND deputy_source_url IS NOT NULL AND deputy_source_label IS NOT NULL AND length(trim(deputy_uid)) > 0 AND deputy_source_url LIKE 'https://%' AND length(trim(deputy_source_label)) > 0)` — RM-02, RM-06
- fonction et déclencheur `BEFORE INSERT OR UPDATE` sur `presidential_candidates` : si `NEW.deputy_uid IS NOT NULL` et qu'aucune ligne `deputy_mandates` (`actor_uid = NEW.deputy_uid AND legislature = 17`) n'existe, lever une exception — RM-03 ; pas de clé étrangère vers `actors` (ADR-012)

**`PgCandidateRepository::list_candidates`** (`src/infrastructure/persistence/pg_candidate_repository.rs`) — _modifié_
- sélectionne `deputy_uid, deputy_source_url, deputy_source_label` ; trois absents → `None` ; sinon `DeputyLink::new` (erreur domaine → `RepositoryError::Database`)

**`scripts/seed-candidates-2027.mjs`** — _modifié_
- une candidature accepte `deputyLink: { deputyUid, sourceUrl, sourceLabel }` facultatif ; sans lui, trois `NULL`
- validation JS de forme avant génération SQL (`deputyUid` non blanc, `https://`, libellé non blanc)
- `insertCandidate` écrit les trois colonnes et les met à jour dans `ON CONFLICT` ; le refus RM-03 vient du déclencheur de la migration à l'`INSERT`/`UPDATE`
- aucune candidature ne porte encore de `deputyLink` (décision ci-dessus)

## Cycles

```json
{
 "declaratives": [
  "src/domain/mod.rs — after deputy; pub mod deputy_link;"
 ],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Un lien candidature → député n'existe qu'avec un identifiant d'acteur et une source https:// libellée",
   "rmcu": "RM-02, RM-06 / CU-01",
   "steps": [
    "1. Un lien candidature → député n'existe qu'avec un identifiant AN et une source https:// libellée"
   ],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "deputy_link",
   "fixture": "valeurs construites en ligne",
   "methods": [
    "deputy_link.accepts_a_https_source_with_a_labelled_deputy",
    "deputy_link.refuses_a_source_that_does_not_start_with_https",
    "deputy_link.refuses_a_blank_source_label"
   ],
   "full": [
    "src/domain/deputy_link.rs (to create)"
   ],
   "bounded": [
    "src/domain/actor.rs"
   ],
   "observation": "Ok avec deputy_uid, source_url et source_label conservés ; Err(InvalidSourceUrl) ou Err(EmptySourceLabel)",
   "outOfScope": "lecture persistée et contrainte SQL (C2)",
   "toCreate": [
    "src/domain/deputy_link.rs"
   ],
   "production": [
    "src/domain/deputy_link.rs",
    "src/application/ports/candidate_repository.rs",
    "src/application/use_cases/candidate_fakes.rs"
   ],
   "ripple": [
    "src/infrastructure/persistence/pg_candidate_repository.rs — le littéral CandidateRecord reçoit deputy_link: None"
   ],
   "boundedGreen": [],
   "models": [
    "src/domain/candidate.rs — newtype et tests en ligne"
   ]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Le registre des candidatures conserve le lien sourcé de chaque candidature et le relit tel quel",
   "rmcu": "RM-02, RM-03, RM-04, RM-06 / CU-01",
   "steps": [
    "2. Le registre des candidatures conserve et relit le lien sourcé de chaque candidature"
   ],
   "level": "IT",
   "skill": "tests-integration-tests",
   "testClass": "candidate_deputy_link_read_back",
   "fixture": "base Postgres jetable (DATABASE_URL), migrations appliquées",
   "methods": [
    "candidate_deputy_link_read_back.reads_back_the_deputy_link_and_its_source",
    "candidate_deputy_link_read_back.reads_no_link_for_a_candidate_without_one",
    "candidate_deputy_link_read_back.refuses_a_link_missing_its_source",
    "candidate_deputy_link_read_back.refuses_a_link_missing_its_deputy",
    "candidate_deputy_link_read_back.refuses_a_source_that_is_not_https",
    "candidate_deputy_link_read_back.refuses_a_blank_source_label",
    "candidate_deputy_link_read_back.refuses_a_link_when_the_deputy_has_no_17e_mandate",
    "candidate_deputy_link_read_back.refuses_a_link_when_the_deputy_is_unknown_to_the_actor_registry"
   ],
   "full": [
    "tests/candidate_deputy_link_read_back.rs (to create)"
   ],
   "bounded": [
    "tests/candidate_proposal_changes_read_back.rs",
    "src/domain/deputy_link.rs (nouveau, créé en C1)",
    "src/application/ports/candidate_repository.rs",
    "src/application/use_cases/candidate_fakes.rs"
   ],
   "observation": "CandidateRecord.deputy_link relu identique ; None sans lien ; INSERT partiel, source invalide ou colonne nulle isolée rejeté par le CHECK ; INSERT/UPDATE avec un deputy_uid sans mandat 17e (ou inconnu des acteurs) rejeté par le déclencheur, la candidature sans lien restant possible",
   "scenarios": "test #[ignore] : RED et GREEN observés avec DATABASE_URL vers une base jetable ; le cas nominal insère un acteur et un mandat de 17e en fixture",
   "outOfScope": "exposition API et affichage (F2)",
   "toCreate": [
    "migrations/20261223120000_add_candidate_deputy_link.sql"
   ],
   "production": [
    "migrations/20261223120000_add_candidate_deputy_link.sql",
    "src/infrastructure/persistence/pg_candidate_repository.rs",
    "scripts/seed-candidates-2027.mjs"
   ],
   "ripple": [],
   "boundedGreen": [
    "migrations/20260901000000_create_presidential_candidates.sql",
    "migrations/20261128120000_create_deputy_records.sql",
    "migrations/20260803000000_create_actor_registry.sql"
   ],
   "models": [
    "tests/changed_sources_read_back.rs — base jetable, #[ignore], DATABASE_URL",
    "src/infrastructure/persistence/pg_candidate_repository.rs — lecture list_candidates"
   ]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Assumption | To be validated by |
|---|------------|---------------------|
| H1 | Aucun lien candidature → député n'est prérempli dans le seed ; l'éditeur renseigne `deputyLink` après vérification individuelle de la source (D-01, RM-04) | Éditeur du site |
