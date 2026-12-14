# DEPUTES-VOTES-PLAN-F3 — Initiatives d'un député — ✅ DONE (2026-12-14)

> Lot F3 du plan `DEPUTES-VOTES-PLAN.md`. Spec : `todo/deputes-votes/SPEC-deputes-votes.md`.
> Lecture : **Intent**, **Design**, **Decisions** disent pourquoi ; **Code elements** donne le détail des signatures ; **Cycles** donne les tests, les chemins exacts et l'ordre des cycles TDD.

## Intent <!-- kit:intent -->

Rendre les initiatives d'un député de la 17e : les dossiers qu'il a initiés, les amendements dont il est auteur ou cosignataire et les explications de vote qu'il a prononcées, chaque liste du plus récent au plus ancien et avec ses liens officiels (CU-05). **RM** : RM-01, RM-02, RM-07, RM-08, RM-13 | **CU** : CU-05

## Design <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-04, APP-05, PERF-01 |
| Owning aggregate | Vues de lecture du port : `DeputyDossier`, `DeputyAmendment`, `DeputyExplanation`. Le lien officiel d'un amendement est construit par `amendment_official_url` dans le domaine (DDD-09, à côté de `scrutin_official_url`). `BrowseDeputyInitiatives` orchestre (APP-01). |
| Invariants | RM-01, RM-02 : chaque lecture passe d'abord par `load_profile`, et `None` donne le même 404. Rôle et groupe sur un amendement : le député porte le groupe de sa signature avec son origine (`published`, `resolved_at_deposit` ou `unknown`), qu'il soit auteur ou cosignataire ; cosignataire, il voit aussi l'auteur à côté, avec le groupe de l'auteur. Un groupe inconnu vaut `PublishedGroup::Unpublished` (DDD-11). Une explication de vote est citée mot pour mot, son texte n'est jamais transformé. |
| Consistency | requête : aucune écriture |
| Events | N/A — lecture seule |
| Access cost | `load_profile` (5 lectures, F1) plus 2 lectures par page (les éléments, puis le total), quelle que soit la taille de la page |

## Decisions <!-- kit:decisions -->

### Une route par nature d'initiative (T4)
Choix : `GET /api/deputes/{uid}/dossiers`, `/amendements`, `/explications`, chacune paginée avec `page`/`per_page`.
Why : trois formes de réponse différentes ; une route unique avec un paramètre `nature` rendrait une union difficile à lire côté front.
Rejected : `/initiatives?nature=` (union de trois schémas sous une route).
Links : T4, CU-05

### Lien officiel d'un amendement construit depuis son uid
Choix : `amendment_official_url(legislature, uid)` = `https://www.assemblee-nationale.fr/dyn/{legislature}/amendements/{uid}`.
Why : vérifié le 2026-12-14. `…/dyn/17/amendements/AMANR5L17PO59047BTC1376P0D1N000005` sert la page « Amendement n°AE5 » du texte 1376. Aucune migration nécessaire.
Rejected : stocker un lien (la source n'en publie pas).
Links : RM-08, H1 de la spec

### Initiatives de toute la 17e, sans restriction aux périodes de mandat
Choix : aucune lecture ne filtre sur les dates de mandat ; seule la législature borne.
Why : décision de la spec (CU-05 étape 1) ; une explication ou une cosignature hors période n'existe pas dans la source.
Links : CU-05

### Nouveau port, nouveau champ `AppState`
Choix : `DeputyInitiativeRepository` (`PgDeputyInitiativeRepository`), champ `deputy_initiatives`.
Why : lectures transverses à trois tables (dossiers, amendements, comptes rendus) par député ; `AmendmentRepository` et `VoteExplanationRepository` restent centrés sur leur objet.
Rejected : une méthode par port existant (3 ports et leurs fakes à compléter, 3 champs lus par chaque handler).
Links : CU-05

Relecture du 2026-12-14 : aucune migration d'index. `dossier_initiators` et `vote_explanations` n'ont pas d'index sur l'acteur, et la lecture parcourt ces tables entières (quelques milliers à quelques dizaines de milliers de lignes), pour une route consultée par fiche. À reprendre si la mesure le demande.

## Test policy and scopes <!-- kit:test-policy -->

**Handler policy** : requête = faux dépôt alimenté, résultat vérifié. Jamais d'espion, de compteur ni d'assertion d'appel.

**IT regression scope** : `DATABASE_URL=<base jetable> cargo test --test deputy_initiatives_read_back -- --ignored`.

**Global green scope** : `cargo test --lib` ; `cargo test --test deputy_initiatives_route`, `--test deputy_votes_route`, `--test deputy_profile_route`, `--test write_routes_guard`, `--test reels_method_route`, `--test trial_reel_route` ; la suite IT ci-dessus.

**E2E** : omis — lectures sans cycle de vie.

## Code elements <!-- kit:code-elements -->

### Domain

**`amendment_official_url`** — _new_ (`src/domain/amendment.rs`) : `pub fn amendment_official_url(legislature: u16, uid: &AmendmentUid) -> String`

### Application

**`DeputyInitiativeRepository`** — _new_ (`src/application/ports/deputy_initiative_repository.rs`)
- `dossiers_of(&self, uid: &ActorUid, page: &InitiativePageRequest) -> Result<InitiativePage<DeputyDossier>, RepositoryError>` : dossiers dont `dossier_initiators` nomme l'acteur, une seule fois par dossier (aucune contrainte d'unicité ne couvre le couple dossier × acteur), par date de dépôt décroissante (date absente en dernier) puis uid
- `amendments_of(&self, uid, page) -> Result<InitiativePage<DeputyAmendment>, RepositoryError>` : amendements de la législature dont l'acteur est auteur ou signataire, par date de dépôt décroissante (date absente en dernier) puis uid
- `explanations_of(&self, uid, page) -> Result<InitiativePage<DeputyExplanation>, RepositoryError>` : `vote_explanations` dont l'orateur est l'acteur, par date de séance décroissante, puis `sitting_record_uid`, `scrutin_uid` et `rank` (pagination stable entre séances d'un même jour)

**`InitiativePageRequest`** — _new_, déclaré dans le port (l'adaptateur le lit) : `new(legislature, page, per_page)`, bornes de `browse_dossiers.rs` (APP-05) ; **`InitiativePage<T>`** : `items: Vec<T>`, `total: i64`

**`DeputyDossier`** — _new_ : `dossier_uid`, `title`, `deposited_on`, `group: PublishedGroup`, `reference_date`, `official_url: Option<String>`

**`DeputyAmendment`** — _new_ : `amendment_uid`, `number`, `deposited_on`, `role: SignatoryRole`, `target_title`, `fate_label`, `deputy_group: PublishedGroup`, `deputy_group_origin: GroupOrigin` (pour les deux rôles : l'origine de la signature du député), `author: Option<AmendmentAuthorView { uid, name, group: PublishedGroup }>` (cosignataire seulement)

**`DeputyExplanation`** — _new_ : `sitting_record_uid`, `sitting_date`, `scrutin_uid`, `scrutin_number: Option<String>`, `heading`, `text`, `group: PublishedGroup`, `group_basis` (`scrutin` | `membership` | `undetermined`), `official_url` (`SittingRecord::official_url` avec l'ancre)

**`PublishedGroup`** — réutilisé depuis `src/domain/deputy.rs` (F2)

**`BrowseDeputyInitiatives<'a>`** — _new_ (`src/application/use_cases/browse_deputy_initiatives.rs`)
- `new(profiles: &'a dyn DeputyProfileRepository, initiatives: &'a dyn DeputyInitiativeRepository)`
- `execute_dossiers`, `execute_amendments`, `execute_explanations(&self, uid: &str, page: InitiativePageRequest) -> Result<Option<InitiativePage<_>>, RepositoryError>` : `None` hors périmètre (RM-01, RM-02)

**`InMemoryDeputyInitiativeRepository`** — _new_ (`src/application/use_cases/fakes/deputy_initiative_repository.rs`)

### Infrastructure

**`PgDeputyInitiativeRepository`** — _new_ (`src/infrastructure/persistence/pg_deputy_initiative_repository.rs`), `new(pool)` : les trois lectures ci-dessus. Les groupes sont lus avec leur libellé, et l'auteur d'un amendement cosigné est lu dans la même requête.

### Api

**`deputy_initiative_dto.rs`** — _new_ : `InitiativePageQuery { page, per_page }`, `DeputyDossiersResponse`, `DeputyAmendmentsResponse`, `DeputyExplanationsResponse`. Chaque réponse porte `page`, `per_page`, `total`, `total_pages` et `items` ; chaque élément porte son `official_url` (RM-08) et rien d'autre que les faits listés (RM-13).

**`list_deputy_dossiers`**, **`list_deputy_amendments`**, **`list_deputy_explanations`** — _new_ (`deputy_handlers.rs`) : `None` → `ApiError::not_found(DEPUTY_NOT_FOUND)`

**`AppState`** — _modified_ : `deputy_initiatives: Arc<dyn DeputyInitiativeRepository>`

## Cycles

```json
{
 "declaratives": [
  "src/application/ports/mod.rs — after deputy_profile_repository, in alphabetical order; pub mod deputy_initiative_repository;",
  "src/application/use_cases/mod.rs — in alphabetical order; pub mod browse_deputy_initiatives;",
  "src/application/use_cases/fakes/mod.rs — in alphabetical order; pub mod deputy_initiative_repository;",
  "src/infrastructure/persistence/mod.rs — in alphabetical order; pub mod pg_deputy_initiative_repository;",
  "src/api/mod.rs — after deputy_dto, in alphabetical order; pub mod deputy_initiative_dto;"
 ],
 "cycles": [
  {
   "id": "C1", "wave": 1,
   "behaviour": "Les dossiers, amendements et explications de vote d'un député sont lus en base du plus récent au plus ancien",
   "rmcu": "RM-07 / CU-05",
   "steps": ["1. Les dossiers, amendements et explications de vote d'un député sont lus en base, du plus récent au plus ancien"],
   "level": "IT", "skill": "tests-unit-tests",
   "testClass": "deputy_initiatives_read_back", "fixture": "deputy_initiatives_read_back (pool, données posées sous un préfixe propre, remove_fixture)",
   "methods": [
    "deputy_initiatives_read_back.reads_back_dossiers_the_deputy_initiated_with_the_group_at_reference_date",
    "deputy_initiatives_read_back.reads_back_an_authored_amendment_with_the_author_group_origin",
    "deputy_initiatives_read_back.reads_back_a_cosigned_amendment_with_the_cosignatory_group_and_the_author_beside",
    "deputy_initiatives_read_back.reads_back_vote_explanations_spoken_by_the_deputy_verbatim_with_group_basis_and_anchor",
    "deputy_initiatives_read_back.orders_each_initiative_list_from_the_most_recent",
    "deputy_initiatives_read_back.reads_back_an_empty_page_when_the_deputy_has_no_initiative_of_that_kind"
   ],
   "full": ["tests/deputy_initiatives_read_back.rs (to create)"],
   "bounded": ["src/domain/deputy.rs", "src/domain/amendment.rs", "src/domain/sitting_record.rs"],
   "observation": "InitiativePage<_> : éléments, ordre, rôle, groupes, total",
   "outOfScope": "use case et routes (C2, C3)",
   "toCreate": ["src/application/ports/deputy_initiative_repository.rs", "src/infrastructure/persistence/pg_deputy_initiative_repository.rs"],
   "production": ["src/application/ports/deputy_initiative_repository.rs", "src/infrastructure/persistence/pg_deputy_initiative_repository.rs"],
   "ripple": [], "boundedGreen": ["src/infrastructure/persistence/pg_amendment_repository.rs", "src/infrastructure/persistence/pg_dossier_repository.rs"],
   "models": ["tests/trial_reel_route.rs — données posées sous un préfixe propre, sur un vrai Postgres", "tests/vote_explanations_read_back.rs — séance et explications posées"]
  },
  {
   "id": "C2", "wave": 2,
   "behaviour": "Les initiatives d'un député de la législature sont rendues par nature, l'amendement avec sa page officielle",
   "rmcu": "RM-01, RM-02, RM-08 / CU-05",
   "steps": ["2. Les initiatives d'un député de la législature sont rendues par nature, chaque amendement avec sa page officielle"],
   "level": "UT", "skill": "tests-unit-tests",
   "testClass": "browse_deputy_initiatives", "fixture": "browse_deputy_initiatives::tests, amendment::tests",
   "methods": [
    "browse_deputy_initiatives.should_return_the_amendment_page_when_the_deputy_is_of_the_legislature",
    "browse_deputy_initiatives.should_return_an_empty_page_when_the_deputy_has_no_initiative_of_that_kind",
    "browse_deputy_initiatives.should_return_none_when_the_uid_is_not_a_deputy_of_the_legislature",
    "amendment.should_point_to_the_assembly_amendment_page_when_built_from_its_uid"
   ],
   "full": ["src/application/use_cases/browse_deputy_initiatives.rs (to create)", "src/domain/amendment.rs"],
   "bounded": ["src/application/ports/deputy_initiative_repository.rs (to create)", "src/application/use_cases/fakes/deputy_profile_repository.rs"],
   "observation": "Option<InitiativePage<_>> rendu ; amendment_official_url(17, AMANR5L17PO59047BTC1376P0D1N000005) = https://www.assemblee-nationale.fr/dyn/17/amendements/AMANR5L17PO59047BTC1376P0D1N000005",
   "outOfScope": "routes (C3)",
   "toCreate": ["src/application/use_cases/browse_deputy_initiatives.rs", "src/application/use_cases/fakes/deputy_initiative_repository.rs"],
   "production": ["src/application/use_cases/browse_deputy_initiatives.rs", "src/application/use_cases/fakes/deputy_initiative_repository.rs", "src/domain/amendment.rs"],
   "ripple": [], "boundedGreen": ["src/application/use_cases/fakes/deputy_profile_repository.rs"],
   "models": ["src/application/use_cases/get_deputy_profile.rs — même garde de périmètre (uid blanc, load_profile)", "src/domain/scrutin.rs — scrutin_official_url et son test (ligne 932)"]
  },
  {
   "id": "C3", "wave": 3,
   "behaviour": "Les initiatives d'un député sont servies avec leurs liens officiels",
   "rmcu": "RM-02, RM-08, RM-13 / CU-05",
   "steps": ["3. Les initiatives sont servies avec leurs liens officiels"],
   "level": "contract", "skill": "tests-unit-tests",
   "testClass": "deputy_initiatives_route", "fixture": "deputy_initiatives_route (stubs des ports fiches et initiatives ; state ; get)",
   "methods": [
    "deputy_initiatives_route.serves_initiated_dossiers_with_their_official_url",
    "deputy_initiatives_route.serves_amendments_with_role_groups_and_official_url",
    "deputy_initiatives_route.serves_vote_explanations_verbatim_with_the_sitting_record_link",
    "deputy_initiatives_route.answers_not_found_with_the_same_message_for_an_unknown_deputy_on_each_initiative_route"
   ],
   "full": ["tests/deputy_initiatives_route.rs (to create)"],
   "bounded": ["src/application/use_cases/browse_deputy_initiatives.rs (to create)"],
   "observation": "statut HTTP et JSON : official_url de chaque élément, role, groupes, texte identique à la source, message 404 identique à DEPUTY_NOT_FOUND",
   "outOfScope": "front (#1517)",
   "toCreate": ["src/api/deputy_initiative_dto.rs"],
   "production": ["src/api/deputy_initiative_dto.rs", "src/api/handlers/deputy_handlers.rs", "src/api/routes.rs", "src/lib.rs", "src/main.rs"],
   "ripple": [
    "tests/deputy_profile_route.rs — state() renseigne deputy_initiatives",
    "tests/deputy_votes_route.rs (to create) — idem (créé par F2)",
    "tests/write_routes_guard.rs — idem (PgDeputyInitiativeRepository sur le pool connect_lazy)",
    "tests/reels_method_route.rs — idem",
    "tests/trial_reel_route.rs — idem"
   ],
   "boundedGreen": ["src/api/deputy_dto.rs"],
   "models": ["tests/deputy_profile_route.rs — stub de port, state() et get(uri)", "src/api/dto.rs — réponse paginée page/per_page/total_pages (ligne 224)"]
  }
 ]
}
```

## Assumptions <!-- kit:assumptions -->

_Vide à l'écriture du plan. Le run n'écrit jamais ici : ses décisions vont dans `## To validate` du rapport de run ; une décision qui change le périmètre va sous `## Decisions`._

| # | Assumption | To be validated by |
|---|------------|--------------------|
