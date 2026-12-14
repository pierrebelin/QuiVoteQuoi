# DEPUTES-VOTES-PLAN-F1 — Liste des députés et fiche datée — ✅ DONE (2026-12-14)

> Lot F1 du plan `DEPUTES-VOTES-PLAN.md`. Spec : `todo/deputes-votes/SPEC-deputes-votes.md`.
> Lecture : **Intent**, **Design**, **Decisions** disent pourquoi ; **Code elements** donne le détail des signatures ; **Cycles** donne les tests, les chemins exacts et l'ordre des cycles TDD.

## Intent <!-- kit:intent -->

Lister tous les députés de la 17e législature, mandats terminés compris, dans un ordre alphabétique stable (CU-01), et ajouter à la fiche leurs appartenances de groupe datées (CU-02). **RM** : RM-01, RM-02, RM-03, RM-08, RM-11, RM-13 | **CU** : CU-01, CU-02

## Design <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-04, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-04, APP-05, PERF-01 |
| Owning aggregate | `DeputyRoster` (vue de lecture, `deputy_roster.rs`) porte l'ordre (RM-03) et le choix du groupe et du dernier mandat affichés (RM-11, H3) ; `DeputyProfile` (existant) reçoit ses appartenances par `with_group_memberships`. `ListDeputies` et `GetDeputyProfile` orchestrent (APP-01). |
| Invariants | RM-03 : l'ordre ne dépend que des noms publiés et de l'uid, donc deux lectures donnent le même ordre et aucun tri n'a lieu en SQL ni dans l'API. RM-11 : une appartenance terminée n'est jamais filtrée ; l'absence d'appartenance est `RosterGroup::Unpublished`, pas un `None` (DDD-11). RM-01 : `list_deputies(legislature)` ne rend que les acteurs ayant un mandat de cette législature. |
| Consistency | requête : aucune écriture |
| Events | N/A — lecture seule |
| Access cost | Liste : 3 lectures (acteurs avec mandat de la législature, leurs mandats de la législature, leurs appartenances avec libellé de groupe), bornées par la taille de la législature. Fiche : `load_profile` reste à 5 lectures : la lecture des présidences devient celle de toutes les appartenances de la législature, et les présidences en sont déduites par le filtre de qualité existant. |

## Decisions <!-- kit:decisions -->

### Liste servie en une seule réponse (T1)
Choix : `GET /api/deputes` rend toute la législature, sans pagination.
Why : la liste est exhaustive par règle (RM-03), un peu moins de 700 entrées légères ; paginer obligerait le front à tout recharger pour trier ou chercher.
Rejected : pagination `page`/`per_page` (aucun filtre ne justifie de découper une liste qu'on affiche entière).
Links : T1, RM-03, CU-01

### Tri alphabétique dans le domaine (T6)
Choix : `DeputyRoster::from_entries` trie sur une clé pliée : minuscules, lettres latines à diacritique ramenées à leur base par une table du domaine (français et latin étendu courant : `ñ`, `ø`, `ł`, `ß` → `ss`…), `œ` → `oe`, `æ` → `ae`. L'ordre est d'abord le nom publié particule comprise, puis le prénom, puis l'uid.
Why : testable sans base, et indépendant de la collation de Postgres ; `budget::normalize_name` garde les accents par choix, donc on ne le réutilise pas.
Rejected : `ORDER BY … COLLATE` (dépend de la locale du serveur) ; une crate de translittération (dépendance pour une quinzaine de lettres).
Links : T6, RM-03

### Fiche enrichie sans casser l'existant (T5)
Choix : `DeputyProfileResponse` gagne `group_memberships` ; aucun champ n'est retiré ni renommé. `DeputyProfile::with_group_memberships` évite de changer la signature de `from_records`, qui a 6 appelants.
Why : `tests/deputy_profile_route.rs::serves_the_deputy_profile_as_json` et le front existant restent valides.
Rejected : un 8e paramètre à `from_records` (6 fichiers modifiés pour un ajout).
Links : T5, RM-11, CU-02

### Lecture par le port existant
Choix : `list_deputies` est ajouté à `DeputyProfileRepository`, implémenté par `PgActorRepository`.
Why : mêmes tables et même adaptateur que `load_profile` ; aucun champ ajouté à `AppState` dans ce lot.
Rejected : nouveau port `DeputyRosterRepository` (un champ `AppState` de plus, donc 5 fichiers de câblage).
Links : CU-01

Le stub `KnownDeputy` de `tests/deputy_profile_route.rs` et `InMemoryDeputyProfileRepository` implémentent `list_deputies` dès le cycle qui change le port (C2), sinon la compilation casse.

## Test policy and scopes <!-- kit:test-policy -->

**Handler policy** : requête = faux dépôt alimenté, résultat vérifié. Jamais d'espion, de compteur ni d'assertion d'appel.

**IT regression scope** : `DATABASE_URL=<base jetable> cargo test --test deputy_records_read_back -- --ignored`.

**Global green scope** : `cargo test --lib` ; `cargo test --test deputy_profile_route` ; `cargo test --test write_routes_guard`, `--test reels_method_route` et `--test trial_reel_route` (ils construisent `AppState`) ; la suite IT ci-dessus.

**E2E** : omis — lectures sans cycle de vie.

## Code elements <!-- kit:code-elements -->

### Domain

**`DeputyGroupMembership`** — _new_ (`src/domain/deputy.rs`, à côté de `GroupPresidency`)
- champs publics : `group_uid: GroupUid`, `group_label: String`, `quality: MembershipQuality` (type existant, `actor.rs:291`), `period: MembershipPeriod`
- `is_ongoing(&self) -> bool` : `period.end()` absent

**`DeputyProfile`** — _modified_
- `with_group_memberships(self, memberships: Vec<DeputyGroupMembership>) -> Self` : trie de la plus récente à la plus ancienne (début décroissant, puis uid du groupe) (RM-11)
- `group_memberships(&self) -> &[DeputyGroupMembership]`

**`RosterGroup`** — _new_ (`src/domain/deputy_roster.rs`)
- `Ongoing { group_uid, group_label }` | `Ended { group_uid, group_label, ended: NaiveDate }` | `Unpublished`
- `from_memberships(&[DeputyGroupMembership]) -> Self` : l'appartenance en cours, sinon celle qui a fini le plus tard, sinon `Unpublished`. Deux appartenances en cours à des groupes distincts donnent `Unpublished`, comme `ActorDirectory::membership_at` (`actor.rs:436`), qui ne tranche jamais une ambiguïté.

**`RosterEntry`** — _new_
- `from_records(legislature: u16, actor: Actor, mandates: Vec<DeputyMandate>, memberships: Vec<DeputyGroupMembership>) -> Option<Self>` : ne garde que les mandats de `legislature`, et rend `None` s'il n'en reste aucun. Le dernier mandat est celui dont la prise de fonction est la plus récente (H3 de la spec) ; une prise de fonction absente passe après les dates connues, et l'uid départage.
- accesseurs : `actor()`, `last_mandate()`, `group() -> &RosterGroup`

**`DeputyRoster`** — _new_
- `from_entries(legislature: u16, entries: Vec<RosterEntry>) -> Self` : tri RM-03 (clé pliée du nom, puis du prénom, puis l'uid)
- `entries(&self) -> &[RosterEntry]`, `legislature(&self) -> u16`
- `fn sort_key(text: &str) -> String`, privée : minuscules et lettres françaises accentuées ramenées à leur base

### Application

**`DeputyProfileRepository`** — _modified_ (`src/application/ports/deputy_profile_repository.rs`)
- `list_deputies(&self, legislature: u16) -> Result<DeputyRoster, RepositoryError>` : tous les acteurs ayant au moins un mandat de cette législature (RM-01)
- `load_profile` : le profil rendu porte ses appartenances de groupe de la législature

**`ListDeputies<'a>`** — _new_ (`src/application/use_cases/list_deputies.rs`)
- `new(repository: &'a dyn DeputyProfileRepository)`
- `execute(&self) -> Result<DeputyRoster, RepositoryError>` : `list_deputies(CURRENT_LEGISLATURE)`

**`InMemoryDeputyProfileRepository`** — _modified_ (fake) : `list_deputies` construit un `DeputyRoster` depuis ses profils ayant un mandat de la législature demandée

### Infrastructure

**`PgActorRepository`** — _modified_
- `list_deputies` : 3 lectures. (1) Les acteurs dont un `deputy_mandates.legislature = $1`. (2) Les mandats de cette législature, pour ces acteurs. (3) Les `group_memberships` de cette législature jointes à `parliamentary_groups` pour le libellé. Ensuite `RosterEntry::from_records` par acteur, puis `DeputyRoster::from_entries`.
- `load_profile` : la requête des présidences lit toutes les appartenances de l'acteur dans la législature (y compris terminées, toutes qualités), passées par `with_group_memberships`. Les `group_presidencies` en sont déduites par le filtre de qualité actuel (`Président…`). Les lignes invalides de cette lecture entrent dans le compteur `dropped`.

### Api

**`DeputyListResponse`** — _new_ (`src/api/deputy_dto.rs`) : `legislature: u16`, `deputies: Vec<DeputyListItemDto>`

**`DeputyListItemDto`** — _new_ : `uid`, `civility`, `first_name`, `last_name`, `official_url` (RM-08). `constituency` comprend `department_code`, `department_name` et `number`. `mandate` comprend `ongoing`, `took_office`, `ended` et `end_cause`. `group` comprend `status` (`ongoing` | `ended` | `unpublished`), `uid`, `label` et `ended`.

**`GroupMembershipDto`** — _new_ : `group_uid`, `group_label`, `quality`, `start`, `end`, `ongoing` ; `DeputyProfileResponse` gagne `group_memberships: Vec<GroupMembershipDto>`

**`list_deputies`** — _new_ (`src/api/handlers/deputy_handlers.rs`) : `GET /api/deputes` → `ListDeputies` → `Json<DeputyListResponse>` ; erreur de dépôt → `ApiError::internal`

## Cycles

```json
{
 "declaratives": [
  "src/domain/mod.rs — after deputy; pub mod deputy_roster;",
  "src/application/use_cases/mod.rs — in alphabetical order; pub mod list_deputies;"
 ],
 "cycles": [
  {
   "id": "C1", "wave": 1,
   "behaviour": "La liste des députés est rangée par nom puis prénom sans casse ni accents, avec le groupe en cours ou le dernier",
   "rmcu": "RM-03, RM-11 / CU-01, CU-02",
   "steps": ["1. La liste des députés de la législature est rangée par ordre alphabétique stable, avec le groupe en cours ou le dernier", "2. La fiche d'un député présente ses appartenances de groupe datées"],
   "level": "UT", "skill": "tests-unit-tests",
   "testClass": "deputy_roster", "fixture": "deputy_roster::tests, deputy::tests",
   "methods": [
    "deputy_roster.should_sort_by_last_name_then_first_name_when_names_differ_only_by_case_or_accents",
    "deputy_roster.should_sort_a_particle_name_under_its_published_first_letter_when_listing_deputies",
    "deputy_roster.should_break_ties_by_deputy_uid_when_names_are_identical",
    "deputy_roster.should_show_the_ongoing_group_when_a_membership_has_no_end",
    "deputy_roster.should_show_the_last_group_with_its_end_date_when_every_membership_has_ended",
    "deputy_roster.should_show_group_unpublished_when_the_deputy_has_no_membership",
    "deputy_roster.should_show_group_unpublished_when_two_ongoing_memberships_name_distinct_groups",
    "deputy_roster.should_fold_extended_latin_diacritics_when_sorting_names",
    "deputy_roster.should_show_the_mandate_with_the_latest_taking_office_when_the_deputy_has_several",
    "deputy_roster.should_ignore_mandates_of_other_legislatures_when_choosing_the_last_mandate",
    "deputy.should_order_group_memberships_from_the_most_recent_when_added_to_a_profile"
   ],
   "full": ["src/domain/deputy_roster.rs (to create)", "src/domain/deputy.rs"],
   "bounded": ["src/domain/actor.rs"],
   "observation": "DeputyRoster::entries() dans l'ordre attendu ; RosterEntry::group() et last_mandate() ; DeputyProfile::group_memberships() du plus récent au plus ancien",
   "scenarios": "Noms posés : « Élise Abad », « eric Abad », « Charles de Courson », « Yves Dupont » → Abad (Élise), Abad (eric), de Courson, Dupont, car « elise » < « eric » ; deux « Jean Martin » PA2 et PA10 rangés par uid en ordre de chaîne (PA10 avant PA2)",
   "outOfScope": "lecture en base (C2)",
   "toCreate": ["src/domain/deputy_roster.rs"],
   "production": ["src/domain/deputy_roster.rs", "src/domain/deputy.rs"],
   "ripple": [], "boundedGreen": ["src/domain/actor.rs"],
   "models": ["src/domain/deputy.rs — DeputyProfile::from_records et ses tests inline (ligne 515)"]
  },
  {
   "id": "C2", "wave": 2,
   "behaviour": "Les députés de la législature et leurs appartenances de groupe datées sont lus en base",
   "rmcu": "RM-01, RM-11 / CU-01, CU-02",
   "steps": ["3. Les députés de la législature et leurs appartenances sont lus en base, mandats terminés compris"],
   "level": "IT", "skill": "tests-unit-tests",
   "testClass": "deputy_records_read_back", "fixture": "deputy_records_read_back (pool, base_registry, remove_fixture)",
   "methods": [
    "deputy_records_read_back.lists_every_deputy_of_the_legislature_including_ended_mandates",
    "deputy_records_read_back.leaves_out_of_the_list_an_actor_with_mandates_of_older_legislatures_only",
    "deputy_records_read_back.reads_back_dated_group_memberships_including_closed_ones_on_the_profile"
   ],
   "full": ["tests/deputy_records_read_back.rs"],
   "bounded": ["src/domain/deputy_roster.rs (to create)", "src/domain/deputy.rs"],
   "observation": "list_deputies(17).entries() contient l'acteur au mandat terminé et pas celui de la 16e ; load_profile(...).group_memberships() rend l'appartenance close avec sa date de fin",
   "outOfScope": "use case et route (C3, C4)",
   "toCreate": [],
   "production": ["src/application/ports/deputy_profile_repository.rs", "src/infrastructure/persistence/pg_actor_repository.rs", "src/application/use_cases/fakes/deputy_profile_repository.rs"],
   "ripple": ["tests/deputy_profile_route.rs — KnownDeputy implémente list_deputies (DeputyRoster vide) pour compiler"],
   "boundedGreen": ["src/domain/deputy_roster.rs (to create)", "src/domain/deputy.rs"],
   "models": ["tests/deputy_records_read_back.rs — reads_group_presidency_from_group_memberships (ligne 270), même fixture de registre"]
  },
  {
   "id": "C3", "wave": 3,
   "behaviour": "La liste des députés de la législature courante est rendue, mandats terminés compris",
   "rmcu": "RM-01 / CU-01",
   "steps": ["1. La liste des députés de la législature est rangée par ordre alphabétique stable, avec le groupe en cours ou le dernier"],
   "level": "UT", "skill": "tests-unit-tests",
   "testClass": "list_deputies", "fixture": "list_deputies::tests",
   "methods": [
    "list_deputies.should_list_every_deputy_of_the_current_legislature_when_some_mandates_have_ended",
    "list_deputies.should_leave_out_a_deputy_when_their_mandates_belong_to_an_older_legislature"
   ],
   "full": ["src/application/use_cases/list_deputies.rs (to create)"],
   "bounded": ["src/application/use_cases/fakes/deputy_profile_repository.rs", "src/application/ports/deputy_profile_repository.rs"],
   "observation": "DeputyRoster rendu : uids attendus, dans l'ordre",
   "outOfScope": "route (C4)",
   "toCreate": ["src/application/use_cases/list_deputies.rs"],
   "production": ["src/application/use_cases/list_deputies.rs"],
   "ripple": [], "boundedGreen": ["src/application/use_cases/fakes/deputy_profile_repository.rs"],
   "models": ["src/application/use_cases/get_deputy_profile.rs — même port, même forme new/execute et tests sur InMemoryDeputyProfileRepository"]
  },
  {
   "id": "C4", "wave": 4,
   "behaviour": "La liste et la fiche des députés sont servies avec leurs liens officiels et les appartenances datées",
   "rmcu": "RM-02, RM-08, RM-11, RM-13 / CU-01, CU-02",
   "steps": ["4. La liste et la fiche sont servies avec leurs liens officiels"],
   "level": "contract", "skill": "tests-unit-tests",
   "testClass": "deputy_profile_route", "fixture": "deputy_profile_route (KnownDeputy, state, get)",
   "methods": [
    "deputy_profile_route.serves_every_deputy_of_the_legislature_in_alphabetical_order_with_official_urls",
    "deputy_profile_route.serves_an_ended_mandate_and_the_last_group_with_its_end_date_in_the_list",
    "deputy_profile_route.serves_group_status_unpublished_when_a_listed_deputy_has_no_membership",
    "deputy_profile_route.serves_dated_group_memberships_on_the_deputy_profile",
    "deputy_profile_route.serves_the_deputy_list_with_no_rate_rank_or_score_field"
   ],
   "full": ["tests/deputy_profile_route.rs"],
   "bounded": ["src/application/use_cases/list_deputies.rs (to create)", "src/domain/deputy_roster.rs (to create)"],
   "observation": "JSON de /api/deputes : ordre des uid, official_url, mandate.ended, group.status ; JSON de /api/deputes/{uid} : group_memberships ; ensemble exact des clés d'une entrée de liste",
   "outOfScope": "votes et participation (F2)",
   "toCreate": [],
   "production": ["src/api/deputy_dto.rs", "src/api/handlers/deputy_handlers.rs", "src/api/routes.rs"],
   "ripple": [], "boundedGreen": ["src/application/use_cases/list_deputies.rs (to create)", "src/domain/deputy_roster.rs (to create)"],
   "models": ["src/api/handlers/deputy_handlers.rs — get_deputy", "src/api/group_dto.rs — réponse de liste list_groups"]
  }
 ]
}
```

## Assumptions <!-- kit:assumptions -->

_Vide à l'écriture du plan. Le run n'écrit jamais ici : ses décisions vont dans `## To validate` du rapport de run ; une décision qui change le périmètre va sous `## Decisions`._

| # | Assumption | To be validated by |
|---|------------|--------------------|
