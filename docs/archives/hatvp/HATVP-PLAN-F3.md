# HATVP-PLAN-F3 — Les déclarations des membres du Gouvernement — ✅ DONE (2026-12-26)

> Lot F3 du plan `HATVP-PLAN.md`. Spec : `todo/hatvp/SPEC-hatvp.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail des signatures ; **Cycles** les tests, les chemins exacts et l'ordre des cycles TDD.

## Intention <!-- kit:intent -->

Rattacher et montrer les déclarations d'intérêts des membres du Gouvernement (CU-01, CU-02). **RM** : RM-02 (exclusion), RM-04, RM-05, RM-08 | **CU** : CU-01, CU-02

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-02, DDD-04, DDD-05, DDD-08, DDD-09, DDD-10, DDD-11, APP-01, APP-04, PERF-01 |
| Owning aggregate | `DeclarantRecord` ; `DeclarationPlan` porte la règle de nom |
| Invariants | RM-04 : rattachement seulement si une et une seule personne correspond et si le dépôt suit sa première nomination ; RM-02 : `dsp` et `dspm` restent inconnus de `DeclarationKind::parse`, aussi pour un ministre |
| Consistency | même transaction que F1 |
| Events | N/A — instantané écrit tel quel |
| Access cost | 1 lecture de plus en base (`load_government_history`) ; HATVP : au plus un contenu de plus par membre, une fois par jour |

## Décisions <!-- kit:decisions -->

### Première nomination lue dans la composition des gouvernements
Choix : `since` d'un membre = plus ancien début de ses fonctions dans `GovernmentHistory`, même antérieur à la législature.
Pourquoi : RM-04 ; un gouvernement encore en fonction à l'ouverture y figure avec son début réel.
Rejeté : ouverture de la législature (écarterait à tort un dépôt antérieur d'un ministre resté en poste).
Links : RM-04

### Noms comparés en entier
Choix : `is_same_full_name` (F1), égalité du prénom et du nom complets, table des noms différents comprise.
Pourquoi : RM-04 ; `is_same_person` accepterait « Marie-Claude Dupont » pour « Claude Dupont ».
Rejeté : réutiliser `is_same_person` (inclusion de mots, faite pour un article de décret).
Links : RM-04

- Rubrique des collaborateurs omise pour un membre du Gouvernement : son formulaire ne la demande pas (vide dans les 62 déclarations publiées le 26/12/2026).
- `Declarations` est remonté à chaque personne dans le tiroir (`key` sur l'identifiant) : le choix de qualité ne suit pas les liens « Avant » et « Après ».
- Le patrimoine n'est ni lu ni signalé comme manquant : une phrase et un lien « Patrimoine : voir le site de la HATVP », sur la seule qualité de membre du Gouvernement (RM-02).
- Le contrôle de chute reste mesuré sur les députés : un remaniement change la moitié des membres sans que la liste soit suspecte.

### Fichiers hors lot
Présents au démarrage du lot, à isoler au commit : `.opencode/.gitignore`, `opencode.json`.

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : comme F1 et F2 ; noms de personnes inventés.

**Périmètre de non-régression** : `cargo test --lib declaration`, `cargo test --lib government`, `cargo test --lib refresh_all`, `cargo test --test actor_declarations_route`.

**Vert global** : `cargo test --locked` ; `cd frontend && node --experimental-strip-types --test tests/declarations.test.mjs && npm run lint && npm run build`.

**E2E** : omis — aucune opération enchaînée par un utilisateur.

Integration test waiver: aucun changement de persistance, la qualité `government_member` est écrite et relue par la suite de F1.

## Éléments de code <!-- kit:code-elements -->

### Domaine

**`src/domain/declaration_listing.rs`** — _modifié_
- `ListedDeclaration::from_listing` accepte la qualité `gouvernement` pour les seules natures d'intérêts
- `DeclarationPlan::from_listing` : pour `GovernmentMember`, rapprochement par `is_same_full_name` ; un membre dont la seule déclaration reste non rattachée a `is_carried()` faux
- `UnattachedReason` : `SharedName`, `BeforeAppointment` en plus

**`src/domain/interest_declaration.rs`** — _modifié_ : `from_raw` omet la rubrique des collaborateurs pour `GovernmentMember`

### Application

**`RefreshInterestDeclarations`** — _modifié_ : `new(..., actors: &dyn ActorRepository, ...)` ; déclarants = députés et membres de `load_government_history()`

### Front

**`frontend/src/lib/declarations.ts`** — _modifié_ : `capacityChoices(declarations)`, `wealthPointer(capacity)`
**`Declarations`** — _modifié_ : choix « Comme député » / « Comme membre du Gouvernement » quand les deux existent, ouvert sur la qualité de la page
**`GovernmentMemberSheet`** — _modifié_ : section « Déclaré à la HATVP » avant « Sources et limites »

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Une déclaration de membre du Gouvernement est rattachée à la seule personne qui porte ce nom complet et déjà nommée à la date du dépôt",
   "rmcu": "RM-04, RM-05 / CU-01",
   "steps": ["1. Une déclaration de ministre est rattachée par un nom complet unique, sinon listée"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "declaration_listing::tests, interest_declaration::tests",
   "fixture": "valeurs construites en ligne",
   "methods": ["declaration_listing.should_attach_a_member_declaration_by_full_name_ignoring_case_accents_and_hyphens", "declaration_listing.should_not_attach_a_member_declaration_when_two_members_share_the_name", "declaration_listing.should_not_attach_a_member_declaration_deposited_before_the_first_appointment", "declaration_listing.should_accept_a_member_appointed_before_the_legislature_and_still_in_office", "declaration_listing.should_keep_deputy_and_member_declarations_of_a_person_apart", "declaration_listing.should_never_list_the_wealth_declaration_of_a_member", "declaration_listing.should_not_attach_a_longer_name_that_contains_a_member_name", "declaration_listing.should_mark_a_member_whose_only_declaration_is_unattached_as_not_carried", "interest_declaration.should_leave_out_the_collaborator_section_of_a_government_member"],
   "full": ["src/domain/declaration_listing.rs (nouveau, créé en F1)", "src/domain/interest_declaration.rs (nouveau, créé en F1)"],
   "bounded": ["src/domain/government.rs", "src/domain/government_decree.rs"],
   "observation": "DeclarationPlan pour la qualité GovernmentMember ; unattached avec UnattachedReason",
   "outOfScope": "patrimoine des ministres (RM-02)",
   "toCreate": [],
   "production": ["src/domain/declaration_listing.rs (nouveau, créé en F1)", "src/domain/interest_declaration.rs (nouveau, créé en F1)"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/domain/government.rs — appointees_without_membership, écarts entre deux listes de personnes"]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "L'ingestion conserve aussi les déclarations des membres des gouvernements de la législature",
   "rmcu": "RM-02, RM-04 / CU-01",
   "steps": ["1. Une déclaration de ministre est rattachée par un nom complet unique, sinon listée"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "refresh_interest_declarations::tests",
   "fixture": "doublures de interest_declaration_fakes.rs",
   "methods": ["refresh_interest_declarations.should_store_the_declaration_of_a_government_member", "refresh_interest_declarations.should_store_one_record_per_capacity_for_a_deputy_who_became_minister", "refresh_interest_declarations.should_never_ask_for_the_wealth_document_of_a_member", "refresh_interest_declarations.should_measure_a_shrunken_listing_on_deputies_only"],
   "full": ["src/application/use_cases/refresh_interest_declarations.rs (nouveau, créé en F1)", "src/application/use_cases/interest_declaration_fakes.rs (nouveau, créé en F1)"],
   "bounded": ["src/domain/declaration_listing.rs (nouveau, créé en F1)", "src/application/ports/actor_repository.rs"],
   "observation": "instantané en mémoire : deux qualités ; documents demandés",
   "outOfScope": "affichage (C3)",
   "toCreate": [],
   "production": ["src/application/use_cases/refresh_interest_declarations.rs (nouveau, créé en F1)", "src/application/use_cases/interest_declaration_fakes.rs (nouveau, créé en F1)"],
   "ripple": ["src/application/use_cases/refresh_all.rs — passe aussi le référentiel des acteurs", "src/api/handlers/declaration_handlers.rs (nouveau, créé en F1) — passe aussi le référentiel des acteurs"],
   "boundedGreen": [],
   "models": ["src/application/use_cases/refresh_government_decrees.rs — lit GovernmentHistory par ActorRepository"]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "La fiche d'un membre du Gouvernement porte sa section, et une personne aux deux qualités choisit l'une ou l'autre sur ses deux fiches",
   "rmcu": "RM-02, RM-08 / CU-02",
   "steps": ["2. La fiche d'un membre du Gouvernement montre ses déclarations, une section par qualité"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "declarations",
   "fixture": "réponses JSON construites en ligne",
   "methods": ["declarations.should_offer_one_choice_per_capacity_when_a_person_has_both", "declarations.should_open_on_the_capacity_of_the_page", "declarations.should_point_to_the_hatvp_for_the_wealth_of_a_member_only"],
   "full": ["frontend/tests/declarations.test.mjs (nouveau, créé en F2)"],
   "bounded": ["frontend/src/components/government/GovernmentMemberSheet.tsx"],
   "observation": "choix de qualité et renvoi vers la HATVP rendus par frontend/src/lib/declarations.ts ; écran contrôlé contre la maquette du tiroir",
   "scenarios": "commande : cd frontend && node --experimental-strip-types --test tests/declarations.test.mjs",
   "outOfScope": "reprise du patrimoine (RM-02)",
   "toCreate": [],
   "production": ["frontend/src/lib/declarations.ts (nouveau, créé en F2)", "frontend/src/components/declarations/Declarations.tsx (nouveau, créé en F2)", "frontend/src/components/government/GovernmentMemberSheet.tsx"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["frontend/src/components/government/GovernmentMemberSheet.tsx — sections du tiroir"]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|-----------|---------------|
| H1 | Le tiroir d'un membre du Gouvernement reprend la liste de rubriques fermées de l'onglet ; aucun cadre n'existe encore | Pierre Belin, sur maquette, avant de lancer F3 |
