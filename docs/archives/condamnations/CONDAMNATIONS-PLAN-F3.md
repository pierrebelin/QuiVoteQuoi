# CONDAMNATIONS-PLAN-F3 — Correction et revérification — ✅ DONE (2026-12-30)

> Lot F3 du plan `CONDAMNATIONS-PLAN.md`. Spec : `todo/condamnations/SPEC-condamnations.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** donne les signatures ; **Cycles** les tests, les chemins exacts et l'ordre.

## Intention <!-- kit:intent -->

Le mainteneur garde exactes les entrées publiées : il les revérifie chaque semaine, les corrige et suit les réhabilitations. **RM** : RM-04, RM-06, RM-08, RM-09, RM-11, RM-12, RM-13 | **CU** : CU-02, CU-03

## Conception <!-- kit:design -->

| Point | Décision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-02, DDD-03, DDD-05, DDD-08, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-03, APP-04, APP-05, PERF-01 |
| Agrégat | `Conviction` |
| Invariants | la version publiée ne change qu'à la publication de la correction (RM-09) ; une correction vise la même personne (CU-02) ; un rappel n'est jamais passé quand il est posé (RM-13) |
| Cohérence | publication d'une correction : remplacement et trace dans la même transaction |
| Événements | N/A — le dépôt écrit l'état |
| Coût d'accès | correction : 3 lectures, 1 écriture ; vérification et rappel : 1 lecture, 1 écriture ; liste : 1 requête, signalements calculés en mémoire |

## Décisions <!-- kit:decisions -->

### Une correction garde la personne et peut lui ajouter une fiche
Choix : même identifiant Wikidata, fiches déjà désignées conservées ; une fiche manquante peut être ajoutée
Pourquoi : la spec renvoie une mauvaise personne au retrait, mais un membre du Gouvernement qui devient candidat doit voir l'entrée sur sa nouvelle fiche
Écarté : personne figée (retrait et nouvelle saisie pour un simple ajout, avec une trace de retrait trompeuse)
Liens : RM-04, CU-02

### Trois signalements calculés à la lecture
Choix : `ReviewNeed` calculé par l'agrégat à chaque liste, rien n'est stocké ni planifié
Pourquoi : la spec demande une liste dans l'administration, pas une alerte ; une issue GitHub serait publique (RM-10)
Écarté : tâche planifiée et notification (données nominatives hors du serveur)
Liens : RM-08, RM-12, RM-13

- Une fiche déjà désignée puis disparue (candidature supprimée) reste dans la correction et n'empêche pas de corriger ; seules les fiches ajoutées doivent être connues.
- `without_fiche` se calcule sur les fiches de la version publiée, jamais de la correction en attente.
- Vérification et rappel n'écrivent que leur date : un onglet resté ouvert ne peut pas restaurer une version effacée.
- « Plus de 7 jours » : signalée à partir du huitième jour.
- Une correction en attente n'empêche ni la vérification, ni le rappel, ni le retrait ; elle est seulement effacée par le retrait.
- Publier une correction conserve la date de première publication et remet la vérification au jour.
- La date de rappel d'une entrée publiée se change par sa propre action, jamais par une correction : elle ne doit laisser aucune trace.

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : cas d'usage testés en ligne avec `InMemoryConvictions` ; dépôt testé sur Postgres jetable (`#[ignore]`), traces lues en SQL ; routes testées par requête HTTP.

**Périmètre de non-régression** : `cargo test --lib convict` ; `cargo test --test conviction_admin_route --test write_routes_guard` ; `cargo test --test conviction_read_back -- --ignored --test-threads=1`.

**Vert global** : `cargo test --locked` ; `cargo clippy --all-targets -- -D warnings` ; `cd frontend && npm run lint && npm run build`. Autres tests ignorés non joués : réseau ou base, hors du lot.

**E2E** : omis, l'enchaînement correction puis publication est couvert par `conviction_read_back`.

## Éléments de code <!-- kit:code-elements -->

### Domaine

**`Conviction`** — _modifié_
- `propose_correction(DraftEntry) -> Result<(), ConvictionError>` : entrée publiée, même personne ; remplace une correction en attente ; révision suivante du compteur de l'entrée, même après un abandon
- `drop_correction() -> Result<(), ConvictionError>` : vide le brouillon, version publiée inchangée
- `publish(…) -> Result<Option<ConvictionTrace>, ConvictionError>` : `Some(Corrected { on })` quand une version publiée est remplacée, `None` pour une première publication
- `verify(today) -> Result<(), ConvictionError>` ; `schedule_reminder(Option<NaiveDate>, today) -> Result<(), ConvictionError>` : entrée publiée exigée
- `review_need(fiches: &[Fiche], today) -> ReviewNeed { verification_due, reminder_due, without_fiche }`, tout faux pour un brouillon jamais publié
- `ConvictionError` gagne `DifferentPerson` (champ `person`)

**`ConvictedPerson`** — _modifié_ : `extends(&Self) -> bool`, même Wikidata et fiches déjà désignées conservées

**`ConvictionTrace`** — _modifié_ : `Corrected { on }`

### Application

**`CorrectConviction`** — _nouveau_ ; `execute(ConvictionId, DraftConvictionCommand, today) -> Result<DraftOutcome, DraftConvictionError>` : mêmes contrôles que la saisie, doublons compris, l'existence n'étant exigée que des fiches ajoutées, puis `propose_correction`, `save` ; une date de rappel reçue est refusée sur `reminder_on`

**`AbandonConvictionDraft`** — _modifié_ : entrée publiée → `drop_correction`, `save` ; sinon `erase_draft`

**`PublishConviction`** — _modifié_ : trace présente → `publish_correction`, sinon `save`

**`VerifyConviction`** — _nouveau_ ; `execute(ConvictionId, today)` : `verify`, `record_verification` | **`ScheduleConvictionReminder`** — _nouveau_ ; `execute(ConvictionId, Option<NaiveDate>, today)` : `schedule_reminder`, `record_reminder` ; erreur commune `ReviewConvictionError`

**`ListConvictions`** — _modifié_ ; `execute(today) -> Result<Vec<RegistryEntry { conviction, fiches, need }>, RepositoryError>` : entrées à revérifier d'abord, la plus ancienne vérification en tête, puis les autres entrées signalées, puis le reste

**`ConvictionRepository`** — _modifié_ : `publish_correction(&Conviction, &ConvictionTrace)` : remplace la version publiée, efface la correction et écrit la trace dans une transaction ; erreur sans trace si l'entrée n'existe plus ; `record_verification(ConvictionId, NaiveDate)` et `record_reminder(ConvictionId, Option<NaiveDate>)` : la date seule, erreur si l'entrée n'existe plus

### Infrastructure

**`PgConvictionRepository`** — _modifié_ : `publish_correction`, `record_verification`, `record_reminder`

### API

**`conviction_handlers`** — _modifié_, dans `write_routes`
- `POST /api/admin/condamnations/{id}/correction` ← `DraftConvictionRequest` → `DraftOutcomeResponse`
- `POST /api/admin/condamnations/{id}/verification` → 204 ; `POST /api/admin/condamnations/{id}/rappel` ← `ScheduleReminderRequest { reminder_on: Option<String> }`, champ exigé, `null` ou `""` retire le rappel, date illisible refusée sur `reminder_on` → 204
- `AdminConvictionDto` gagne `verification_due`, `reminder_due`, `without_fiche`

### Front

**`ConvictionVerification`** — _nouveau_ (`frontend/src/components/convictions/ConvictionVerification.tsx`) : signalements, liens vers les sources, confirmation du contrôle, changement ou suppression du rappel ; `ConvictionForm` et `ConvictionReview` servent aussi à la correction

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Une correction reste à part de l'entrée publiée jusqu'à sa publication, qui laisse une trace datée",
   "rmcu": "RM-04, RM-06, RM-09 / CU-02",
   "steps": ["1. Une correction ne remplace l'entrée publiée qu'à sa propre publication, et ne laisse que sa date"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "correct_conviction::tests, publish_conviction::tests, abandon_conviction_draft::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["correct_conviction.keeps_the_published_version_while_a_correction_waits", "correct_conviction.raises_the_revision_when_the_correction_is_changed", "correct_conviction.adds_a_missing_fiche_to_the_same_person", "correct_conviction.never_reuses_the_revision_of_an_abandoned_correction", "correct_conviction.allows_a_correction_when_a_designated_fiche_has_disappeared", "correct_conviction.refuses_an_added_fiche_the_site_does_not_know", "correct_conviction.refuses_to_move_the_entry_to_another_person", "correct_conviction.refuses_a_reminder_date_in_a_correction", "correct_conviction.reports_another_entry_for_the_same_ruling", "correct_conviction.refuses_an_entry_never_published", "publish_conviction.replaces_the_published_version_and_traces_only_the_date", "publish_conviction.keeps_the_first_publication_date_of_a_corrected_entry", "abandon_conviction_draft.leaves_the_published_entry_unchanged_when_a_correction_is_dropped"],
   "full": ["src/application/use_cases/correct_conviction.rs (to create)", "src/application/use_cases/publish_conviction.rs (nouveau, créé en F2)", "src/application/use_cases/abandon_conviction_draft.rs (nouveau, créé en F1)"],
   "bounded": ["src/application/use_cases/draft_conviction.rs (nouveau, créé en F1)"],
   "observation": "versions publiée et en attente, traces relues dans InMemoryConvictions",
   "outOfScope": "écriture en base (C4)",
   "toCreate": ["src/application/use_cases/correct_conviction.rs"],
   "production": ["src/application/use_cases/correct_conviction.rs", "src/application/use_cases/publish_conviction.rs (nouveau, créé en F2)", "src/application/use_cases/abandon_conviction_draft.rs (nouveau, créé en F1)", "src/application/use_cases/mod.rs", "src/domain/conviction.rs (nouveau, créé en F1)", "src/domain/convicted_person.rs (nouveau, créé en F1)", "src/domain/conviction_record.rs (nouveau, créé en F1)", "src/domain/conviction_trace.rs (nouveau, créé en F2)"],
   "ripple": ["src/application/ports/conviction_repository.rs (nouveau, créé en F1) — méthode publish_correction", "src/application/use_cases/conviction_fakes.rs (nouveau, créé en F1) — méthode publish_correction", "src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1) — méthode publish_correction rendant une erreur explicite, remplie en C4", "tests/conviction_admin_route.rs (nouveau, créé en F1) — méthode publish_correction du double"],
   "boundedGreen": [],
   "models": ["src/application/use_cases/arbitrate_theme.rs — nouvelle décision qui remplace la courante"]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Un contrôle conforme date l'entrée du jour, un rappel se change ou se retire sans trace",
   "rmcu": "RM-08, RM-13 / CU-03",
   "steps": ["2. Une vérification ou un changement de date de rappel met l'entrée à jour sans trace"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "verify_conviction::tests, schedule_conviction_reminder::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["verify_conviction.dates_the_verification_of_today", "verify_conviction.leaves_a_waiting_correction_untouched", "verify_conviction.refuses_an_entry_never_published", "verify_conviction.fails_not_found_for_an_unknown_entry", "schedule_conviction_reminder.changes_the_reminder_without_a_trace", "schedule_conviction_reminder.removes_the_reminder", "schedule_conviction_reminder.refuses_a_date_already_passed", "schedule_conviction_reminder.refuses_an_entry_never_published"],
   "full": ["src/application/use_cases/verify_conviction.rs (to create)", "src/application/use_cases/schedule_conviction_reminder.rs (to create)"],
   "bounded": ["src/application/use_cases/conviction_fakes.rs (nouveau, créé en F1)"],
   "observation": "dates et traces relues dans InMemoryConvictions",
   "outOfScope": "signalements de la liste (C3)",
   "toCreate": ["src/application/use_cases/verify_conviction.rs", "src/application/use_cases/schedule_conviction_reminder.rs"],
   "production": ["src/application/use_cases/verify_conviction.rs", "src/application/use_cases/schedule_conviction_reminder.rs", "src/application/use_cases/mod.rs", "src/domain/conviction.rs (nouveau, créé en F1)"],
   "ripple": ["src/application/ports/conviction_repository.rs (nouveau, créé en F1) — méthodes record_verification et record_reminder", "src/application/use_cases/conviction_fakes.rs (nouveau, créé en F1) — méthodes record_verification et record_reminder", "src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1) — méthodes record_verification et record_reminder rendant une erreur explicite, remplies en C4", "tests/conviction_admin_route.rs (nouveau, créé en F1) — méthodes record_verification et record_reminder du double"],
   "boundedGreen": [],
   "models": ["src/application/use_cases/arbitrate_theme.rs — commande d'administration datée"]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "La liste signale ce qui est à revérifier, à contrôler pour réhabilitation ou sans fiche",
   "rmcu": "RM-08, RM-12, RM-13 / CU-03",
   "steps": ["3. L'administration liste les entrées à revérifier, à contrôler pour réhabilitation et sans fiche"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "list_convictions::tests, conviction_dto::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["list_convictions.flags_an_entry_verified_more_than_seven_days_ago", "list_convictions.does_not_flag_an_entry_verified_seven_days_ago", "list_convictions.flags_a_reminder_reached_today_even_when_recently_verified", "list_convictions.flags_a_published_entry_whose_person_has_no_fiche", "list_convictions.flags_a_missing_fiche_even_when_a_waiting_correction_adds_one", "list_convictions.never_flags_a_draft", "list_convictions.puts_the_oldest_verification_first", "conviction_dto.maps_the_review_flags_of_an_entry"],
   "full": ["src/application/use_cases/list_convictions.rs (nouveau, créé en F1)", "src/api/conviction_dto.rs (nouveau, créé en F1)"],
   "bounded": ["src/application/use_cases/conviction_fakes.rs (nouveau, créé en F1)"],
   "observation": "ordre et signalements des entrées ; JSON sérialisé",
   "outOfScope": "routes (C5)",
   "toCreate": [],
   "production": ["src/application/use_cases/list_convictions.rs (nouveau, créé en F1)", "src/domain/conviction.rs (nouveau, créé en F1)", "src/api/conviction_dto.rs (nouveau, créé en F1)"],
   "ripple": ["src/api/handlers/conviction_handlers.rs (nouveau, créé en F1) — date du jour passée à ListConvictions"],
   "boundedGreen": [],
   "models": ["src/api/declaration_dto.rs — réponse et tests de forme"]
  },
  {
   "id": "C4",
   "wave": 4,
   "behaviour": "La base efface la version remplacée par une correction, et n'écrit que la date d'une vérification ou d'un rappel",
   "rmcu": "RM-08, RM-09, RM-13 / CU-02, CU-03",
   "steps": ["1. Une correction ne remplace l'entrée publiée qu'à sa propre publication, et ne laisse que sa date", "2. Une vérification ou un changement de date de rappel met l'entrée à jour sans trace"],
   "level": "IT",
   "skill": "tests-integration-tests",
   "testClass": "conviction_read_back",
   "fixture": "Postgres jetable, acteurs et candidature fictifs",
   "methods": ["conviction_read_back.leaves_only_the_corrected_version_and_a_dated_trace", "conviction_read_back.writes_no_correction_trace_when_the_entry_is_already_gone", "conviction_read_back.records_a_verification_without_touching_the_versions", "conviction_read_back.records_and_removes_a_reminder_without_a_trace"],
   "full": ["tests/conviction_read_back.rs (nouveau, créé en F1)"],
   "bounded": ["src/application/ports/conviction_repository.rs (nouveau, créé en F1)", "src/domain/conviction.rs (nouveau, créé en F1)"],
   "observation": "entrée relue ; lignes des trois tables lues en SQL",
   "outOfScope": "lecture publique (F4)",
   "toCreate": [],
   "production": ["src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1)"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/infrastructure/persistence/pg_interest_declaration_repository.rs — transaction de remplacement"]
  },
  {
   "id": "C5",
   "wave": 5,
   "behaviour": "La base garde la version publiée pendant une correction, et le retrait emporte les deux",
   "rmcu": "RM-09 / CU-02, CU-04",
   "steps": ["1. Une correction ne remplace l'entrée publiée qu'à sa propre publication, et ne laisse que sa date"],
   "guard": true,
   "level": "IT",
   "skill": "tests-integration-tests",
   "testClass": "conviction_read_back",
   "fixture": "Postgres jetable, acteurs et candidature fictifs",
   "methods": ["conviction_read_back.reads_back_a_published_entry_and_its_waiting_correction", "conviction_read_back.erases_a_waiting_correction_with_the_withdrawn_entry"],
   "full": ["tests/conviction_read_back.rs (nouveau, créé en F1)"],
   "bounded": ["src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1)"],
   "observation": "entrée relue ; lignes des tables lues en SQL",
   "scenarios": "verte d'emblée : save et withdraw viennent de F1 et F2",
   "outOfScope": "publication de la correction (C4)",
   "toCreate": [],
   "production": [],
   "ripple": [],
   "boundedGreen": []
  },
  {
   "id": "C6",
   "wave": 6,
   "behaviour": "Les routes de correction, de vérification et de rappel n'obéissent qu'au mainteneur authentifié",
   "rmcu": "RM-08, RM-11, RM-13 / CU-02, CU-03",
   "steps": ["2. Une vérification ou un changement de date de rappel met l'entrée à jour sans trace", "3. L'administration liste les entrées à revérifier, à contrôler pour réhabilitation et sans fiche"],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "conviction_admin_route",
   "fixture": "application montée avec un dépôt de condamnations doublé",
   "methods": ["conviction_admin_route.proposes_a_correction_of_a_published_entry", "conviction_admin_route.verifies_a_published_entry", "conviction_admin_route.changes_and_removes_the_reminder_date"],
   "full": ["tests/conviction_admin_route.rs (nouveau, créé en F1)"],
   "bounded": [],
   "observation": "statut et corps ; état du double après l'appel",
   "outOfScope": "lecture publique (F4)",
   "toCreate": ["frontend/src/components/convictions/ConvictionVerification.tsx"],
   "production": ["src/api/handlers/conviction_handlers.rs (nouveau, créé en F1)", "src/api/conviction_dto.rs (nouveau, créé en F1)", "src/api/routes.rs", "frontend/src/types/convictions.ts", "frontend/src/components/convictions/ConvictionVerification.tsx", "frontend/src/components/convictions/ConvictionForm.tsx (nouveau, créé en F1)", "frontend/src/components/convictions/ConvictionReview.tsx (nouveau, créé en F2)", "frontend/src/pages/ConvictionAdminPage.tsx (nouveau, créé en F1)"],
   "ripple": [],
   "boundedGreen": ["src/application/use_cases/correct_conviction.rs (nouveau, créé en C1)", "src/application/use_cases/verify_conviction.rs (nouveau, créé en C2)", "src/application/use_cases/schedule_conviction_reminder.rs (nouveau, créé en C2)"],
   "models": ["frontend/src/pages/ThemeArbitrationPage.tsx — décision d'administration envoyée avec le jeton"]
  },
  {
   "id": "C7",
   "wave": 7,
   "behaviour": "Les routes de correction, de vérification et de rappel sont fermées sans jeton du jour",
   "rmcu": "RM-11 / CU-02, CU-03",
   "steps": ["2. Une vérification ou un changement de date de rappel met l'entrée à jour sans trace"],
   "guard": true,
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "write_routes_guard",
   "fixture": "guarded_router existant",
   "methods": ["write_routes_guard.every_write_route_requires_a_token", "write_routes_guard.a_stale_token_passes_no_write_route"],
   "full": ["tests/write_routes_guard.rs"],
   "bounded": ["src/api/routes.rs"],
   "observation": "401 sans jeton et avec un jeton périmé",
   "scenarios": "WRITE_ROUTES reçoit /api/admin/condamnations/1/correction, /api/admin/condamnations/1/verification et /api/admin/condamnations/1/rappel ; verte d'emblée, les routes étant déjà sous la garde",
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
