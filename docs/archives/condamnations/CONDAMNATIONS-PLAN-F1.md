# CONDAMNATIONS-PLAN-F1 — Saisie — ✅ DONE (2026-12-30)

> Lot F1 du plan `CONDAMNATIONS-PLAN.md`. Spec : `todo/condamnations/SPEC-condamnations.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** donne les signatures ; **Cycles** les tests, les chemins exacts et l'ordre.

## Intention <!-- kit:intent -->

Le mainteneur enregistre une condamnation trouvée dans une source officielle, la modifie ou l'abandonne, sans que le public en voie rien. **RM** : RM-02, RM-03, RM-04, RM-05, RM-06, RM-09, RM-10, RM-11, RM-13 | **CU** : CU-01

## Conception <!-- kit:design -->

| Point | Décision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-02, DDD-03, DDD-04, DDD-05, DDD-06, DDD-08, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-03, APP-04, APP-05, PERF-01 |
| Agrégat | `Conviction` ; les cas d'usage orchestrent seulement |
| Invariants | brouillon toujours complet (RM-05) ; au moins une fiche et un identifiant Wikidata bien formé (RM-04) ; au moins une source, en https (RM-02) ; donc aucun contrôle de complétude à refaire à la publication |
| Cohérence | une commande enregistre une `Conviction` ; lectures annexes : fiches de la personne, entrées de même date |
| Événements | N/A — le dépôt écrit l'état |
| Coût d'accès | saisie : 2 lectures, 1 numéro, 1 écriture ; modification : 3 lectures, 1 écriture ; abandon : 1 lecture, 1 effacement ; liste : 1 requête, sans boucle de requêtes |

## Décisions <!-- kit:decisions -->

### ADR-015 — Le registre désigne les fiches par identifiant, sans clé étrangère
Choix : `conviction_versions` garde `actor_uid`, `candidate_id` et `wikidata_id` en texte, sans clé étrangère vers `actors` ni `presidential_candidates` ; l'existence d'une fiche se lit à chaque requête
Pourquoi : `scripts/seed-candidates-2027.mjs` supprime les candidatures absentes de sa liste à chaque déploiement ; une cascade effacerait des entrées relues, un blocage ferait échouer le déploiement
Écarté : clé étrangère en cascade (entrées perdues) ; clé étrangère bloquante (déploiement en échec) ; copie du nom de la personne (donnée nominative de plus à effacer)
Conséquences : toute lecture du registre joint les fiches au moment de lire ; une entrée sans fiche est cachée du public et signalée à l'administration ; aucun script d'ingestion ni de seed n'écrit dans ces tables
Liens : T1, RM-04, RM-12

### Une entrée peut désigner un acteur, une candidature, ou les deux
Choix : `ConvictedPerson` porte un `ActorUid` facultatif, un `CandidateId` facultatif, un des deux au moins, et un `WikidataId`
Pourquoi : `presidential_candidates.deputy_uid` relie déjà candidat et député ; le mainteneur relie lui-même un membre du Gouvernement non député à sa candidature
Écarté : table de liens entre personnes (type de plus pour un cas que deux champs couvrent)
Liens : RM-04

### Doublon probable rendu comme résultat, pas comme erreur
Choix : réponse 200 `{ "saved_id": null, "possible_duplicates": [12] }`, rien n'est enregistré ; la même demande avec `duplicate_confirmed: true` enregistre
Pourquoi : RM-06 est un avertissement ; `ApiError` n'a pas de variante de conflit
Écarté : statut 409 (nouvelle variante d'erreur pour un cas qui n'en est pas une)
Liens : RM-06

### Réponses du registre jamais mises en cache
Choix : `Cache-Control: no-store` sur toute réponse du registre, administration ici, lecture publique en F4
Pourquoi : un retrait doit disparaître aussitôt (CU-04) ; ni nginx ni l'API ne mettent les réponses JSON en cache aujourd'hui, l'en-tête le garantit aussi pour le navigateur
Écarté : purge au retrait (aucun cache serveur à purger)
Liens : T3, CU-04

### Données de test fictives
Choix : personnes « Camille Exemple » et « Dominique Fictif », identifiants `PA999001`, `candidat-exemple`, `Q999999001`, liens en `https://exemple.invalid/`
Pourquoi : aucune condamnation réelle ne doit entrer dans l'historique Git, maquettes et captures comprises
Écarté : cas réel publié par une source officielle (retrait impossible de l'historique)
Liens : T5, RM-10

- Les refus nomment le champ (`decided_on: must not be in the future`) et ne répètent jamais la valeur saisie : aucun élément nominatif dans les journaux (T2, RM-10). Le front traduit le code du champ.
- Même affaire = même personne (Wikidata ou fiche commune), même date, même juridiction à la casse et aux espaces près.
- Infractions en liste de textes et sources en JSONB sur la version : elles ne sont jamais lues séparément.
- Une date de rappel égale au jour même est acceptée ; seule une date antérieure est passée.
- La révision est un compteur de l'entrée, porté par `convictions.last_revision` : il augmente à chaque brouillon, modification ou correction et ne repart jamais de 1 ; F2 s'en sert pour refuser une relecture périmée.
- Une candidature liée à un député (`deputy_uid`) : l'identifiant du député est copié dans `actor_uid` à la saisie, pour que l'entrée reste sur la fiche de député si la candidature est supprimée ; un acteur saisi différent du député lié est refusé sur `person`.
- Fiches d'une personne = fiches désignées, fiches liées par `deputy_uid`, fiches désignées par une autre entrée publiée du même identifiant Wikidata (RM-04, RM-07).
- Les dates arrivent en texte : `""` vaut absence, une date illisible est refusée avec son champ, jamais par l'extracteur JSON.
- ADR-015 et ADR-016 au lieu des numéros donnés par `cctoolkit next-id` (012, 013) : ceux-ci sont déjà pris dans `docs/archives`.

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : domaine et cas d'usage testés en ligne avec `InMemoryConvictions`, état final du dépôt relu, jamais de compteur d'appels. Dépôt testé sur Postgres réel (`#[ignore]`, `DATABASE_URL` jetable). Routes testées par requête HTTP, port doublé, pool `connect_lazy`. Le front n'a pas de lanceur de tests : `npm run lint` et `npm run build`.

**Périmètre de non-régression** : `cargo test --lib convict` ; `cargo test --test conviction_admin_route --test write_routes_guard` ; `cargo test --test conviction_read_back -- --ignored --test-threads=1`.

**Vert global** : `cargo test --locked` ; `cargo clippy --all-targets -- -D warnings` ; `cd frontend && npm run lint && npm run build`. Autres tests ignorés non joués : réseau ou base, hors du lot.

**E2E** : omis, chaque opération est couverte par sa route.

## Éléments de code <!-- kit:code-elements -->

### Domaine

**`WikidataId`** — _nouveau_ (`src/domain/convicted_person.rs`)
- `parse(&str) -> Result<Self, ConvictionError>` : `Q` suivi d'un entier sans zéro de tête ; `as_str`

**`ConvictedPerson`** — _nouveau_ (`src/domain/convicted_person.rs`)
- `new(actor: Option<ActorUid>, candidate: Option<CandidateId>, wikidata: WikidataId) -> Result<Self, ConvictionError>` : une fiche au moins
- `shares_identity_with(&Self) -> bool` : même Wikidata, ou une fiche commune
- `is_known_by(&[Fiche]) -> bool` : chaque fiche désignée figure dans la liste
- `completed_with(self, &[Fiche]) -> Result<Self, ConvictionError>` : ajoute le député lié à la candidature ; refus si un autre acteur est désigné

**`Fiche`** — _nouveau_ (`src/domain/convicted_person.rs`) : `{ kind: FicheKind, id: String, name: String }` ; `FicheKind` = `Deputy`, `GovernmentMember`, `Candidate`, avec `as_str`

**`SourceKind`** — _nouveau_ (`src/domain/conviction_record.rs`) : `ConstitutionalCouncil`, `OfficialGazette`, `CourtStatement`, `ProsecutorStatement` ; `as_str`, `parse`

**`OfficialSource`** — _nouveau_ (`src/domain/conviction_record.rs`)
- `new(SourceKind, url: String) -> Result<Self, ConvictionError>` : `https://` suivi d'un hôte

**`ConvictionRecord`** — _nouveau_ (`src/domain/conviction_record.rs`)
- `new(court: String, decided_on: Option<NaiveDate>, offences: Vec<String>, sentence: String, sources: Vec<OfficialSource>, today: NaiveDate) -> Result<Self, ConvictionError>` : tout champ exigé, date non future, aucune infraction vide ; textes gardés mot pour mot, blancs de bord retirés
- `restore(court, decided_on: NaiveDate, offences, sentence, sources) -> Self` : relecture en base

**`ConvictionError`** — _nouveau_ (`src/domain/conviction_record.rs`) : `thiserror`, une variante par refus ; `field(&self) -> Option<&'static str>` parmi `person`, `wikidata_id`, `court`, `decided_on`, `offences`, `sentence`, `sources`, `reminder_on`, `author` ; `InvalidDate` porte son champ ; `AlreadyPublished` sans champ ; message `<champ>: <raison>`, sans la valeur

**`Conviction`** — _nouveau_ (`src/domain/conviction.rs`) : `id: ConvictionId(i64)`, `published: Option<PublishedVersion>`, `draft: Option<DraftVersion>`, `reminder_on: Option<NaiveDate>`, `last_revision: u32`
- `DraftVersion { person, record, entered_by, revision: u32 }` ; `PublishedVersion { person, record, entered_by, reviewed_by, first_published_on, verified_on }`
- `draft(id, DraftEntry { person, record, author }, reminder_on, today) -> Result<Self, ConvictionError>` : auteur exigé, rappel non passé, révision 1
- `revise_draft(DraftEntry, reminder_on, today) -> Result<(), ConvictionError>` : refus `AlreadyPublished` pour une entrée publiée, révision + 1
- `is_same_ruling_as(&ConvictedPerson, &ConvictionRecord) -> bool` : compare au brouillon et à la version publiée
- `restore(id, published, draft, reminder_on, last_revision) -> Self`

### Application

**`ConvictionRepository`** — _nouveau_ port (`src/application/ports/conviction_repository.rs`)
- `next_id() -> ConvictionId` ; `add(&Conviction)` ; `load(ConvictionId) -> Option<Conviction>`
- `save(&Conviction)` : met à jour une entrée existante, erreur si elle n'existe plus, jamais de recréation
- `erase_draft(ConvictionId)` : efface une entrée jamais publiée
- `decided_on(NaiveDate) -> Vec<Conviction>` ; `fiches_of(&ConvictedPerson) -> Vec<Fiche>` : fiches existantes de la personne, au sens de `## Décisions`
- `list() -> Vec<ConvictionListing { conviction, fiches }>` : fiches de la version publiée si elle existe, sinon du brouillon ; une correction en attente ne les change pas
- toutes `async`, `Result<_, RepositoryError>`

**`DraftConviction`** — _nouveau_ ; `execute(DraftConvictionCommand, today) -> Result<DraftOutcome, DraftConvictionError>`
- construit personne et contenu, un identifiant d'acteur ou de candidature invalide valant refus sur `person` → fiches connues, sinon refus sur `person` → `completed_with` → doublon non confirmé : `DraftOutcome::PossibleDuplicate(Vec<ConvictionId>)` → `next_id`, `Conviction::draft`, `add` → `DraftOutcome::Saved(ConvictionId)`
- `DraftConvictionCommand { actor_uid, candidate_id, wikidata_id, court, decided_on, offences, sentence, sources: Vec<(String, String)>, reminder_on, author, duplicate_confirmed }`
- `DraftConvictionError` : `Domain(ConvictionError)`, `UnknownPerson`, `NotFound`, `Repository`

**`ReviseConvictionDraft`** — _nouveau_ ; `execute(ConvictionId, DraftConvictionCommand, today) -> Result<DraftOutcome, DraftConvictionError>` : mêmes contrôles, l'entrée elle-même exclue des doublons, `revise_draft`, `save`

**`AbandonConvictionDraft`** — _nouveau_ ; `execute(ConvictionId) -> Result<(), DraftConvictionError>` : brouillon jamais publié → `erase_draft` ; entrée publiée → refus `AlreadyPublished`

**`ListConvictions`** — _nouveau_ ; `execute() -> Result<Vec<ConvictionListing>, RepositoryError>`

**`InMemoryConvictions`** — _nouveau_ double (`src/application/use_cases/conviction_fakes.rs`) : entrées et fiches connues, relues par les tests

### Infrastructure

**`PgConvictionRepository`** — _nouveau_ (`src/infrastructure/persistence/pg_conviction_repository.rs`)
- `convictions` : `id` (séquence), `last_revision`, `reminder_on`, `first_published_on`, `verified_on`, `reviewed_by`
- `conviction_versions` : `conviction_id` (cascade), `status` (`draft` / `published`), `actor_uid`, `candidate_id`, `wikidata_id`, `court`, `decided_on`, `offences` TEXT[], `sentence`, `sources` JSONB, `entered_by`, `revision` ; clé (`conviction_id`, `status`) ; contrainte : une fiche au moins
- `conviction_traces` : `id`, `kind` (`corrected` / `withdrawn`), `reason` (exigé pour un retrait seulement), `recorded_on` ; aucun lien vers l'entrée (ADR-016, F2)
- fiches : `deputy_mandates` de la 17e législature, `government_memberships`, `presidential_candidates`
- `save` remplace les versions dans une transaction

### API

**`conviction_handlers`** — _nouveau_, dans `write_routes`
- `GET /api/admin/condamnations` → `AdminConvictionsResponse` ; `POST /api/admin/condamnations` → `DraftOutcomeResponse`
- `POST /api/admin/condamnations/{id}/brouillon` → `DraftOutcomeResponse` ; `POST /api/admin/condamnations/{id}/abandon` → 204
- refus du domaine et personne inconnue 400, entrée absente 404 ; `no-store` partout ; date du jour par `paris_today`

**`conviction_dto`** — _nouveau_ (`src/api/conviction_dto.rs`) : `DraftConvictionRequest` (tous champs `#[serde(default)]`, dates en texte, pour que l'absence soit refusée par le domaine avec son champ ; conversion en commande `Result<_, ConvictionError>`), `DraftOutcomeResponse { saved_id, possible_duplicates }`, `AdminConvictionsResponse { entries: Vec<AdminConvictionDto> }` avec `id`, `fiches`, `draft`, `published`, `reminder_on`

### Front

**`ConvictionAdminPage`** — _nouveau_ (`frontend/src/pages/ConvictionAdminPage.tsx`), route `condamnations/administration`, sans lien public : jeton, liste, abandon avec confirmation

**`ConvictionForm`** — _nouveau_ (`frontend/src/components/convictions/ConvictionForm.tsx`) : personne choisie dans les listes publiques existantes, sources répétables, champ en cause signalé, confirmation de doublon ; rappelle que la déchéance est une source et que ce qu'elle ne dit pas vient d'une autre source officielle (RM-03)

## Cycles

```json
{
 "declaratives": ["migrations/20261229120000_create_convictions.sql — mirrors migrations/20261226120000_create_interest_declarations.sql; tables convictions, conviction_versions, conviction_traces et séquence, colonnes et contraintes de ## Code elements, aucune clé étrangère vers actors ni presidential_candidates; commentaire en tête : registre à exclure de toute sauvegarde, ou à remettre en brouillon après restauration (ADR-016)", "frontend/src/types/convictions.ts — mirrors frontend/src/types/declarations.ts; types des réponses d'administration et de DraftConvictionRequest, libellés français des champs, natures de source et fiches"],
 "cycles": [
  {
   "id": "C1",
   "decisions": "H1 — réponse de l'utilisateur : « Oui lève le refus, comment on peut faire ? ». Le refus du hook TDD au checkpoint RED (agent inconnu) est un incident d'outillage : comportement, méthodes et valeurs attendues inchangés.",
   "wave": 1,
   "behaviour": "Une condamnation n'existe que complète, sourcée et rattachée à une personne désignée",
   "rmcu": "RM-02, RM-03, RM-04, RM-05, RM-10 / CU-01",
   "steps": ["1. Une condamnation complète et sourcée est enregistrée en brouillon, toute saisie incomplète est refusée avec le champ en cause"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "conviction_record::tests, convicted_person::tests",
   "fixture": "valeurs fictives en ligne",
   "methods": ["conviction_record.keeps_offences_and_sentence_word_for_word", "conviction_record.keeps_every_source_with_its_kind_and_link", "conviction_record.refuses_each_missing_field_by_its_name", "conviction_record.refuses_a_decision_dated_after_today", "conviction_record.accepts_a_decision_dated_today", "conviction_record.refuses_a_source_that_is_not_https", "conviction_record.names_the_field_without_repeating_the_entered_value", "convicted_person.accepts_an_actor_a_candidate_or_both", "convicted_person.refuses_a_person_without_any_fiche", "convicted_person.refuses_a_malformed_wikidata_identifier", "convicted_person.shares_an_identity_through_wikidata_or_a_common_fiche"],
   "full": ["src/domain/conviction_record.rs (to create)", "src/domain/convicted_person.rs (to create)"],
   "bounded": ["src/domain/actor.rs", "src/domain/candidate.rs"],
   "observation": "valeurs relues par accesseurs ; ConvictionError et son field()",
   "scenarios": "refuses_a_malformed_wikidata_identifier : vide, « 42 », « Q », « Q0 », « Q12a », URL entière ; refuses_each_missing_field : court, decided_on, offences vide, infraction blanche, sentence, sources",
   "outOfScope": "auteur, rappel et doublon (C2)",
   "toCreate": ["src/domain/conviction_record.rs", "src/domain/convicted_person.rs"],
   "production": ["src/domain/conviction_record.rs", "src/domain/convicted_person.rs", "src/domain/mod.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/domain/deputy_link.rs — objet valeur sourcé, contrôle https et erreurs"]
  },
  {
   "id": "C2",
   "decisions": "H1 — réponse de l'utilisateur : « Oui lève le refus, comment on peut faire ? ». Passe après C1 ; comportement et contrat inchangés.",
   "wave": 2,
   "behaviour": "Une saisie valide devient un brouillon, un doublon probable attend une confirmation",
   "rmcu": "RM-04, RM-06, RM-13 / CU-01",
   "steps": ["1. Une condamnation complète et sourcée est enregistrée en brouillon, toute saisie incomplète est refusée avec le champ en cause", "2. Une saisie qui ressemble à une entrée existante attend la confirmation du mainteneur"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "draft_conviction::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["draft_conviction.a_complete_entry_is_saved_as_a_draft", "draft_conviction.a_reminder_date_from_today_on_is_kept", "draft_conviction.a_past_reminder_date_is_refused", "draft_conviction.an_incomplete_entry_is_refused_on_the_field_at_fault", "draft_conviction.a_fiche_that_does_not_exist_is_refused", "draft_conviction.a_candidacy_is_saved_with_its_linked_deputy", "draft_conviction.a_ruling_already_in_draft_awaits_confirmation", "draft_conviction.a_ruling_already_published_awaits_confirmation", "draft_conviction.recognises_the_same_court_written_with_other_case_and_spaces", "draft_conviction.a_confirmed_duplicate_is_saved_as_another_entry", "draft_conviction.another_person_court_or_date_needs_no_confirmation", "convicted_person.refuses_a_candidacy_linked_to_another_actor"],
   "full": ["src/application/use_cases/draft_conviction.rs (to create)", "src/application/use_cases/conviction_fakes.rs (to create)"],
   "bounded": ["src/domain/conviction_record.rs (nouveau, créé en C1)", "src/domain/convicted_person.rs (nouveau, créé en C1)"],
   "observation": "DraftOutcome et entrées relues dans InMemoryConvictions ; erreur et son champ",
   "outOfScope": "modification et abandon (C3)",
   "toCreate": ["src/domain/conviction.rs", "src/application/ports/conviction_repository.rs", "src/application/use_cases/draft_conviction.rs"],
   "production": ["src/domain/conviction.rs", "src/domain/mod.rs", "src/application/ports/conviction_repository.rs", "src/application/ports/mod.rs", "src/application/use_cases/draft_conviction.rs", "src/application/use_cases/mod.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/application/use_cases/arbitrate_theme.rs — commande d'administration avec auteur et date du jour", "src/application/use_cases/interest_declaration_fakes.rs — double en mémoire d'un dépôt"]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "Un brouillon se modifie en changeant de révision, ou disparaît sans trace",
   "rmcu": "RM-06, RM-09 / CU-01",
   "steps": ["3. Un brouillon se modifie ou s'abandonne sans laisser de trace"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "revise_conviction_draft::tests, abandon_conviction_draft::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["revise_conviction_draft.replaces_the_draft_and_raises_its_revision", "revise_conviction_draft.does_not_report_the_entry_as_its_own_duplicate", "revise_conviction_draft.reports_another_entry_for_the_same_ruling", "revise_conviction_draft.keeps_the_draft_when_the_new_content_is_refused", "revise_conviction_draft.fails_not_found_for_an_unknown_entry", "revise_conviction_draft.refuses_an_entry_already_published", "abandon_conviction_draft.erases_a_draft_never_published", "abandon_conviction_draft.fails_not_found_for_an_unknown_entry", "abandon_conviction_draft.refuses_an_entry_already_published"],
   "full": ["src/application/use_cases/revise_conviction_draft.rs (to create)", "src/application/use_cases/abandon_conviction_draft.rs (to create)"],
   "bounded": ["src/application/use_cases/conviction_fakes.rs (nouveau, créé en C2)", "src/application/use_cases/draft_conviction.rs (nouveau, créé en C2)", "src/domain/conviction.rs (nouveau, créé en C2)"],
   "observation": "entrées restantes dans InMemoryConvictions ; révision",
   "outOfScope": "correction d'une entrée publiée (F3)",
   "toCreate": ["src/application/use_cases/revise_conviction_draft.rs", "src/application/use_cases/abandon_conviction_draft.rs"],
   "production": ["src/application/use_cases/revise_conviction_draft.rs", "src/application/use_cases/abandon_conviction_draft.rs", "src/application/use_cases/draft_conviction.rs (nouveau, créé en C2)", "src/application/use_cases/mod.rs", "src/domain/conviction.rs (nouveau, créé en C2)"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/application/use_cases/arbitrate_theme.rs — commande d'administration"],
   "scenarios": "refuses_an_entry_already_published : entrée publiée sans brouillon construite par Conviction::restore ; l'entrée reste inchangée"
  },
  {
   "id": "C4",
   "decisions": "H1 — réponse de l'utilisateur : « Oui lève le refus, comment on peut faire ? ». Passe après C1 et C2, avec son contrat complet ; test ignoré par défaut, lancé avec `-- --ignored --test-threads=1` sur un Postgres jetable, jamais sur la base du `DATABASE_URL` de l'environnement. H3 — réponse de l'utilisateur : « Remplace H2. Postgres jetable déjà lancé, ne pas appeler Docker ni psql. Lancer : DATABASE_URL=postgresql://postgres:jetable@127.0.0.1:55432/qvq_test cargo test --test conviction_read_back -- --ignored --test-threads=1. Toujours passer cette DATABASE_URL explicitement : celle de l'environnement est la base de dev, interdite ici. “8 ignored” ne vaut ni RED ni GREEN : les 8 tests doivent s'exécuter. Si la migration est modifiée après avoir été jouée, utiliser la base vierge qvq_test_2 à la même adresse. Skill tests-integration-tests absent : suivre tests/interest_declarations_read_back.rs. Reprendre à C4, C1 à C3 conservés. »",
   "wave": 4,
   "behaviour": "Un brouillon est conservé, relu tel quel et effacé, même quand sa fiche disparaît",
   "rmcu": "RM-04, RM-05, RM-09 / CU-01",
   "steps": ["1. Une condamnation complète et sourcée est enregistrée en brouillon, toute saisie incomplète est refusée avec le champ en cause", "3. Un brouillon se modifie ou s'abandonne sans laisser de trace"],
   "level": "IT",
   "skill": "tests-integration-tests",
   "testClass": "conviction_read_back",
   "fixture": "Postgres jetable, acteurs et candidature fictifs",
   "methods": ["conviction_read_back.reads_a_draft_back_as_written", "conviction_read_back.replaces_the_draft_content_on_save", "conviction_read_back.refuses_to_save_an_erased_entry", "conviction_read_back.leaves_no_row_after_an_abandoned_draft", "conviction_read_back.finds_the_entries_decided_on_a_date", "conviction_read_back.names_every_fiche_of_a_person_including_the_linked_deputy", "conviction_read_back.keeps_an_entry_whose_candidate_was_removed", "conviction_read_back.names_the_fiches_designated_by_another_published_entry_of_the_same_person"],
   "full": ["tests/conviction_read_back.rs (to create)"],
   "bounded": ["src/application/ports/conviction_repository.rs (nouveau, créé en C2)", "src/domain/conviction.rs (nouveau, créé en C2)", "tests/candidate_deputy_link_read_back.rs"],
   "observation": "entrée relue égale à l'entrée écrite ; lignes restantes en SQL ; fiches triées par nature",
   "outOfScope": "retrait et traces (F2)",
   "toCreate": ["src/infrastructure/persistence/pg_conviction_repository.rs"],
   "production": ["src/infrastructure/persistence/pg_conviction_repository.rs", "src/infrastructure/persistence/mod.rs"],
   "ripple": [],
   "boundedGreen": ["src/infrastructure/persistence/pg_candidate_repository.rs"],
   "models": ["src/infrastructure/persistence/pg_interest_declaration_repository.rs — écriture en transaction et relecture par personne", "tests/interest_declarations_read_back.rs — test ignoré sur Postgres jetable"],
   "scenarios": "l'autre entrée publiée est semée en SQL, même identifiant Wikidata"
  },
  {
   "id": "C5",
   "wave": 5,
   "behaviour": "La liste d'administration rend chaque entrée avec ses fiches, son brouillon et sa version publiée",
   "rmcu": "RM-06, RM-11 / CU-01",
   "steps": ["4. Les brouillons ne sont lus et écrits que par le mainteneur authentifié"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "list_convictions::tests, conviction_dto::tests",
   "fixture": "InMemoryConvictions et entrées en ligne",
   "methods": ["list_convictions.returns_every_entry_with_its_fiches", "conviction_dto.maps_a_draft_with_its_revision_fiches_and_sources", "conviction_dto.maps_a_saved_draft_to_its_identifier", "conviction_dto.maps_possible_duplicates_without_a_saved_identifier", "conviction_dto.reads_a_request_with_missing_fields_as_empty_values", "conviction_dto.maps_a_published_version", "conviction_dto.names_the_field_of_an_unreadable_date", "conviction_dto.reads_a_blank_date_as_missing"],
   "full": ["src/application/use_cases/list_convictions.rs (to create)", "src/api/conviction_dto.rs (to create)"],
   "bounded": ["src/application/use_cases/conviction_fakes.rs (nouveau, créé en C2)", "src/domain/conviction.rs (nouveau, créé en C2)"],
   "observation": "JSON sérialisé ; commande obtenue de la requête",
   "outOfScope": "routes (C6), signalements de revérification (F3)",
   "toCreate": ["src/application/use_cases/list_convictions.rs", "src/api/conviction_dto.rs"],
   "production": ["src/application/use_cases/list_convictions.rs", "src/application/use_cases/mod.rs", "src/api/conviction_dto.rs", "src/api/mod.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/api/declaration_dto.rs — réponse par personne et tests de forme"]
  },
  {
   "id": "C6",
   "wave": 6,
   "behaviour": "Les routes de saisie servent le mainteneur authentifié et personne d'autre",
   "rmcu": "RM-06, RM-10, RM-11 / CU-01",
   "steps": ["4. Les brouillons ne sont lus et écrits que par le mainteneur authentifié"],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "conviction_admin_route",
   "fixture": "application montée avec un dépôt de condamnations doublé, pool connect_lazy",
   "methods": ["conviction_admin_route.saves_a_draft_and_returns_its_identifier", "conviction_admin_route.answers_possible_duplicates_without_saving", "conviction_admin_route.refuses_an_incomplete_entry_naming_the_field", "conviction_admin_route.revises_a_draft", "conviction_admin_route.abandons_a_draft", "conviction_admin_route.answers_not_found_for_an_unknown_entry", "conviction_admin_route.lists_the_entries_without_allowing_any_cache"],
   "full": ["tests/conviction_admin_route.rs (to create)"],
   "bounded": ["tests/actor_declarations_route.rs"],
   "observation": "statut, corps JSON, en-tête Cache-Control: no-store",
   "outOfScope": "publication et retrait (F2)",
   "toCreate": ["src/api/handlers/conviction_handlers.rs", "frontend/src/pages/ConvictionAdminPage.tsx", "frontend/src/components/convictions/ConvictionForm.tsx"],
   "production": ["src/api/handlers/conviction_handlers.rs", "src/api/handlers/mod.rs", "src/api/routes.rs", "frontend/src/pages/ConvictionAdminPage.tsx", "frontend/src/components/convictions/ConvictionForm.tsx", "frontend/src/main.tsx"],
   "ripple": ["src/lib.rs — champ AppState conviction_repository: Arc<dyn ConvictionRepository>", "src/main.rs — PgConvictionRepository câblé dans AppState", "tests/actor_declarations_route.rs — champ conviction_repository dans AppState", "tests/candidate_deputy_link_route.rs — champ conviction_repository dans AppState", "tests/deputy_initiatives_route.rs — champ conviction_repository dans AppState", "tests/deputy_profile_route.rs — champ conviction_repository dans AppState", "tests/deputy_votes_route.rs — champ conviction_repository dans AppState", "tests/reels_method_route.rs — champ conviction_repository dans AppState", "tests/trial_reel_route.rs — champ conviction_repository dans AppState", "tests/write_routes_guard.rs — champ conviction_repository dans AppState"],
   "boundedGreen": ["frontend/src/lib/adminToken.ts", "frontend/src/components/AdminTokenField.tsx", "src/api/clock.rs", "src/api/conviction_dto.rs (nouveau, créé en C5)", "src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en C4)"],
   "models": ["src/api/handlers/theme_handlers.rs — écriture d'administration et traduction des erreurs", "frontend/src/pages/ThemeArbitrationPage.tsx — écran d'administration avec jeton"]
  },
  {
   "id": "C7",
   "wave": 7,
   "behaviour": "Les trois routes de saisie et la liste d'administration sont fermées sans jeton du jour",
   "rmcu": "RM-11 / CU-01",
   "steps": ["4. Les brouillons ne sont lus et écrits que par le mainteneur authentifié"],
   "guard": true,
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "write_routes_guard",
   "fixture": "guarded_router existant",
   "methods": ["write_routes_guard.every_write_route_requires_a_token", "write_routes_guard.a_stale_token_passes_no_write_route", "write_routes_guard.refuses_the_conviction_list_without_a_token"],
   "full": ["tests/write_routes_guard.rs"],
   "bounded": ["src/api/routes.rs"],
   "observation": "401 sans jeton et avec un jeton périmé",
   "scenarios": "WRITE_ROUTES reçoit /api/admin/condamnations, /api/admin/condamnations/1/brouillon et /api/admin/condamnations/1/abandon ; le GET de liste a son propre test ; verte d'emblée, les routes étant déjà sous la garde",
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
| H1 | Oui lève le refus, comment on peut faire ? | user decision |
| H2 | C'est bon, Docker est up (remplacée par H3) | user decision |
| H3 | Remplace H2. Postgres jetable déjà lancé, ne pas appeler Docker ni psql. Lancer : DATABASE_URL=postgresql://postgres:jetable@127.0.0.1:55432/qvq_test cargo test --test conviction_read_back -- --ignored --test-threads=1. Toujours passer cette DATABASE_URL explicitement : celle de l'environnement est la base de dev, interdite ici. « 8 ignored » ne vaut ni RED ni GREEN : les 8 tests doivent s'exécuter. Si la migration est modifiée après avoir été jouée, utiliser la base vierge qvq_test_2 à la même adresse. Skill tests-integration-tests absent : suivre tests/interest_declarations_read_back.rs. Reprendre à C4, C1 à C3 conservés. | user decision |
