# DEPUTES-VOTES-PLAN-F2 — Votes et participation d'un député — ✅ DONE (2026-12-14)

> Lot F2 du plan `DEPUTES-VOTES-PLAN.md`. Spec : `todo/deputes-votes/SPEC-deputes-votes.md`.
> Lecture : **Intent**, **Design**, **Decisions** disent pourquoi ; **Code elements** donne le détail des signatures ; **Cycles** donne les tests, les chemins exacts et l'ordre des cycles TDD.

## Intent <!-- kit:intent -->

Rendre les votes nominaux d'un député de la 17e (CU-03) et sa participation en nombres bruts « X sur Y » (CU-04). **RM** : RM-01, RM-02, RM-04, RM-05, RM-06, RM-07, RM-08, RM-09, RM-10, RM-12, RM-13 | **CU** : CU-03, CU-04

## Design <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-04, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-04, APP-05, PERF-01 |
| Owning aggregate | `MandatePeriods` et `Participation` (VO, `deputy_participation.rs`) portent RM-05 et RM-06 (DDD-09 : le calcul appartient aux périodes, pas au handler ni au SQL). `DeputyVote` (vue de lecture du port) porte le groupe publié et la mise au point. `ListDeputyVotes` et `GetDeputyParticipation` orchestrent (APP-01). |
| Invariants | RM-06 : un scrutin compte dans Y s'il tombe dans une période ; le jour de fin compte seulement si le député figure au décompte. RM-05 : X ne compte que des scrutins de Y, donc X ≤ Y par construction. RM-13 : `Participation` n'expose que des entiers, et aucun ratio n'est calculable dans le type. RM-04 : `DeputyVote::group` vient de `scrutin_votes.group_uid` ; son absence donne `PublishedGroup::Unpublished` (DDD-11), jamais une appartenance. |
| Consistency | requête : aucune écriture |
| Events | N/A — lecture seule |
| Access cost | Votes : `load_profile` (5 lectures, F1), `votes_of` (2 lectures : la page, puis le total et le nombre sans thème) et `families_of_scrutins` sur les uid de la page (1 lecture). Le tout est indépendant de la taille de la page. Participation : `load_profile` plus 1 lecture `participation_ledger`, bornée par le nombre de scrutins de la législature (environ 8 500 lignes de 3 colonnes). |

## Decisions <!-- kit:decisions -->

### Y calculé à la lecture, dans le domaine (T3)
Choix : `participation_ledger` rend une ligne par scrutin de la législature : date, position du député ou rien, cause. `Participation::count(&MandatePeriods, &[LedgerEntry])` applique RM-05 et RM-06.
Why : la règle des bornes (jour de fin conditionnel) est testable sans base ; le volume (environ 8 500 lignes étroites) tient en une lecture.
Rejected : `COUNT` en SQL (règle des bornes cachée dans une requête, sans test unitaire) ; précalcul stocké (à invalider à chaque ingestion).
Links : T3, RM-05, RM-06, CU-04

### Lien officiel du scrutin construit, pas stocké (T2)
Choix : `scrutin_official_url(legislature, number)` (existant, `scrutin.rs:492`) donne le lien de chaque vote.
Why : la forme est stable et déjà utilisée par le détail du scrutin ; aucune migration.
Rejected : une colonne `official_url` dans `scrutins` (migration et réingestion pour une valeur dérivable).
Links : T2, RM-08

### Participation sur sa propre route
Choix : `GET /api/deputes/{uid}/participation`, à côté de `GET /api/deputes/{uid}/votes`.
Why : la participation ne dépend ni des filtres ni de la page ; la recalculer à chaque page de votes coûterait une lecture du registre par page.
Rejected : un champ de la réponse des votes ; un champ de la fiche (la fiche, F1, ne lirait plus seulement le parcours).
Links : CU-04

### Filtre de thème dans la lecture des votes
Choix : `votes_of` filtre par famille avec le même prédicat que `PgThemeRepository::families_of_scrutins` (familles courantes héritées du texte débattu, README §5) ; la même requête compte les votes sans famille qui satisfont le filtre de position (RM-10).
Why : la pagination porte sur la liste filtrée, donc le filtre doit être en base.
Rejected : filtrer la page en mémoire (pages incomplètes, total faux).
Links : RM-10, CU-03

### Valeurs de filtre refusées à la frontière HTTP
Choix : `DeputyVoteListQuery` → `TryFrom` → `DeputyVoteQueryError`, en 400 avec la liste des valeurs admises (`FamilyCode::ALL`, `for` | `against` | `abstention` | `not_voting`), comme `ReelQueryError`.
Why : APP-04 ; le use case reçoit des types du domaine.
Links : CU-03

### Nouveau port, nouveau champ `AppState`
Choix : `DeputyVoteRepository` (`PgDeputyVoteRepository`), champ `deputy_votes`.
Why : lectures croisées scrutins × député, sans rapport avec l'écriture des scrutins ; garder `ScrutinRepository` centré sur le scrutin.
Rejected : méthodes ajoutées à `ScrutinRepository` (11 méthodes déjà, ses fakes locaux à recompléter).
Links : CU-03, CU-04

## Test policy and scopes <!-- kit:test-policy -->

**Handler policy** : requête = faux dépôt alimenté, résultat vérifié. Jamais d'espion, de compteur ni d'assertion d'appel.

**IT regression scope** : `DATABASE_URL=<base jetable> cargo test --test deputy_votes_read_back -- --ignored`, plus `--test deputy_records_read_back -- --ignored` (même base de fiches).

**Global green scope** : `cargo test --lib` ; `cargo test --test deputy_votes_route`, `--test deputy_profile_route`, `--test write_routes_guard`, `--test reels_method_route`, `--test trial_reel_route` ; les suites IT ci-dessus.

**E2E** : omis — lectures sans cycle de vie.

## Code elements <!-- kit:code-elements -->

### Domain

**`MandatePeriods`** — _new_ (`src/domain/deputy_participation.rs`)
- `from_mandates(mandates: &[DeputyMandate], legislature: u16) -> Self` : une `MandatePeriod { took_office, ended: Option<NaiveDate>, end_cause: Option<String> }` par mandat de la législature ayant une prise de fonction, dans l'ordre chronologique. Un mandat sans prise de fonction publiée est écarté (hypothèse du plan).
- `periods(&self) -> &[MandatePeriod]`

**`LedgerEntry`** — _new_ : `date: NaiveDate`, `position: Option<VotePosition>`, `cause: Option<NonVotingCause>`. `position` vaut `None` quand le député n'est pas au décompte.

**`Participation`** — _new_
- `count(periods: &MandatePeriods, ledger: &[LedgerEntry]) -> Self` : Y = entrées dont la date est dans `[took_office, ended)`, plus celles du jour `ended` où le député figure (RM-06) ; un mandat sans fin couvre tout le registre. Une entrée couverte par deux périodes (fin et reprise le même jour) compte une seule fois. X = entrées de Y en `for`, `against` ou `abstention` (RM-05). Les non-votants de Y sont comptés par cause, et ceux sans cause sous `NotVotingCause::Unpublished`.
- `took_part() -> u32`, `held() -> u32`, `not_voting() -> &[(NotVotingCause, u32)]`
- `pub const PARTICIPATION_RULE: &str` : texte public de RM-05 et RM-06, en français, rendu avec chaque participation

**`NotVotingCause`** — _new_ : `Published(NonVotingCause)` | `Unpublished`

**`PublishedGroup`** — _new_ (`src/domain/deputy.rs`, partagé avec F3) : `Known { uid: GroupUid, label: Option<String> }` | `Unpublished`. `Known` sans libellé quand le groupe publié n'est pas (encore) dans le référentiel des groupes.

**`scrutin`** — réutilisés : `VotePosition::parse`, `scrutin_official_url`

### Application

**`DeputyVoteRepository`** — _new_ (`src/application/ports/deputy_vote_repository.rs`)
- `votes_of(&self, uid: &ActorUid, query: &DeputyVoteQuery) -> Result<DeputyVotePage, RepositoryError>` : votes de la législature, triés par date de scrutin décroissante puis par numéro de scrutin décroissant (en entier) (RM-07)
- `participation_ledger(&self, uid: &ActorUid, legislature: u16) -> Result<Vec<LedgerEntry>, RepositoryError>`

**`DeputyVoteQuery`** — _new_ (même fichier) : `new(legislature, page, per_page, family: Option<FamilyCode>, position: Option<VotePosition>)`. `per_page` est ramené à `1..=MAX_PER_PAGE` et `page` vaut au moins 1 (APP-05, bornes de `browse_dossiers.rs`) ; un filtre absent n'est pas un critère.

**`DeputyVote`** — _new_ : `scrutin_uid`, `number`, `legislature`, `date`, `subject`, `ballot_type_label`, `outcome_label`, `position: VotePosition`, `cause: Option<NonVotingCause>`, `by_delegation: bool`, `group: PublishedGroup`, `correction: Option<VoteCorrectionView { claimed_position, malfunction }>`

**`DeputyVotePage`** — _new_ : `items: Vec<DeputyVote>`, `total: i64`, `without_theme: Option<i64>` (présent seulement sous filtre de thème)

**`ListDeputyVotes<'a>`** — _new_ (`src/application/use_cases/list_deputy_votes.rs`)
- `new(profiles: &'a dyn DeputyProfileRepository, votes: &'a dyn DeputyVoteRepository, themes: &'a dyn ThemeRepository)`
- `execute(&self, uid: &str, query: DeputyVoteQuery) -> Result<Option<DeputyVotesView>, RepositoryError>` : uid blanc ou invalide, ou `load_profile` à `None`, donne `None` (RM-01, RM-02). Ensuite `votes_of`, puis `families_of_scrutins` sur les uid de la page.
- `DeputyVotesView` : `page: DeputyVotePage`, `families: HashMap<String, Vec<AssignedFamily>>`, `mandate_periods: MandatePeriods` (RM-09, toujours rendu)

**`GetDeputyParticipation<'a>`** — _new_ (`src/application/use_cases/get_deputy_participation.rs`)
- `new(profiles, votes)` ; `execute(&self, uid: &str) -> Result<Option<ParticipationView>, RepositoryError>`
- `ParticipationView` : `participation: Participation`, `mandate_periods: MandatePeriods`

**`InMemoryDeputyVoteRepository`** — _new_ (`src/application/use_cases/fakes/deputy_vote_repository.rs`) : `with_votes(uid, Vec<DeputyVote>)`, `with_ledger(uid, Vec<LedgerEntry>)` ; pagination et filtres appliqués en mémoire

### Infrastructure

**`PgDeputyVoteRepository`** — _new_ (`src/infrastructure/persistence/pg_deputy_vote_repository.rs`), `new(pool)`
- `votes_of` : `scrutin_votes` du député ⋈ `scrutins` (législature) ⟕ `parliamentary_groups` sur `scrutin_votes.group_uid` ⟕ `scrutin_vote_corrections` du député. Le filtre de famille reprend le prédicat de `pg_theme_repository.rs::families_of_scrutins`, et le filtre de position s'applique sur `position`. Tri par date décroissante, puis par numéro de scrutin décroissant comparé en entier. Puis une lecture de `total` et de `without_theme`.
- `participation_ledger` : `scrutins` de la législature ⟕ `scrutin_votes` du député ; `date`, `position`, `cause_code`

### Api

**`DeputyVoteListQuery`** — _new_ (`src/api/deputy_vote_dto.rs`) : `page`, `per_page`, `theme: Option<String>`, `position: Option<String>` ; `TryFrom<DeputyVoteListQuery> for DeputyVoteQuery` → `DeputyVoteQueryError::{UnknownTheme, UnknownPosition}`, dont le message liste les valeurs admises

**`DeputyVotesResponse`** — _new_
- `page`, `per_page`, `total`, `total_pages`
- `without_theme: Option<i64>`
- `coverage_note` : seuls les scrutins publics, les votes à main levée sont absents de la source
- `mandate_periods: Vec<MandatePeriodDto { took_office, ended, end_cause }>`
- `votes: Vec<DeputyVoteDto>`, chaque vote avec `scrutin_uid`, `number`, `date`, `subject`, `ballot_type_label`, `outcome_label`, `position`, `cause`, `by_delegation`, `group` (`uid`, `label`, `published`), `themes`, `correction` et `official_url` (RM-08)

**`DeputyParticipationResponse`** — _new_ : `took_part`, `held`, `not_voting: Vec<{ cause: Option<String>, count }>`, `rule` (`PARTICIPATION_RULE`), `coverage_note`, `mandate_periods`. Aucun autre champ (RM-13).

**`list_deputy_votes`**, **`get_deputy_participation`** — _new_ (`src/api/handlers/deputy_handlers.rs`) : `None` → `ApiError::not_found(DEPUTY_NOT_FOUND)` (RM-02) ; erreur de requête → `ApiError::bad_request`

**`AppState`** — _modified_ (`src/lib.rs`) : `deputy_votes: Arc<dyn DeputyVoteRepository>`

## Cycles

```json
{
 "declaratives": [
  "src/domain/mod.rs — after deputy; pub mod deputy_participation;",
  "src/application/ports/mod.rs — after deputy_profile_repository; pub mod deputy_vote_repository;",
  "src/application/use_cases/mod.rs — in alphabetical order; pub mod get_deputy_participation; pub mod list_deputy_votes;",
  "src/application/use_cases/fakes/mod.rs — after deputy_profile_repository; pub mod deputy_vote_repository;",
  "src/infrastructure/persistence/mod.rs — after pg_actor_repository, in alphabetical order; pub mod pg_deputy_vote_repository;",
  "src/api/mod.rs — after deputy_dto; pub mod deputy_vote_dto;"
 ],
 "cycles": [
  {
   "id": "C1", "wave": 1,
   "behaviour": "La participation compte les scrutins pris part sur ceux tenus pendant les périodes de mandat",
   "rmcu": "RM-05, RM-06, RM-09, RM-13 / CU-04",
   "steps": ["1. La participation compte X sur Y scrutins tenus pendant les périodes de mandat"],
   "level": "UT", "skill": "tests-unit-tests",
   "testClass": "deputy_participation", "fixture": "deputy_participation::tests",
   "methods": [
    "deputy_participation.should_count_in_y_a_scrutin_held_on_the_day_of_taking_office",
    "deputy_participation.should_leave_out_of_y_a_scrutin_held_between_two_mandate_periods",
    "deputy_participation.should_count_in_y_an_end_day_scrutin_when_the_deputy_appears_in_its_nominal_record",
    "deputy_participation.should_count_in_y_an_end_day_scrutin_when_the_deputy_appears_as_not_voting",
    "deputy_participation.should_leave_out_of_y_an_end_day_scrutin_when_the_deputy_is_absent_from_its_record",
    "deputy_participation.should_count_for_against_and_abstention_in_x_when_some_votes_are_delegated",
    "deputy_participation.should_count_not_voting_apart_by_cause_when_some_causes_are_unpublished",
    "deputy_participation.should_extend_an_ongoing_mandate_to_the_last_scrutin_of_the_ledger",
    "deputy_participation.should_count_zero_out_of_y_when_the_deputy_appears_in_no_nominal_record",
    "deputy_participation.should_count_a_scrutin_once_when_a_mandate_ends_and_resumes_on_its_day"
   ],
   "full": ["src/domain/deputy_participation.rs (to create)"],
   "bounded": ["src/domain/deputy.rs", "src/domain/scrutin.rs"],
   "observation": "Participation::took_part(), held(), not_voting() sur un registre posé",
   "scenarios": "Exemple de la spec : mandat du 2024-07-18 au 2024-10-21, scrutins les 17/07, 18/07, 20/10, 21/10 (député présent) et 21/10 (député absent) → Y = 3",
   "outOfScope": "lecture du registre en base (C2)",
   "toCreate": ["src/domain/deputy_participation.rs"],
   "production": ["src/domain/deputy_participation.rs"],
   "ripple": [], "boundedGreen": ["src/domain/deputy.rs", "src/domain/scrutin.rs"],
   "models": ["src/domain/deputy.rs — construction de DeputyMandate dans les tests inline (ligne 515)"]
  },
  {
   "id": "C2", "wave": 2,
   "behaviour": "Les votes d'un député et son registre de participation sont lus en base",
   "rmcu": "RM-04, RM-07, RM-10, RM-12 / CU-03, CU-04",
   "steps": ["2. Les votes d'un député sont lus en base avec le groupe publié au scrutin, filtrés par thème et position"],
   "level": "IT", "skill": "tests-unit-tests",
   "testClass": "deputy_votes_read_back", "fixture": "deputy_votes_read_back (pool, scrutins posés en 2095 sous un préfixe propre, remove_fixture)",
   "methods": [
    "deputy_votes_read_back.reads_back_votes_from_the_most_recent_with_the_group_published_in_each_scrutin",
    "deputy_votes_read_back.reads_back_group_unpublished_when_the_scrutin_gives_no_group_even_with_a_dated_membership",
    "deputy_votes_read_back.reads_back_a_known_group_without_label_when_the_group_registry_lacks_it",
    "deputy_votes_read_back.reads_back_a_not_voting_entry_with_its_published_cause",
    "deputy_votes_read_back.reads_back_the_correction_beside_the_vote_without_changing_its_position",
    "deputy_votes_read_back.keeps_only_votes_on_texts_of_the_theme_and_counts_those_without_theme",
    "deputy_votes_read_back.counts_votes_without_theme_under_the_position_filter",
    "deputy_votes_read_back.orders_scrutins_of_the_same_day_by_number_as_an_integer",
    "deputy_votes_read_back.reads_back_one_ledger_entry_per_scrutin_of_the_legislature"
   ],
   "full": ["tests/deputy_votes_read_back.rs (to create)"],
   "bounded": ["src/domain/deputy_participation.rs (to create)", "src/infrastructure/persistence/pg_theme_repository.rs"],
   "observation": "DeputyVotePage (ordre, group, correction, total, without_theme) ; Vec<LedgerEntry>",
   "scenarios": "Le registre lit toute la législature, et d'autres suites posent aussi des scrutins en 2095 : l'assertion du registre ne porte que sur les entrées dont l'uid de scrutin a le préfixe de la fixture.",
   "outOfScope": "use cases (C3)",
   "toCreate": ["src/application/ports/deputy_vote_repository.rs", "src/infrastructure/persistence/pg_deputy_vote_repository.rs"],
   "production": ["src/application/ports/deputy_vote_repository.rs", "src/infrastructure/persistence/pg_deputy_vote_repository.rs", "src/domain/deputy.rs"],
   "ripple": [], "boundedGreen": ["src/infrastructure/persistence/pg_theme_repository.rs", "src/infrastructure/persistence/pg_scrutin_repository.rs"],
   "models": ["tests/trial_reel_route.rs — scrutins posés en 2095 sous un préfixe propre, sur un vrai Postgres", "tests/deputy_records_read_back.rs — pool() et remove_fixture"]
  },
  {
   "id": "C3", "wave": 3,
   "behaviour": "Les votes et la participation d'un député de la législature sont rendus avec ses périodes de mandat",
   "rmcu": "RM-01, RM-02, RM-09 / CU-03, CU-04",
   "steps": ["3. Les votes et la participation d'un député de la législature sont rendus, un député sans vote recevant ses périodes de mandat"],
   "level": "UT", "skill": "tests-unit-tests",
   "testClass": "list_deputy_votes", "fixture": "list_deputy_votes::tests, get_deputy_participation::tests",
   "methods": [
    "list_deputy_votes.should_return_the_page_with_families_inherited_from_debated_texts_when_the_deputy_has_votes",
    "list_deputy_votes.should_return_an_empty_page_with_mandate_periods_and_end_causes_when_the_deputy_has_no_vote",
    "list_deputy_votes.should_return_none_when_the_uid_is_not_a_deputy_of_the_legislature",
    "get_deputy_participation.should_return_x_out_of_y_with_mandate_periods_when_the_deputy_is_of_the_legislature",
    "get_deputy_participation.should_return_none_when_the_uid_is_blank"
   ],
   "full": ["src/application/use_cases/list_deputy_votes.rs (to create)", "src/application/use_cases/get_deputy_participation.rs (to create)"],
   "bounded": ["src/application/ports/deputy_vote_repository.rs (to create)", "src/application/use_cases/fakes/deputy_profile_repository.rs", "src/application/use_cases/fakes/theme_repository.rs"],
   "observation": "Option<DeputyVotesView> et Option<ParticipationView> rendus",
   "outOfScope": "routes (C4)",
   "toCreate": ["src/application/use_cases/list_deputy_votes.rs", "src/application/use_cases/get_deputy_participation.rs", "src/application/use_cases/fakes/deputy_vote_repository.rs"],
   "production": ["src/application/use_cases/list_deputy_votes.rs", "src/application/use_cases/get_deputy_participation.rs", "src/application/use_cases/fakes/deputy_vote_repository.rs"],
   "ripple": [], "boundedGreen": ["src/application/use_cases/fakes/deputy_profile_repository.rs", "src/application/use_cases/fakes/theme_repository.rs"],
   "models": ["src/application/use_cases/get_deputy_profile.rs — new/execute sur le port des fiches", "src/application/use_cases/fakes/deputy_profile_repository.rs — forme d'un fake partagé"]
  },
  {
   "id": "C4", "wave": 4,
   "behaviour": "Les votes et la participation d'un député sont servis avec leurs liens officiels et sans taux",
   "rmcu": "RM-02, RM-08, RM-10, RM-13 / CU-03, CU-04",
   "steps": ["4. Les votes et la participation sont servis avec leurs liens officiels, sans taux ni rang"],
   "level": "contract", "skill": "tests-unit-tests",
   "testClass": "deputy_votes_route", "fixture": "deputy_votes_route (stubs des ports fiches, votes et thèmes ; state ; get)",
   "methods": [
    "deputy_votes_route.serves_votes_with_the_scrutin_official_url_the_published_group_and_the_position",
    "deputy_votes_route.serves_an_empty_list_beyond_the_last_page",
    "deputy_votes_route.refuses_an_unknown_theme_with_the_admitted_values",
    "deputy_votes_route.refuses_an_unknown_position_with_the_admitted_values",
    "deputy_votes_route.serves_participation_as_raw_counts_with_its_rule_and_no_rate_rank_or_score_field",
    "deputy_votes_route.answers_not_found_with_the_same_message_for_an_unknown_deputy_on_votes_and_participation"
   ],
   "full": ["tests/deputy_votes_route.rs (to create)"],
   "bounded": ["src/application/use_cases/list_deputy_votes.rs (to create)", "src/application/use_cases/get_deputy_participation.rs (to create)"],
   "observation": "statut HTTP et JSON : official_url = https://www.assemblee-nationale.fr/dyn/17/scrutins/<n>, group.published, total_pages, message 400, ensemble exact des clés de la participation, message 404 identique à DEPUTY_NOT_FOUND",
   "outOfScope": "initiatives (F3)",
   "toCreate": ["src/api/deputy_vote_dto.rs"],
   "production": ["src/api/deputy_vote_dto.rs", "src/api/handlers/deputy_handlers.rs", "src/api/routes.rs", "src/lib.rs", "src/main.rs"],
   "ripple": [
    "tests/deputy_profile_route.rs — state() renseigne deputy_votes",
    "tests/write_routes_guard.rs — state renseigne deputy_votes (PgDeputyVoteRepository sur le pool connect_lazy)",
    "tests/reels_method_route.rs — idem",
    "tests/trial_reel_route.rs — idem"
   ],
   "boundedGreen": ["src/api/deputy_dto.rs", "src/api/reel_dto.rs"],
   "models": ["tests/deputy_profile_route.rs — stub de port, state() et get(uri)", "src/api/reel_dto.rs — ReelQueryError et TryFrom de la requête"]
  }
 ]
}
```

## Assumptions <!-- kit:assumptions -->

_Vide à l'écriture du plan. Le run n'écrit jamais ici : ses décisions vont dans `## To validate` du rapport de run ; une décision qui change le périmètre va sous `## Decisions`._

| # | Assumption | To be validated by |
|---|------------|--------------------|
