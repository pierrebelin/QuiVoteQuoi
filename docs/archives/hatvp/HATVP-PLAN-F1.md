# HATVP-PLAN-F1 — Les déclarations des députés sont lues, rattachées et conservées — ✅ DONE (2026-12-26)

> Lot F1 du plan `HATVP-PLAN.md`. Spec : `todo/hatvp/SPEC-hatvp.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail des signatures ; **Cycles** les tests, les chemins exacts et l'ordre des cycles TDD.

## Intention <!-- kit:intent -->

Tenir en base la dernière déclaration d'intérêts publiée de chaque député (CU-01). **RM** : RM-01, RM-03, RM-04 (liste des non rattachées), RM-05, RM-06, RM-07, RM-09 | **CU** : CU-01

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-02, DDD-03, DDD-04, DDD-05, DDD-06, DDD-08, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-03, APP-04, APP-05, PERF-01 |
| Owning aggregate | `DeclarantRecord`, une personne et une qualité ; `DeclarationPlan` décide, le use case orchestre |
| Invariants | RM-01 : `DeclarationKind::parse` n'accepte que dia, diam, di, dim, donc aucun nom de fichier de patrimoine ne sort de la liste ; RM-05 : un enregistrement porte au plus une déclaration ; RM-07 : `InterestDeclaration` ne se construit que par `from_raw`, qui masque |
| Consistency | une transaction remplace l'instantané entier ; échec → rollback, le précédent reste |
| Events | N/A — instantané écrit tel quel |
| Access cost | base : 2 lectures (instantané, députés), 1 écriture par lots. HATVP : 1 liste par passe ; contenus nouveaux ou lus depuis plus de 20 h, au plus un par député, six à la fois. Coût lié au nombre de députés, assumé (PERF-01) : la source n'offre pas d'autre lecture sans patrimoine |

## Décisions <!-- kit:decisions -->

### ADR-013 — Une déclaration est conservée en un document, dans un instantané remplacé
Choix : une ligne par personne et par qualité dans `interest_declarations`, rubriques en JSONB ; chaque ingestion remplace l'instantané en une transaction.
Pourquoi : RM-06 (un retrait efface aussi le contenu) et RM-10 (rien ne se compte ni ne se cherche entre personnes).
Rejeté : une table par rubrique (neuf tables lues seulement ensemble) ; historique des versions (hors périmètre, RM-05).
Conséquences : aucune requête ne filtre sur le contenu d'une rubrique ; une donnée retirée par la HATVP ne survit nulle part en base, sauvegardes exceptées.
Links : RM-05, RM-06, RM-10

### ADR-014 — Une donnée de tiers est retirée par le domaine avant toute conservation
Choix : la source rend les noms de collaborateurs à part ; `InterestDeclaration::from_raw` les masque et les oublie. Ni base, ni journal, ni message d'erreur ne les reçoit.
Pourquoi : RM-07, D-02 — ce qui n'est pas conservé ne fuit pas.
Rejeté : masquer à l'affichage (les noms seraient en base et dans l'API) ; masquer dans la lecture du XML (règle métier hors du domaine).
Conséquences : toute reprise future de données de tiers, patrimoine des ministres compris, passe par une construction du domaine qui masque.
Links : RM-07, D-02

### Lire les déclarations une à une
Choix : `liste.csv`, puis `/livraison/dossiers/<fichier>.xml` des seules déclarations retenues ; jamais `declarations.xml`.
Pourquoi : le fichier fusionné peut contenir des patrimoines (RM-01).
Rejeté : fichier fusionné filtré à la lecture (86 Mo, et du patrimoine transiterait par le serveur).
Links : T1, RM-01

### Liste à chaque passe, contenu une fois par jour
Choix : contenu relu si le document est nouveau ou si sa lecture a plus de `CONTENT_REREAD_AFTER` (20 h, pour tenir les 24 h de RM-06 avec une passe toutes les 2 h) ; six lectures à la fois, dans l'adaptateur.
Pourquoi : l'ingestion tourne toutes les 2 h ; tout relire ferait environ 7 000 lectures par jour chez la HATVP pour des changements rares.
Rejeté : tout relire à chaque passe ; ne jamais relire (une occultation tardive serait manquée, RM-06).
Links : T2, RM-06

### La liste dit si la déclaration est modificative
Choix : nature prise dans `type_document` de la liste ; l'indicateur du XML est ignoré. Du XML, seul `typeDeclaration/id` est contrôlé (DIA ou DI, sinon rejet).
Pourquoi : l'indicateur contredit la liste dans 201 cas sur 1 188 ; une modificative porte elle aussi le type DIA.
Rejeté : faire foi à l'indicateur du contenu.
Links : T3, RM-01, RM-05

### Une liste qui chute est refusée, sauf confirmation
Choix : moins de la moitié des députés déclarants de l'instantané précédent → `ListingShrunk`, rien n'est écrit. Déclarant = tout état sauf `NothingPublished` sans dépôt en attente. `POST /api/declarations/refresh?accepter_chute=true` lève le contrôle pour une passe.
Pourquoi : spec CU-01, erreurs ; une dissolution vide la liste pour de vrai.
Rejeté : variable d'environnement (oubliée, elle désactiverait le contrôle durablement).
Links : CU-01, RM-06

### Les déclarations passent juste après le référentiel
Choix : étape de `RefreshAll` entre le référentiel et les dossiers ; `InterestDeclarations` est la deuxième valeur de `IngestionSource::ALL`.
Pourquoi : un échec des dossiers arrête la passe (`refresh_all.rs:208`) ; les retraits de RM-06 n'en dépendent pas.
Rejeté : étape en fin de passe, après les décrets (un incident de l'Assemblée garderait en ligne une déclaration retirée).
Links : RM-06

### Dépendance `csv`
Choix : crate `csv` pour la liste (point-virgule, guillemets).
Pourquoi : des champs cités existent ; la règle de citation ne se réécrit pas à la main.
Links : CU-01

- Borne basse des dépôts : constante `CURRENT_LEGISLATURE_FIRST_MANDATES` (8 juillet 2024), et non `CURRENT_LEGISLATURE_OPENING` (18 juillet) : des députés ont déposé dès le 8.
- Rapprochement par nom réservé à un usage négatif : un député homonyme d'une déclaration sans identifiant passe « non reprise » s'il n'a rien de rattaché ; s'il a sa propre déclaration, il la garde (RM-03).
- Masquage d'une partie de nom, dans sa ligne : mots de quatre lettres et plus, particules exclues (« de », « la », « du », « des », « le »), pour ne pas abîmer le texte (RM-09).
- Skills de test : `tests-unit-tests` et `tests-integration-tests` sont cités comme dans les plans déjà livrés ; les conventions viennent de `.claude/rules/*.md`.

### Fichiers hors lot
Présents au démarrage du lot, à isoler au commit : `.opencode/.gitignore`, `opencode.json`.

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : doublures écrites à la main ; on observe l'instantané, les documents demandés et le résumé. Noms de personnes inventés dans tous les tests : aucun extrait réel de tiers n'entre au dépôt.

**Périmètre de non-régression** : `cargo test --lib declaration`, `cargo test --lib refresh_all`, `cargo test --lib freshness`, `cargo test --test ingestion_sources_match_migration --test write_routes_guard` ; `cargo test --test interest_declarations_read_back -- --ignored --test-threads=1` avec `DATABASE_URL` vers une base jetable.

**Vert global** : `cargo test --locked` ; suites ignorées autres que `interest_declarations_read_back` non jouées (autres données, réseau).

**E2E** : omis — aucune opération enchaînée par un utilisateur.

## Éléments de code <!-- kit:code-elements -->

### Domaine

**`src/domain/declaration_listing.rs`** — _nouveau_
- `enum DeclarantCapacity { Deputy, GovernmentMember }`, `enum DeclarationKind { Initial, Amended }` : `as_str`, `parse(&str) -> Option<Self>` ; `DeclarationKind::parse` ne connaît que `dia`, `di`, `diam`, `dim`
- `struct ListedDeclaration` : qualité, nature, prénom, nom, `assembly_id: Option<String>`, `deposited_on: Option<NaiveDate>`, `published_on: Option<NaiveDate>`, `document: Option<DocumentName>`, `page_path` ; `from_listing(NewListedDeclaration) -> Option<Self>` : `None` hors intérêts ou hors députés (F3 ouvre aux membres)
- `struct DocumentName(String)` : lettres, chiffres, tiret, point, extension `.xml` ; tout autre texte est refusé (le nom entre dans une URL)
- `is_same_full_name(a: &str, first_name: &str, last_name: &str) -> bool`, dans `government_decree.rs` à côté de `is_same_person` : égalité des formes comparables, table des noms différents comprise
- `struct Declarant` : `actor_uid`, prénom, nom, qualité, `since: NaiveDate`
- `DeclarationPlan::from_listing(listed: Vec<ListedDeclaration>, declarants: &[Declarant]) -> Self` : `PA` + identifiant ; dépôts antérieurs à `since` écartés ; tri dépôt décroissant puis modificative
- `DeclarantPlan` : `published() -> &[ListedDeclaration]`, `pending_since() -> Option<NaiveDate>` (seulement si plus récent que le dernier publié), `is_carried() -> bool`
- `unattached() -> &[UnattachedDeclaration]` ; `enum UnattachedReason { NoIdentifier, UnknownPerson }`
- `declaring_deputies() -> usize`

**`src/domain/interest_declaration.rs`** — _nouveau_
- `RawDeclaration` : rubriques et noms de collaborateurs lus par la source ; `Debug` écrit à la main, sans les noms
- `InterestDeclaration::from_raw(listed: &ListedDeclaration, raw: RawDeclaration, read_at: DateTime<Utc>) -> Self` : masque (RM-07) ; `restore(...)` pour la relecture en base
- `DeclaredSection { kind: SectionKind, content: SectionContent }` ; `SectionKind` : neuf valeurs, `ALL` dans l'ordre du document ; `SectionContent { DeclaredNothing, LeftBlank, Entries(Vec<DeclaredEntry>) }`
- `DeclaredEntry` : `title`, `detail`, `comment`, `start`, `end` (textes `MM/AAAA` tels quels), `kept: Option<bool>`, `remuneration: Option<Remuneration>`, `holding: Option<Holding>`
- `Remuneration { basis: Option<String>, years: Vec<YearlyAmount> }`, montants en texte ; `Holding` : évaluation, revenu, capital détenu, nombre de parts, activité de conseil, organisme de conseil, en texte
- constantes `COLLABORATOR_NOTICE` (« [nom non repris] ») et `WITHHELD_MARKER` (« [Données non publiées] »)
- `DeclarantRecord { actor_uid, capacity, state }` ; `DeclarationState { Published { declaration, pending_since }, NothingPublished { pending_since }, NotCarried }`
- `DeclarantRecord::settle(plan: &DeclarantPlan, previous: Option<DeclarantRecord>, fetched: Option<InterestDeclaration>) -> Self` : nouveau contenu ; à défaut le précédent si son document est encore dans `published()` ; sinon `NotCarried` ; sans document publié : `NothingPublished`, ou `NotCarried` si `is_carried()` est faux

**`src/domain/legislature.rs`** — _modifié_ : `CURRENT_LEGISLATURE_FIRST_MANDATES`
**`src/domain/government_decree.rs`** — _modifié_ : `is_same_full_name` ajoutée ; `is_same_person`, qui accepte un nom contenu dans un texte, reste réservée aux décrets
**`src/domain/ingestion.rs`** — _modifié_ : `IngestionSource::InterestDeclarations`, code `interest_declarations`, deuxième de `ALL`

### Application

**`InterestDeclarationSource`** (`src/application/ports/interest_declaration_source.rs`) — _nouveau_
- `async fn list_declarations(&self) -> Result<Vec<ListedDeclaration>, SourceError>`
- `async fn fetch_declarations(&self, documents: &[DocumentName]) -> Vec<(DocumentName, Result<RawDeclaration, SourceError>)>`

**`InterestDeclarationRepository`** (`src/application/ports/interest_declaration_repository.rs`) — _nouveau_
- `async fn load_all(&self) -> Result<Vec<DeclarantRecord>, RepositoryError>`
- `async fn load_for(&self, uid: &ActorUid) -> Result<Vec<DeclarantRecord>, RepositoryError>`
- `async fn replace_all(&self, records: &[DeclarantRecord]) -> Result<(), RepositoryError>`

**`RefreshInterestDeclarations`** (`src/application/use_cases/refresh_interest_declarations.rs`) — _nouveau_
- `new(source, repository, deputies: &dyn DeputyProfileRepository)`, puis `journaling` ajouté par C6 avec la source du journal
- `execute(&self, command: RefreshInterestDeclarationsCommand { now: DateTime<Utc>, accept_shrink: bool }) -> Result<InterestDeclarationsSummary, RefreshInterestDeclarationsError>`
- liste → députés (`list_deputies(CURRENT_LEGISLATURE)`) → plan → contrôle de chute → contenus à lire → `settle` → `replace_all` → journal
- `InterestDeclarationsSummary` : lues, conservées, illisibles (noms de documents), `unattached` ; `RefreshInterestDeclarationsError { Source, Repository, ListingShrunk { previous, listed } }`

**`RefreshAll`** — _modifié_ : deux ports et `deputies` dans `RefreshAllConfig` ; étape entre le référentiel et les dossiers ; `RefreshOutcome.interest_declarations`, `interest_declarations_anomaly`

### Infrastructure

**`HatvpDeclarationClient`** (`src/infrastructure/hatvp/declaration_client.rs`) — _nouveau_ : `https://www.hatvp.fr`, délais du client des décrets, User-Agent générique, six lectures à la fois, taille de réponse bornée
**`src/infrastructure/hatvp/listing_parsing.rs`**, **`src/infrastructure/hatvp/declaration_parsing.rs`** — _nouveaux_ : fonctions privées à l'adaptateur ; en-tête de liste contrôlé ; erreurs sans extrait du document
**`PgInterestDeclarationRepository`** (`src/infrastructure/persistence/pg_interest_declaration_repository.rs`) — _nouveau_ : formes serde privées pour le JSONB ; ligne illisible écartée et journalisée par son identifiant seul

### API

**`refresh_declarations`** (`src/api/handlers/declaration_handlers.rs`) — `POST /api/declarations/refresh?accepter_chute=<bool>`, derrière `require_admin_token` → résumé JSON
**`RefreshResponse`** (`src/api/dto.rs`) — _modifié_ : résumé et anomalie des déclarations

### Front

**`Freshness`** (`frontend/src/components/Freshness.tsx`) — _modifié_ : « les éléments votés depuis ne sont pas encore affichés » seulement si une source de l'Assemblée est en retard

## Cycles

```json
{
 "declaratives": ["migrations/20261226120000_create_interest_declarations.sql — mirrors migrations/20261223150000_create_government_decrees.sql; table interest_declarations (actor_uid FK cascade, capacity CHECK deputy|government_member, state CHECK, document_name, kind, deposited_on, published_on, page_path, pending_since, read_at, sections JSONB ; PK actor_uid+capacity) ; contrainte ingestion_checks_source réécrite avec 'interest_declarations'"],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "La liste de la HATVP donne pour chaque député sa dernière déclaration d'intérêts publiée, son dépôt en attente et les déclarations non rattachées",
   "rmcu": "RM-01, RM-03, RM-05 / CU-01",
   "steps": ["1. Une déclaration de député est rattachée par son identifiant, et la dernière publiée est retenue"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "declaration_listing::tests",
   "fixture": "valeurs construites en ligne",
   "methods": ["declaration_listing.should_attach_a_deputy_declaration_by_its_assembly_identifier", "declaration_listing.should_keep_the_latest_published_deposit_whether_initial_or_amended", "declaration_listing.should_prefer_the_amended_declaration_when_two_share_a_deposit_date", "declaration_listing.should_report_a_newer_deposit_still_waiting_for_publication", "declaration_listing.should_report_an_older_waiting_deposit_as_nothing_pending", "declaration_listing.should_never_list_a_wealth_declaration_nor_an_unknown_kind", "declaration_listing.should_leave_out_a_deposit_made_before_the_legislature_mandates", "declaration_listing.should_list_a_deputy_declaration_without_identifier_as_unattached", "declaration_listing.should_mark_a_deputy_named_like_an_unattached_declaration_as_not_carried", "declaration_listing.should_keep_the_attached_declaration_of_a_deputy_named_like_an_unattached_one"],
   "full": ["src/domain/declaration_listing.rs (to create)"],
   "bounded": ["src/domain/actor.rs", "src/domain/government_decree.rs"],
   "observation": "DeclarationPlan : par déclarant, documents publiés du plus récent au plus ancien, pending_since, not_carried ; unattached avec motif",
   "scenarios": "une ligne « dsp » et « dspm » livrées avec fichier, comme la vraie liste ; un type inconnu « dspfm »",
   "outOfScope": "membres du Gouvernement (F3) ; contenu (C2)",
   "toCreate": ["src/domain/declaration_listing.rs"],
   "production": ["src/domain/declaration_listing.rs", "src/domain/mod.rs", "src/domain/legislature.rs", "src/domain/government_decree.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/domain/deputy_roster.rs — vue de domaine construite depuis des lignes et testée en ligne"]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Le contenu d'une déclaration garde les mots déclarés, distingue néant et rubrique vide, et ne porte aucun nom de collaborateur",
   "rmcu": "RM-07, RM-09 / CU-01",
   "steps": ["2. Le contenu est repris tel que déclaré, sans le nom des collaborateurs"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "interest_declaration::tests",
   "fixture": "valeurs construites en ligne",
   "methods": ["interest_declaration.should_keep_declared_texts_and_amounts_unchanged", "interest_declaration.should_tell_a_section_declared_empty_from_one_left_blank", "interest_declaration.should_replace_every_collaborator_name_by_the_notice", "interest_declaration.should_mask_a_full_name_written_elsewhere_in_either_order", "interest_declaration.should_mask_a_part_of_the_name_inside_its_own_line", "interest_declaration.should_keep_a_word_equal_to_a_name_part_outside_that_line", "interest_declaration.should_keep_the_withheld_marker_of_the_source", "interest_declaration.should_leave_name_particles_in_the_text", "interest_declaration.should_settle_on_the_new_content_when_it_was_read", "interest_declaration.should_settle_on_the_previous_content_while_it_is_still_published", "interest_declaration.should_settle_on_not_carried_when_no_published_content_is_readable", "interest_declaration.should_settle_on_nothing_published_when_the_listing_has_no_document"],
   "full": ["src/domain/interest_declaration.rs (to create)"],
   "bounded": ["src/domain/declaration_listing.rs (nouveau, créé en C1)"],
   "observation": "InterestDeclaration.sections : textes à l'identique, SectionContent, « [nom non repris] » ; DeclarantRecord rendu par settle",
   "scenarios": "noms inventés ; casse et accents différents entre la ligne et le texte ; aucune somme n'existe dans le type",
   "outOfScope": "lecture du XML (C3)",
   "toCreate": ["src/domain/interest_declaration.rs"],
   "production": ["src/domain/interest_declaration.rs", "src/domain/mod.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/domain/vote_explanation.rs — texte verbatim porté par le domaine"]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "Les fichiers publiés par la HATVP sont lus sans perte, et un document qui n'est pas une déclaration d'intérêts est rejeté",
   "rmcu": "RM-01, RM-09 / CU-01",
   "steps": ["2. Le contenu est repris tel que déclaré, sans le nom des collaborateurs"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "hatvp parsing",
   "fixture": "extraits réduits et anonymisés, en ligne dans les modules",
   "methods": ["listing_parsing.should_read_every_column_the_listing_names", "listing_parsing.should_read_a_quoted_field_holding_a_separator", "listing_parsing.should_refuse_a_listing_without_the_expected_header", "declaration_parsing.should_read_the_nine_sections_in_document_order", "declaration_parsing.should_read_yearly_amounts_with_their_basis", "declaration_parsing.should_read_a_free_text_income_as_written", "declaration_parsing.should_refuse_a_wealth_declaration", "declaration_parsing.should_hand_over_collaborator_names_apart_from_the_sections", "declaration_parsing.should_never_name_a_person_in_a_parse_error"],
   "full": ["src/infrastructure/hatvp/listing_parsing.rs (to create)", "src/infrastructure/hatvp/declaration_parsing.rs (to create)"],
   "bounded": ["src/domain/interest_declaration.rs (nouveau, créé en C2)", "src/domain/declaration_listing.rs (nouveau, créé en C1)"],
   "observation": "Vec<ListedDeclaration> ; RawDeclaration ou SourceError::Parse sans contenu personnel",
   "outOfScope": "HTTP réel ; persistance (C4) ; orchestration (C5)",
   "toCreate": ["src/infrastructure/hatvp/listing_parsing.rs", "src/infrastructure/hatvp/declaration_parsing.rs", "src/infrastructure/hatvp/declaration_client.rs", "src/infrastructure/hatvp/mod.rs", "src/application/ports/interest_declaration_source.rs"],
   "production": ["src/infrastructure/hatvp/listing_parsing.rs", "src/infrastructure/hatvp/declaration_parsing.rs", "src/infrastructure/hatvp/declaration_client.rs", "src/infrastructure/hatvp/mod.rs", "src/infrastructure/mod.rs", "src/application/ports/interest_declaration_source.rs", "src/application/ports/mod.rs", "Cargo.toml"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/infrastructure/journal_officiel/decree_client.rs — client reqwest, délais, User-Agent, erreurs", "src/infrastructure/journal_officiel/decree_parsing.rs — lecture quick-xml et tests en ligne"]
  },
  {
   "id": "C4",
   "wave": 4,
   "behaviour": "L'instantané des déclarations écrit en base est relu à l'identique et remplace le précédent",
   "rmcu": "RM-05, RM-06 / CU-01",
   "steps": ["3. Chaque ingestion aligne le site sur ce que la HATVP publie"],
   "level": "IT",
   "skill": "tests-integration-tests",
   "testClass": "interest_declarations_read_back",
   "fixture": "base Postgres jetable (DATABASE_URL), migrations appliquées",
   "methods": ["interest_declarations_read_back.reads_back_a_published_declaration_with_its_sections", "interest_declarations_read_back.reads_back_one_record_per_capacity_for_a_deputy_who_is_a_government_member", "interest_declarations_read_back.reads_back_a_person_with_nothing_published_and_a_waiting_deposit", "interest_declarations_read_back.reads_back_a_person_whose_declarations_are_not_carried", "interest_declarations_read_back.removes_the_content_of_a_declaration_no_longer_published", "interest_declarations_read_back.keeps_the_previous_snapshot_when_a_write_fails", "interest_declarations_read_back.finds_nothing_for_an_unknown_person"],
   "full": ["tests/interest_declarations_read_back.rs (to create)"],
   "bounded": ["tests/deputy_records_read_back.rs", "src/domain/interest_declaration.rs (nouveau, créé en C2)", "src/domain/declaration_listing.rs (nouveau, créé en C1)", "src/application/ports/mod.rs"],
   "observation": "DeclarantRecord relus par load_all et load_for",
   "scenarios": "tests #[ignore] : RED et GREEN observés avec DATABASE_URL vers une base jetable",
   "outOfScope": "décision de relire ou de retirer (C5)",
   "toCreate": ["src/application/ports/interest_declaration_repository.rs", "src/infrastructure/persistence/pg_interest_declaration_repository.rs"],
   "production": ["src/application/ports/interest_declaration_repository.rs", "src/application/ports/mod.rs", "src/infrastructure/persistence/pg_interest_declaration_repository.rs", "src/infrastructure/persistence/mod.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/infrastructure/persistence/pg_government_decree_repository.rs — adaptateur sqlx et table dédiée", "tests/deputy_records_read_back.rs — suite ignorée sur base jetable"]
  },
  {
   "id": "C5",
   "wave": 5,
   "behaviour": "Une ingestion lit ce qui est nouveau ou lu depuis plus de vingt heures, retire ce qui n'est plus publié et ne touche à rien si la liste est suspecte",
   "rmcu": "RM-01, RM-04, RM-05, RM-06 / CU-01",
   "steps": ["3. Chaque ingestion aligne le site sur ce que la HATVP publie"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "refresh_interest_declarations::tests",
   "fixture": "doublures de interest_declaration_fakes.rs",
   "methods": ["refresh_interest_declarations.should_store_the_latest_declaration_of_each_deputy", "refresh_interest_declarations.should_never_ask_for_a_wealth_document", "refresh_interest_declarations.should_read_again_only_what_is_new_or_was_read_over_twenty_hours_ago", "refresh_interest_declarations.should_remove_a_declaration_the_listing_no_longer_publishes", "refresh_interest_declarations.should_keep_the_previous_content_when_a_document_is_unreadable_but_the_previous_one_is_still_published", "refresh_interest_declarations.should_not_carry_a_person_whose_only_document_is_unreadable", "refresh_interest_declarations.should_drop_the_previous_content_when_it_is_no_longer_published_and_the_new_one_is_unreadable", "refresh_interest_declarations.should_change_nothing_when_the_listing_is_unavailable", "refresh_interest_declarations.should_change_nothing_when_the_listing_loses_more_than_half_of_the_deputies", "refresh_interest_declarations.should_accept_a_shrunken_listing_when_the_maintainer_confirms_it", "refresh_interest_declarations.should_report_unattached_declarations_with_their_reason"],
   "full": ["src/application/use_cases/refresh_interest_declarations.rs (to create)", "src/application/use_cases/interest_declaration_fakes.rs (to create)"],
   "bounded": ["src/domain/declaration_listing.rs (nouveau, créé en C1)", "src/domain/interest_declaration.rs (nouveau, créé en C2)", "src/application/ports/interest_declaration_source.rs (nouveau, créé en C3)", "src/application/ports/interest_declaration_repository.rs (nouveau, créé en C4)"],
   "observation": "instantané en mémoire après execute ; documents demandés ; InterestDeclarationsSummary ; erreur ListingShrunk",
   "outOfScope": "journal et câblage (C6)",
   "toCreate": ["src/application/use_cases/refresh_interest_declarations.rs", "src/application/use_cases/interest_declaration_fakes.rs"],
   "production": ["src/application/use_cases/refresh_interest_declarations.rs", "src/application/use_cases/interest_declaration_fakes.rs", "src/application/use_cases/mod.rs"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/application/use_cases/refresh_government_decrees.rs — use case d'ingestion et ses tests", "src/application/use_cases/government_decree_fakes.rs — doublures écrites à la main"]
  },
  {
   "id": "C6",
   "wave": 6,
   "behaviour": "Un rafraîchissement complet met à jour les déclarations juste après le référentiel, en inscrit l'issue au journal, et leur échec n'arrête rien",
   "rmcu": "RM-06 / CU-01",
   "steps": ["4. La HATVP est suivie au journal et mise à jour avec les autres sources"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "refresh_all::tests, freshness_dto::tests, describe_freshness::tests",
   "fixture": "doublures existantes de refresh_all et interest_declaration_fakes.rs",
   "methods": ["refresh_all.should_refresh_interest_declarations_after_the_registry", "refresh_all.should_refresh_interest_declarations_even_when_the_dossier_source_fails", "refresh_all.should_record_one_check_per_source_in_refresh_order_when_full_refresh_succeeds", "refresh_all.should_keep_the_refresh_going_when_the_declaration_source_is_down", "refresh_all.should_record_failed_scrutins_check_and_keep_refreshing_when_scrutin_source_fails", "refresh_all.should_record_no_check_for_extraction_themes_nor_citations_when_full_refresh_runs", "freshness_dto.should_name_the_hatvp_as_a_followed_source", "describe_freshness.should_follow_the_hatvp_right_after_the_registry"],
   "full": ["src/application/use_cases/refresh_all.rs", "src/api/freshness_dto.rs", "src/application/use_cases/describe_freshness.rs"],
   "bounded": ["src/application/use_cases/journal_fakes.rs", "src/application/use_cases/interest_declaration_fakes.rs (nouveau, créé en C5)"],
   "observation": "sources du journal = IngestionSource::ALL (5) ; RefreshOutcome.interest_declarations et son anomalie ; libellé « Déclarations HATVP »",
   "outOfScope": "route dédiée (C7)",
   "toCreate": [],
   "production": ["src/domain/ingestion.rs", "src/application/use_cases/refresh_all.rs", "src/api/freshness_dto.rs", "src/api/dto.rs", "src/api/handlers/dossier_handlers.rs", "src/lib.rs", "src/main.rs", "src/application/use_cases/refresh_interest_declarations.rs (nouveau, créé en C5)"],
   "ripple": ["tests/deputy_profile_route.rs — deux champs de plus dans AppState", "tests/write_routes_guard.rs — deux champs de plus dans AppState", "tests/trial_reel_route.rs — deux champs de plus dans AppState", "tests/reels_method_route.rs — deux champs de plus dans AppState", "tests/candidate_deputy_link_route.rs — deux champs de plus dans AppState", "tests/deputy_votes_route.rs — deux champs de plus dans AppState", "tests/deputy_initiatives_route.rs — deux champs de plus dans AppState", "tests/ingestion_sources_match_migration.rs — lit aussi la contrainte réécrite par ALTER TABLE"],
   "boundedGreen": [],
   "models": ["src/application/use_cases/refresh_government_decrees.rs — étape non bloquante de RefreshAll"],
   "scenarios": "les tests existants de describe_freshness qui affirment quatre sources et des positions dans la liste, et celui de refresh_all sur l'arrêt des dossiers (aucune ligne scrutins ni amendements), sont adaptés à cinq sources"
  },
  {
   "id": "C7",
   "wave": 7,
   "behaviour": "Le mainteneur relance les seules déclarations et confirme une chute réelle de la liste, avec son jeton",
   "rmcu": "RM-06 / CU-01",
   "steps": ["4. La HATVP est suivie au journal et mise à jour avec les autres sources"],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "write_routes_guard",
   "fixture": "état d'application existant de write_routes_guard",
   "methods": ["write_routes_guard.refuses_the_declaration_refresh_without_the_admin_token", "write_routes_guard.refuses_an_unreadable_shrink_confirmation"],
   "full": ["tests/write_routes_guard.rs"],
   "bounded": ["src/lib.rs", "src/application/use_cases/refresh_interest_declarations.rs (nouveau, créé en C5)"],
   "observation": "401 sans jeton ; 400 si accepter_chute n'est ni true ni false ; RM-F2 de la spec de fraîcheur nomme cinq sources",
   "outOfScope": "contenu servi au lecteur (F2)",
   "toCreate": ["src/api/handlers/declaration_handlers.rs"],
   "production": ["src/api/handlers/declaration_handlers.rs", "src/api/handlers/mod.rs", "src/api/routes.rs", "frontend/src/components/Freshness.tsx", "todo/fraicheur/SPEC-fraicheur.md"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["src/api/handlers/dossier_handlers.rs — refresh_actor_registry, route d'ingestion journalisée"]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|-----------|---------------|
| H1 | Les textes de loi lus dans le recueil d'octobre 2024 n'ont pas changé (H1 de la spec) | Pierre Belin, sur Légifrance, avant la mise en ligne |
