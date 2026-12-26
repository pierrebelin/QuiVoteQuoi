# HATVP-PLAN — Déclarations d'intérêts publiées par la HATVP

> Plan dérivé de `todo/hatvp/SPEC-hatvp.md`.
> Fiches de lot : `HATVP-PLAN-F1.md`, `HATVP-PLAN-F2.md`, `HATVP-PLAN-F3.md`.

## 0. Résumé <!-- kit:summary -->

**Progress**: `0 / 3` (`0 %`)

### Batch execution

| Batch | Intent | RM/CU | Depends on | Repo | Execution | Reason |
|-------|--------|-------|------------|------|-----------|--------|
| F1 | La dernière déclaration d'intérêts publiée de chaque député est tenue à jour | RM-01, RM-03, RM-05, RM-06, RM-07, RM-09 / CU-01 | — | . | sequential | fondation : domaine, source, table |
| F2 | Le lecteur consulte l'onglet Déclarations d'un député | RM-05, RM-07, RM-08, RM-09, RM-10 / CU-02 | F1 | . | sequential | lit ce que F1 conserve |
| F3 | Les membres du Gouvernement ont aussi leurs déclarations | RM-02, RM-04, RM-05, RM-08 / CU-01, CU-02 | F2 | . | sequential | étend le rattachement de F1 et l'écran de F2 |

### Batch F1 — Les déclarations des députés sont lues, rattachées et conservées — ✅ DONE (2026-12-26)
- [ ] 1. Une déclaration de député est rattachée par son identifiant, et la dernière publiée est retenue
- [ ] 2. Le contenu est repris tel que déclaré, sans le nom des collaborateurs
- [ ] 3. Chaque ingestion aligne le site sur ce que la HATVP publie
- [ ] 4. La HATVP est suivie au journal et mise à jour avec les autres sources

### Batch F2 — Le lecteur consulte l'onglet Déclarations d'un député — ✅ DONE (2026-12-26)
- [ ] 1. L'API rend les déclarations d'une personne et leur état
- [ ] 2. L'onglet Déclarations liste les rubriques fermées et montre chaque état

### Batch F3 — Les déclarations des membres du Gouvernement — ✅ DONE (2026-12-26)
- [ ] 1. Une déclaration de ministre est rattachée par un nom complet unique, sinon listée
- [ ] 2. La fiche d'un membre du Gouvernement montre ses déclarations, une section par qualité

## 1. Périmètre <!-- kit:scope -->

- **Spec** : `todo/hatvp/SPEC-hatvp.md`
- **Bounded context** : acteurs (députés, membres du Gouvernement) et leurs déclarations.
- **Layers** : domaine, application, infrastructure (HATVP, Postgres), API, front.
- **Reuse** : chaîne d'ingestion des décrets (#1520), formes comparables et table des noms de `government_decree.rs`, `DeputyProfileRepository::list_deputies`, `GovernmentHistory`, journal d'ingestion, onglets de la fiche député, tiroir d'un membre du Gouvernement.
- **Coût mesuré** : `AppState` est construit dans `src/main.rs` et dans 7 suites de routes ; `IngestionSource::ALL` est affirmé dans `refresh_all.rs`, `describe_freshness.rs`, `freshness_dto.rs` et `tests/ingestion_sources_match_migration.rs`.
- **Out of scope** : patrimoine des ministres (RM-02), qui attend une confirmation juridique écrite et fera l'objet d'un plan à part ; sénateurs, élus locaux, historique, recherche (spec §10).
- **Assumptions** : contenu relu une fois par jour et non à chaque passe (spec CU-01 et RM-06, modifiées le 26/12/2026, à confirmer par Pierre Belin) ; maquette du tiroir ministre à valider avant F3, F1 et F2 n'en dépendent pas.
- **Non-applicable rules** <!-- kit:na-rules --> : DDD-07 : N/A — aucune mutation persistée par événement, l'instantané est écrit tel quel.

## 2. Traçabilité <!-- kit:traceability -->

<!-- kit:cols item,owner,batch -->
| RM/CU | Code owner(s) | Batch |
|-------|---------------|-------|
| CU-01 — mettre à jour | `RefreshInterestDeclarations`, étape de `RefreshAll` | F1, F3 |
| CU-02 — consulter | `GetActorDeclarations` → `GET /api/acteurs/{uid}/declarations` → `Declarations` | F2, F3 |
| RM-01 — aucun patrimoine de député | `DeclarationKind::parse`, contrôle du type dans la lecture du XML | F1 |
| RM-02 — patrimoine des ministres | exclu ; renvoi vers la HATVP | F3 |
| RM-03 — rattachement par identifiant | `DeclarationPlan::from_listing` | F1 |
| RM-04 — ministre sans ambiguïté, sinon listé | `DeclarationPlan::from_listing`, `UnattachedReason` | F1 (liste), F3 |
| RM-05 — dernière publiée | `DeclarantPlan::published` | F1 |
| RM-06 — retrait suivi | `DeclarantRecord::settle`, `replace_all` | F1 |
| RM-07 — collaborateurs sans nom | `InterestDeclaration::from_raw` | F1, F2 (mention) |
| RM-08 — source sur chaque bloc | `DeclarationDto`, `DeclarationSection` | F2 |
| RM-09 — tel que déclaré | `DeclaredEntry` en texte, `splitWithheld`, `withUnit` | F1, F2 |
| RM-10 — aucun agrégat | ensemble exact de clés de la réponse | F2 |
| Journal d'ingestion (spec §8) | `IngestionSource::InterestDeclarations`, RM-F2 de la spec de fraîcheur | F1 |
| Mentions existantes (spec §8) | limites de la fiche député, charte §10 | F2 |
| T1 — lecture une à une | Lire les déclarations une à une | F1 |
| T2 — débit | Liste à chaque passe, contenu une fois par jour | F1 |
| T3 — indicateur « modificative » | La liste dit si la déclaration est modificative | F1 |

## 3. Conception DDD et architecture <!-- kit:ddd-design -->

| RM/CU | Owning aggregate | Invariant / code consequence | Consistency | Batch |
|-------|------------------|------------------------------|-------------|-------|
| RM-01 / CU-01 | `ListedDeclaration` | une nature hors intérêts n'existe pas dans le type : aucun appel ne peut la demander | — | F1 |
| RM-05, RM-06 / CU-01 | `DeclarantRecord` | au plus une déclaration par personne et qualité ; un retrait efface la ligne | une transaction pour l'instantané | F1 |
| RM-07 / CU-01 | `InterestDeclaration` | seule construction depuis la source : celle qui masque | — | F1 |
| RM-04 / CU-01 | `DeclarationPlan` | zéro ou plusieurs correspondances → non rattachée | — | F3 |

## 4. Éléments transverses <!-- kit:cross-cutting -->

- **DI** : `AppState` reçoit `interest_declaration_source` et `interest_declaration_repository` (F1).
- **Routes** : `POST /api/declarations/refresh` (F1, jeton) ; `GET /api/acteurs/{uid}/declarations` (F2). Aucune collision.
- **Bounds** (APP-05) : taille d'une réponse HATVP et lectures simultanées bornées par l'adaptateur ; au plus deux lignes par lecture d'API.
- **Migrations** : `migrations/20261226120000_create_interest_declarations.sql` (F1), jouée au démarrage du binaire.
