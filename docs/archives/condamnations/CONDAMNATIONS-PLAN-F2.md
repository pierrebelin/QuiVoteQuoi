# CONDAMNATIONS-PLAN-F2 — Publication et retrait — ✅ DONE (2026-12-30)

> Lot F2 du plan `CONDAMNATIONS-PLAN.md`. Spec : `todo/condamnations/SPEC-condamnations.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** donne les signatures ; **Cycles** les tests, les chemins exacts et l'ordre.

## Intention <!-- kit:intent -->

Le mainteneur publie une entrée contrôlée contre ses sources, et fait disparaître celle qui n'a plus à figurer. **RM** : RM-01, RM-02, RM-04, RM-09, RM-11, RM-12 | **CU** : CU-02, CU-04

## Conception <!-- kit:design -->

| Point | Décision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-02, DDD-03, DDD-04, DDD-08, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-03, APP-04, APP-05, PERF-01 |
| Agrégat | `Conviction` ; la trace est une valeur produite par l'agrégat, écrite avec lui |
| Invariants | pas de version publiée sans les trois confirmations de la révision relue (RM-01, RM-02, RM-04) ; « hors périmètre » seulement si aucune fiche ne reste (RM-12) |
| Cohérence | publication : une entrée ; retrait : effacement et trace dans la même transaction |
| Événements | N/A — le dépôt écrit l'état |
| Coût d'accès | publication : 2 lectures, 1 écriture ; retrait : 2 lectures, 1 transaction |

## Décisions <!-- kit:decisions -->

### ADR-016 — Un retrait efface vraiment, la trace ne pointe vers rien
Choix : `DELETE` de l'entrée et de ses versions ; `conviction_traces` ne porte que nature, motif et date, sans identifiant d'entrée ; aucun contenu d'entrée dans les journaux applicatifs
Pourquoi : la charte (§8.4) interdit de rappeler l'information retirée, et le récap n'a besoin que du motif et de la date
Écarté : masquage par un état « retirée » (l'information subsiste) ; identifiant gardé sur la trace (il permettrait de rapprocher la trace d'une copie ancienne)
Conséquences : aucun historique des versions n'est possible. La base n'est pas sauvegardée au 29/12/2026 ; si une sauvegarde est mise en place, elle exclut les données des trois tables du registre, ou toute restauration remet chaque entrée en brouillon avant réouverture du site, car la trace ne dit pas laquelle avait été retirée
Liens : T2, RM-09, CU-04

### La publication vise la révision relue
Choix : la demande de publication porte la révision affichée ; une autre révision est refusée
Pourquoi : un brouillon modifié dans un autre onglet serait publié sans avoir été relu
Écarté : publier la dernière version sans contrôle (relecture contournée)
Liens : CU-02, RM-02

- Les trois confirmations sont trois champs distincts, faux par défaut : un point oublié vaut refus, et le refus nomme le point.
- Première publication et vérification prennent la date du jour à Paris.
- La règle de sauvegarde est versionnée dans le commentaire de la migration (F1) ; `todo/`, ignoré par Git, n'en garde qu'une copie : la phrase de `todo/SPEC-DEPLOIEMENT.md` sur les sauvegardes « opérées séparément sur le VPS » y est remplacée par l'état déclaré le 29/12/2026 et par cette règle.

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : cas d'usage testés en ligne avec `InMemoryConvictions`, qui garde les traces reçues ; dépôt testé sur Postgres jetable (`#[ignore]`), traces lues en SQL puisqu'aucune lecture n'est livrée dans ce lot ; routes testées par requête HTTP.

**Périmètre de non-régression** : `cargo test --lib convict` ; `cargo test --test conviction_admin_route --test write_routes_guard` ; `cargo test --test conviction_read_back -- --ignored --test-threads=1`.

**Vert global** : `cargo test --locked` ; `cargo clippy --all-targets -- -D warnings` ; `cd frontend && npm run lint && npm run build`. Autres tests ignorés non joués : réseau ou base, hors du lot.

**E2E** : omis, l'enchaînement publication puis retrait est couvert par `conviction_read_back`.

## Éléments de code <!-- kit:code-elements -->

### Domaine

**`Review`** — _nouveau_ (`src/domain/conviction.rs`) : `{ definitive: bool, sources_name_person: bool, right_person: bool, revision: u32, reviewer: String }`

**`WithdrawalReason`** — _nouveau_ (`src/domain/conviction_trace.rs`) : `Rehabilitation`, `Amnesty`, `Annulment`, `Error`, `SourceUnavailable`, `OutOfScope` ; `as_str`, `parse`

**`ConvictionTrace`** — _nouveau_ (`src/domain/conviction_trace.rs`) : `Withdrawn { reason, on }` ; F3 ajoute `Corrected { on }`

**`Conviction`** — _modifié_
- `publish(Review, fiches: &[Fiche], today) -> Result<(), ConvictionError>` : trois points confirmés, révision égale, relecteur nommé, une fiche au moins → version publiée, brouillon vidé, `first_published_on` et `verified_on` au jour
- `withdraw(&self, WithdrawalReason, fiches: &[Fiche], today) -> Result<ConvictionTrace, ConvictionError>` : entrée publiée ; `OutOfScope` refusé tant qu'une fiche existe
- `ConvictionError` gagne `Unconfirmed` (champ du point), `MissingReviewer` (champ `reviewer`), `StaleReview`, `NoDraft`, `NotPublished`, `StillHasAFiche`

### Application

**`PublishConviction`** — _nouveau_ ; `execute(ConvictionId, Review, today) -> Result<(), PublishConvictionError>` : `load`, `fiches_of`, `publish`, `save`

**`WithdrawConviction`** — _nouveau_ ; `execute(ConvictionId, WithdrawalReason, today) -> Result<(), WithdrawConvictionError>` : `load`, `fiches_of`, `withdraw`, dépôt `withdraw`

**`ConvictionRepository`** — _modifié_ : `withdraw(ConvictionId, &ConvictionTrace)` : efface l'entrée, correction en attente comprise, et écrit la trace dans une transaction ; erreur si l'entrée n'existe plus, sans écrire de trace

### Infrastructure

**`PgConvictionRepository`** — _modifié_ : `withdraw` ; `save` écrit la version publiée

### API

**`conviction_handlers`** — _modifié_, dans `write_routes`
- `POST /api/admin/condamnations/{id}/publication` ← `PublishConvictionRequest { definitive, sources_name_person, right_person, revision, reviewer }` → 204
- `POST /api/admin/condamnations/{id}/retrait` ← `WithdrawConvictionRequest { reason }` → 204
- refus du domaine et motif inconnu 400, entrée absente 404

### Front

**`ConvictionReview`** — _nouveau_ (`frontend/src/components/convictions/ConvictionReview.tsx`) : contenu saisi, liens vers les sources, la fiche et l'élément Wikidata, trois cases séparées, nom du relecteur

**`ConvictionWithdrawal`** — _nouveau_ (`frontend/src/components/convictions/ConvictionWithdrawal.tsx`) : motif, avertissement d'effacement irréversible, confirmation

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Un brouillon relu et confirmé sur ses trois points devient une entrée publiée",
   "rmcu": "RM-01, RM-02, RM-04 / CU-02",
   "steps": ["1. Un brouillon n'est publié qu'après trois confirmations séparées de la version relue"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "publish_conviction::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["publish_conviction.publishes_a_reviewed_draft_verified_today", "publish_conviction.records_the_reviewer_and_the_first_publication_date", "publish_conviction.refuses_when_the_conviction_is_not_confirmed_final", "publish_conviction.refuses_when_the_sources_are_not_confirmed", "publish_conviction.refuses_when_the_person_is_not_confirmed", "publish_conviction.refuses_a_review_of_an_older_revision", "publish_conviction.refuses_a_review_without_a_reviewer", "publish_conviction.refuses_a_person_who_lost_every_fiche", "publish_conviction.refuses_an_entry_without_a_draft", "publish_conviction.keeps_the_draft_after_a_refusal", "publish_conviction.fails_not_found_for_an_unknown_entry"],
   "full": ["src/application/use_cases/publish_conviction.rs (to create)"],
   "bounded": ["src/application/use_cases/conviction_fakes.rs (nouveau, créé en F1)", "src/domain/convicted_person.rs (nouveau, créé en F1)"],
   "observation": "version publiée et brouillon relus dans InMemoryConvictions ; erreur et son champ",
   "outOfScope": "publication d'une correction (F3)",
   "toCreate": ["src/application/use_cases/publish_conviction.rs"],
   "production": ["src/application/use_cases/publish_conviction.rs", "src/application/use_cases/mod.rs", "src/domain/conviction.rs (nouveau, créé en F1)", "src/domain/conviction_record.rs (nouveau, créé en F1)"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/application/use_cases/arbitrate_theme.rs — décision humaine datée et signée"]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Une entrée publiée se retire avec un motif admis et ne laisse qu'une trace",
   "rmcu": "RM-09, RM-12 / CU-04",
   "steps": ["2. Une entrée retirée disparaît entièrement, seule reste une trace anonyme"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "withdraw_conviction::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["withdraw_conviction.erases_the_entry_and_keeps_the_date_and_reason", "withdraw_conviction.accepts_out_of_scope_when_no_fiche_remains", "withdraw_conviction.refuses_out_of_scope_while_a_fiche_remains", "withdraw_conviction.refuses_an_entry_never_published", "withdraw_conviction.fails_not_found_for_an_unknown_entry"],
   "full": ["src/application/use_cases/withdraw_conviction.rs (to create)"],
   "bounded": ["src/application/use_cases/publish_conviction.rs (nouveau, créé en C1)"],
   "observation": "entrées et traces restantes dans InMemoryConvictions",
   "outOfScope": "effacement en base (C3)",
   "toCreate": ["src/application/use_cases/withdraw_conviction.rs", "src/domain/conviction_trace.rs"],
   "production": ["src/application/use_cases/withdraw_conviction.rs", "src/application/use_cases/mod.rs", "src/domain/conviction_trace.rs", "src/domain/mod.rs", "src/domain/conviction.rs (nouveau, créé en F1)", "src/domain/conviction_record.rs (nouveau, créé en F1)", "src/application/ports/conviction_repository.rs (nouveau, créé en F1)"],
   "ripple": ["src/application/use_cases/conviction_fakes.rs (nouveau, créé en F1) — méthode withdraw et traces gardées", "src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1) — méthode withdraw rendant une erreur explicite, remplie en C3", "tests/conviction_admin_route.rs (nouveau, créé en F1) — méthode withdraw du double"],
   "boundedGreen": [],
   "models": ["src/application/use_cases/arbitrate_theme.rs — décision humaine avec motif"]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "La base garde une entrée publiée telle quelle, et plus rien d'elle après son retrait",
   "rmcu": "RM-09 / CU-02, CU-04",
   "steps": ["1. Un brouillon n'est publié qu'après trois confirmations séparées de la version relue", "2. Une entrée retirée disparaît entièrement, seule reste une trace anonyme"],
   "level": "IT",
   "skill": "tests-integration-tests",
   "testClass": "conviction_read_back",
   "fixture": "Postgres jetable, acteurs et candidature fictifs",
   "methods": ["conviction_read_back.reads_a_published_entry_back_as_written", "conviction_read_back.leaves_only_the_kind_reason_and_date_of_a_withdrawal", "conviction_read_back.writes_no_trace_when_the_entry_is_already_gone"],
   "full": ["tests/conviction_read_back.rs (nouveau, créé en F1)"],
   "bounded": ["src/application/ports/conviction_repository.rs (nouveau, créé en F1)", "src/domain/conviction_trace.rs (nouveau, créé en C2)"],
   "observation": "entrée relue ; lignes des trois tables lues en SQL après retrait",
   "scenarios": "leaves_only_the_kind_reason_and_date : la ligne entière de conviction_traces est comparée en JSON, clé id exceptée, pour qu'une colonne ajoutée fasse échouer le test",
   "outOfScope": "trace de correction (F3)",
   "toCreate": [],
   "production": ["src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1)", "todo/SPEC-DEPLOIEMENT.md"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/infrastructure/persistence/pg_interest_declaration_repository.rs — transaction de remplacement"]
  },
  {
   "id": "C4",
   "wave": 4,
   "behaviour": "Les routes de publication et de retrait n'obéissent qu'au mainteneur authentifié",
   "rmcu": "RM-01, RM-11, RM-12 / CU-02, CU-04",
   "steps": ["3. Le mainteneur publie et retire depuis l'écran d'administration"],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "conviction_admin_route",
   "fixture": "application montée avec un dépôt de condamnations doublé",
   "methods": ["conviction_admin_route.publishes_a_draft_confirmed_on_the_three_points", "conviction_admin_route.refuses_a_publication_naming_the_unconfirmed_point", "conviction_admin_route.withdraws_a_published_entry", "conviction_admin_route.refuses_a_withdrawal_without_an_admitted_reason"],
   "full": ["tests/conviction_admin_route.rs (nouveau, créé en F1)"],
   "bounded": [],
   "observation": "statut et corps ; état du double après l'appel",
   "outOfScope": "correction, vérification et rappel (F3)",
   "toCreate": ["frontend/src/components/convictions/ConvictionReview.tsx", "frontend/src/components/convictions/ConvictionWithdrawal.tsx"],
   "production": ["src/api/handlers/conviction_handlers.rs (nouveau, créé en F1)", "src/api/conviction_dto.rs (nouveau, créé en F1)", "src/api/routes.rs", "frontend/src/types/convictions.ts", "frontend/src/components/convictions/ConvictionReview.tsx", "frontend/src/components/convictions/ConvictionWithdrawal.tsx", "frontend/src/pages/ConvictionAdminPage.tsx (nouveau, créé en F1)"],
   "ripple": [],
   "boundedGreen": ["src/application/use_cases/publish_conviction.rs (nouveau, créé en C1)", "src/application/use_cases/withdraw_conviction.rs (nouveau, créé en C2)"],
   "models": ["frontend/src/pages/ThemeArbitrationPage.tsx — décision d'administration envoyée avec le jeton"]
  },
  {
   "id": "C5",
   "wave": 5,
   "behaviour": "Les routes de publication et de retrait sont fermées sans jeton du jour",
   "rmcu": "RM-11 / CU-02, CU-04",
   "steps": ["3. Le mainteneur publie et retire depuis l'écran d'administration"],
   "guard": true,
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "write_routes_guard",
   "fixture": "guarded_router existant",
   "methods": ["write_routes_guard.every_write_route_requires_a_token", "write_routes_guard.a_stale_token_passes_no_write_route"],
   "full": ["tests/write_routes_guard.rs"],
   "bounded": ["src/api/routes.rs"],
   "observation": "401 sans jeton et avec un jeton périmé",
   "scenarios": "WRITE_ROUTES reçoit /api/admin/condamnations/1/publication et /api/admin/condamnations/1/retrait ; verte d'emblée, les routes étant déjà sous la garde",
   "outOfScope": "comportement des routes",
   "toCreate": [],
   "production": [],
   "ripple": [],
   "boundedGreen": []
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|------------|--------------------|
