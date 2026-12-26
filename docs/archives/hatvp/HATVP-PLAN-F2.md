# HATVP-PLAN-F2 — Le lecteur consulte l'onglet Déclarations d'un député — ✅ DONE (2026-12-26)

> Lot F2 du plan `HATVP-PLAN.md`. Spec : `todo/hatvp/SPEC-hatvp.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail des signatures ; **Cycles** les tests, les chemins exacts et l'ordre des cycles TDD.

## Intention <!-- kit:intent -->

Montrer ce que le député a déclaré, rubrique par rubrique, avec sa source (CU-02). **RM** : RM-05, RM-07, RM-08, RM-09, RM-10 | **CU** : CU-02

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-10, DDD-11, APP-01, APP-02, APP-04, APP-05, PERF-01 |
| Owning aggregate | aucun modifié ; lecture de `DeclarantRecord` |
| Invariants | RM-10 : ensemble exact de clés de la réponse, sans compte ni total ; RM-08 : date de dépôt et lien au niveau de chaque déclaration, répétés par l'écran sous chaque rubrique |
| Consistency | lecture seule |
| Events | N/A — lecture seule |
| Access cost | 1 lecture par clé, au plus deux lignes |

## Décisions <!-- kit:decisions -->

### Une adresse par personne, pas par fiche
Choix : `GET /api/acteurs/{uid}/declarations`, au plus une entrée par qualité ; liste vide si rien n'a été lu ou si l'identifiant est inconnu.
Pourquoi : spec CU-02 — les deux qualités paraissent sur les deux fiches ; F3 n'ajoute aucune route.
Rejeté : champ ajouté à `/api/deputes/{uid}` (alourdit chaque fiche de 100 ko au pire pour un onglet) ; deux routes jumelles.
Links : CU-02, RM-08

### Rubriques en `<details>` natif
Choix : un `<details>` fermé par rubrique, un second niveau pour le détail d'une fonction dirigeante ; une rubrique néant ou vide n'est pas un `<details>`.
Pourquoi : D-04 ; motif déjà employé par « Sources et limites », clavier et lecteurs d'écran compris.
Rejeté : composant accordéon maison.
Links : D-04

### Tests du front par le lanceur de Node
Choix : la logique d'affichage vit dans `frontend/src/lib/declarations.ts`, testée comme `budget-flow` ; les composants sont vérifiés par lint, build et comparaison aux cadres `hatvp-*`.
Pourquoi : le dépôt n'a pas de bibliothèque de test de composants, et ce lot n'en justifie pas une.
Links : CU-02

- Signes « € » et « % » ajoutés par l'écran seulement quand la valeur est un nombre nu ; un texte libre (« 100 € », « / ») reste tel quel (RM-09).
- La HATVP entre dans « Sources, toutes publiques » de la fiche, dans « Les sources » de Comprendre et au §10 de `AGENTS.md` ; aucune autre section ne bouge.
- La phrase « Les déclarations d'intérêts de la HATVP ne sont pas reprises par ce site. » devient « Le patrimoine des députés n'est consultable qu'en préfecture : ce site n'en publie rien. »
- Aucun fichier existant du front n'est reformaté (pas de Prettier dans le dépôt).

### Fichiers hors lot
Présents au démarrage du lot, à isoler au commit : `.opencode/.gitignore`, `opencode.json`.

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : JSON observé en entier, clés comprises ; doublures écrites à la main.

**Périmètre de non-régression** : `cargo test --lib declaration`, `cargo test --test actor_declarations_route --test deputy_profile_route`.

**Vert global** : `cargo test --locked` ; `cd frontend && node --experimental-strip-types --test tests/declarations.test.mjs && npm run lint && npm run build`.

**E2E** : omis — une seule lecture.

## Éléments de code <!-- kit:code-elements -->

### Application

**`GetActorDeclarations`** (`src/application/use_cases/get_actor_declarations.rs`) — _nouveau_ : `new(repository)`, `execute(&self, uid: &str) -> Result<Vec<DeclarantRecord>, RepositoryError>` ; identifiant blanc → liste vide

### API

**`DeclarationsResponse`** (`src/api/declaration_dto.rs`) — _nouveau_ : `source`, `licence`, `directory_url`, `declarations[]`
- `DeclarationDto` : `capacity`, `state` (`published`, `nothing_published`, `not_carried`), `kind_label`, `deposited_on`, `page_url` (page de la personne, cible du lien affiché), `document_url` (document publié), `pending_since`, `sections[]`
- `DeclarationSectionDto` : `code`, `label`, `state` (`entries`, `declared_nothing`, `left_blank`), `notice`, `entries[]` ; `notice` des collaborateurs : « Ce site ne reprend pas le nom des collaborateurs. Il figure dans la déclaration publiée par la HATVP. » ; du conjoint : « La HATVP ne publie pas le nom du conjoint. »
- `DeclaredEntryDto` : `title`, `detail`, `comment`, `start`, `end`, `kept`, `remuneration` (`basis`, `years[]`), `holding` ; textes à l'identique, marqueur d'occultation compris

**`get_actor_declarations`** — `GET /api/acteurs/{uid}/declarations` → 200

### Front

**`frontend/src/lib/declarations.ts`** — _nouveau_ : `splitWithheld(text)`, `withUnit(value, unit)`, `stateTitle(declaration)`, `isOpenable(section)`, `shownDeclaration(declarations, capacity)`
**`Declarations`** (`frontend/src/components/declarations/Declarations.tsx`) — props `{ uid, capacity }` ; en-tête, états, liste des rubriques
**`DeclarationSection`** — une rubrique et ses lignes ; rappel « Déclaré à la HATVP le … » et lien
**`DeputyDetailPage`** — _modifié_ : onglet `declarations` (`?onglet=declarations`), phrase des limites

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Les déclarations d'une personne sont rendues avec leur état, leur source et leurs rubriques, sans aucun total",
   "rmcu": "RM-05, RM-07, RM-08, RM-09, RM-10 / CU-02",
   "steps": ["1. L'API rend les déclarations d'une personne et leur état"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "get_actor_declarations::tests, declaration_dto::tests",
   "fixture": "doublures de interest_declaration_fakes.rs",
   "methods": ["get_actor_declarations.should_return_the_records_of_the_person", "get_actor_declarations.should_return_nothing_for_a_blank_identifier", "declaration_dto.should_give_the_deposit_date_the_kind_and_the_hatvp_link", "declaration_dto.should_list_the_nine_sections_in_order_with_their_state", "declaration_dto.should_say_that_collaborator_names_are_not_carried", "declaration_dto.should_give_the_waiting_deposit_date", "declaration_dto.should_tell_nothing_published_from_not_carried", "declaration_dto.should_hold_no_count_total_nor_rank", "declaration_dto.should_carry_each_entry_as_declared", "declaration_dto.should_say_that_the_hatvp_withholds_the_spouse_name"],
   "full": ["src/application/use_cases/get_actor_declarations.rs (to create)", "src/api/declaration_dto.rs (to create)"],
   "bounded": ["src/domain/interest_declaration.rs (nouveau, créé en F1)", "src/application/use_cases/interest_declaration_fakes.rs (nouveau, créé en F1)"],
   "observation": "serde_json::Value de DeclarationsResponse, ensemble exact de clés",
   "outOfScope": "route (C2)",
   "toCreate": ["src/application/use_cases/get_actor_declarations.rs", "src/api/declaration_dto.rs"],
   "production": ["src/application/use_cases/get_actor_declarations.rs", "src/application/use_cases/mod.rs", "src/api/declaration_dto.rs", "src/api/mod.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/application/use_cases/get_deputy_profile.rs — lecture par identifiant", "src/api/freshness_dto.rs — DTO testé en ligne"]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "L'adresse des déclarations d'une personne répond en JSON, vide quand rien n'a été lu",
   "rmcu": "RM-08, RM-10 / CU-02",
   "steps": ["1. L'API rend les déclarations d'une personne et leur état"],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "actor_declarations_route",
   "fixture": "pool connect_lazy, dépôt de déclarations doublé",
   "methods": ["actor_declarations_route.serves_the_declarations_of_a_person_as_json", "actor_declarations_route.serves_an_empty_list_when_the_source_was_never_read", "actor_declarations_route.answers_a_generic_error_when_the_store_fails"],
   "full": ["tests/actor_declarations_route.rs (to create)"],
   "bounded": ["src/api/declaration_dto.rs (nouveau, créé en C1)", "src/lib.rs"],
   "observation": "statut et corps JSON de GET /api/acteurs/{uid}/declarations",
   "outOfScope": "affichage (C3)",
   "toCreate": [],
   "production": ["src/api/handlers/declaration_handlers.rs (nouveau, créé en F1)", "src/api/routes.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["tests/deputy_profile_route.rs — état d'application à un seul port doublé"]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "L'onglet Déclarations ouvre une liste de rubriques fermées et dit chaque état avec les mots de la spec",
   "rmcu": "RM-08, RM-09, RM-10 / CU-02",
   "steps": ["2. L'onglet Déclarations liste les rubriques fermées et montre chaque état"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "declarations",
   "fixture": "réponses JSON construites en ligne",
   "methods": ["declarations.should_split_a_text_around_the_withheld_marker", "declarations.should_add_the_unit_only_to_a_bare_number", "declarations.should_title_each_state_with_the_words_of_the_spec", "declarations.should_mark_empty_and_blank_sections_without_a_way_to_open_them", "declarations.should_treat_an_empty_answer_as_not_carried"],
   "full": ["frontend/tests/declarations.test.mjs (to create)"],
   "bounded": ["frontend/tests/budget-flow.test.mjs"],
   "observation": "valeurs rendues par frontend/src/lib/declarations.ts ; écran contrôlé contre les cadres hatvp-* du canevas",
   "scenarios": "commande : cd frontend && node --experimental-strip-types --test tests/declarations.test.mjs",
   "outOfScope": "fiche d'un membre du Gouvernement (F3)",
   "toCreate": ["frontend/src/lib/declarations.ts", "frontend/src/types/declarations.ts", "frontend/src/components/declarations/Declarations.tsx", "frontend/src/components/declarations/DeclarationSection.tsx"],
   "production": ["frontend/src/lib/declarations.ts", "frontend/src/types/declarations.ts", "frontend/src/components/declarations/Declarations.tsx", "frontend/src/components/declarations/DeclarationSection.tsx", "frontend/src/pages/DeputyDetailPage.tsx", "AGENTS.md", "frontend/src/content/comprendre.ts"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["frontend/tests/budget-flow.test.mjs — test node sans dépendance", "frontend/src/components/deputies/DeputyInitiatives.tsx — onglet qui charge sa propre donnée"]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|-----------|---------------|
| H1 | Les quatre cadres `hatvp-*` du canevas sont la référence d'écran | validé par Pierre Belin le 26/12/2026 (D-04) |
