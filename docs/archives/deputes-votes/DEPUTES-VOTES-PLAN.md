# DEPUTES-VOTES-PLAN — Députés de la 17e législature et leurs votes

> Plan dérivé de `todo/deputes-votes/SPEC-deputes-votes.md` (issue #1516).
> Fiches de lot : `DEPUTES-VOTES-PLAN-F1.md`, `DEPUTES-VOTES-PLAN-F2.md`, `DEPUTES-VOTES-PLAN-F3.md`.

## 0. Summary <!-- kit:summary -->

**Progress**: `0 / 3` (`0 %`)

### Batch execution

| Batch | Intent | RM/CU | Depends on | Repo | Execution | Reason |
|-------|--------|-------|------------|------|-----------|--------|
| F1 | La liste exhaustive des députés de la 17e et la fiche enrichie de leurs appartenances de groupe datées | RM-01, RM-02, RM-03, RM-08, RM-11, RM-13 / CU-01, CU-02 | — | . | sequential | fondation : port des fiches étendu, route `/api/deputes` |
| F2 | Les votes nominaux d'un député, filtrés et paginés, et sa participation « X sur Y » | RM-01, RM-02, RM-04 → RM-10, RM-12, RM-13 / CU-03, CU-04 | F1 | . | sequential | même module de routes, même `AppState`, mêmes suites de routes que F1 et F3 |
| F3 | Les initiatives d'un député : dossiers, amendements, explications de vote | RM-01, RM-02, RM-07, RM-08, RM-13 / CU-05 | F2 | . | sequential | même `AppState` (nouveau champ), mêmes `routes.rs`, `deputy_handlers.rs` et `main.rs` que F2 |

### Batch F1 — Liste des députés et fiche datée — ✅ DONE (2026-12-14)
- [ ] 1. La liste des députés de la législature est rangée par ordre alphabétique stable, avec le groupe en cours ou le dernier
- [ ] 2. La fiche d'un député présente ses appartenances de groupe datées
- [ ] 3. Les députés de la législature et leurs appartenances sont lus en base, mandats terminés compris
- [ ] 4. La liste et la fiche sont servies avec leurs liens officiels

### Batch F2 — Votes et participation d'un député — ✅ DONE (2026-12-14)
- [ ] 1. La participation compte X sur Y scrutins tenus pendant les périodes de mandat
- [ ] 2. Les votes d'un député sont lus en base avec le groupe publié au scrutin, filtrés par thème et position
- [ ] 3. Les votes et la participation d'un député de la législature sont rendus, un député sans vote recevant ses périodes de mandat
- [ ] 4. Les votes et la participation sont servis avec leurs liens officiels, sans taux ni rang

### Batch F3 — Initiatives d'un député — ✅ DONE (2026-12-14)
- [ ] 1. Les dossiers, amendements et explications de vote d'un député sont lus en base, du plus récent au plus ancien
- [ ] 2. Les initiatives d'un député de la législature sont rendues par nature, chaque amendement avec sa page officielle
- [ ] 3. Les initiatives sont servies avec leurs liens officiels

## 1. Scope <!-- kit:scope -->

- **Spec** : `todo/deputes-votes/SPEC-deputes-votes.md`
- **Bounded context** : acteurs (députés) et votes nominaux, en lecture seule.
- **Layers** : domain, application (ports, use cases), infrastructure (persistence Postgres), api (DTO, handlers, routes).
- **Reuse** :
  - `DeputyProfile`, `DeputyMandate`, `GroupPresidency`, `MembershipPeriod` (`src/domain/deputy.rs`, `actor.rs`) ;
  - le port `DeputyProfileRepository` et `PgActorRepository::load_profile`, le périmètre RM-01 de `DeputyProfile::from_records` et le message unique `DEPUTY_NOT_FOUND` ;
  - `VotePosition`, `NonVotingCause`, `scrutin_official_url` (`scrutin.rs`) ;
  - `ThemeRepository::families_of_scrutins` (thèmes hérités du texte débattu) et `FamilyCode::parse` ;
  - `SittingRecord::official_url`, `Actor::official_url`, les liens officiels des dossiers ;
  - les bornes `DEFAULT_PER_PAGE` / `MAX_PER_PAGE` de `browse_dossiers.rs`.
- **Coût mesuré** : `DeputyProfile` est cité dans 7 fichiers (src/api 1, src/application 3, src/domain 1, src/infrastructure 1, tests 1), et `DeputyProfileRepository` dans 7. `AppState` est construit dans 5 fichiers (`main.rs` et 4 suites de routes) : F2 et F3 y ajoutent chacun un champ.
- **Out of scope** : HATVP (#1519), photo (#1515), votes des législatures antérieures (D-05 de la spec), front (#1517, #1518), ingestion (aucune donnée nouvelle n'est ingérée), migrations (aucun changement de schéma).
- **Assumptions** :
  - Le lien officiel d'un amendement est `https://www.assemblee-nationale.fr/dyn/{législature}/amendements/{uid}`, vérifié le 2026-12-14 sur `AMANR5L17PO59047BTC1376P0D1N000005` (page « Amendement n°AE5 », texte 1376). Cela règle H1 de la spec.
  - H2 de la spec est réglée par le schéma : `scrutin_vote_corrections.actor_uid` est obligatoire (`migrations/20260803120000_create_scrutins.sql:78`).
  - H3 de la spec (le dernier mandat est celui dont la prise de fonction est la plus récente) est retenue et reste à valider par Pierre Belin.
  - Un mandat de la 17e sans date de prise de fonction publiée est écarté des périodes de mandat et de Y. Il reste visible sur la fiche.
- **Non-applicable rules** <!-- kit:na-rules --> : DDD-02, DDD-03, DDD-05, DDD-06, DDD-07, DDD-08, APP-03 — N/A, lecture seule : aucune commande, mutation, création ni persistance d'agrégat.
  - DDD-02 : N/A — aucune commande ne modifie d'état métier, tout est en lecture.
  - DDD-03 : N/A — aucune mutation d'agrégat.
  - DDD-05 : N/A — aucun agrégat n'en désigne un autre ; les vues de lecture portent des identifiants.
  - DDD-06 : N/A — aucune création ; les lectures passent par les constructeurs existants.
  - DDD-07 : N/A — aucune mutation persistée par événement.
  - DDD-08 : N/A — aucune commande d'écriture.
  - APP-03 : N/A — aucune persistance d'agrégat n'est écrite.

## 2. Traceability <!-- kit:traceability -->

<!-- kit:cols item,owner,batch -->
| RM/CU | Code owner(s) | Batch |
|-------|---------------|-------|
| CU-01 — lister les députés | `DeputyProfileRepository::list_deputies` → `ListDeputies` → `GET /api/deputes` | F1 |
| CU-02 — fiche d'un député | `PgActorRepository::load_profile` (appartenances) → `GetDeputyProfile` → `GET /api/deputes/{uid}` | F1 |
| RM-01 — périmètre 17e | `DeputyProfile::from_records` (existant), `list_deputies(legislature)` | F1, F2, F3 |
| RM-02 — message unique | `DEPUTY_NOT_FOUND` réutilisé sur toutes les routes `/api/deputes/{uid}/…` | F1, F2, F3 |
| RM-03 — ordre alphabétique stable | `DeputyRoster::from_entries` (clé de tri sans casse ni accents, puis uid) | F1 |
| RM-11 — appartenances datées | `DeputyGroupMembership`, `DeputyProfile::with_group_memberships`, `RosterGroup` | F1 |
| RM-08 — source officielle | `Actor::official_url`, `scrutin_official_url`, `amendment_official_url`, `SittingRecord::official_url`, `official_url` des dossiers | F1, F2, F3 |
| RM-13 — ni taux ni rang | ensemble de clés exact des réponses JSON, vérifié par les tests de route | F1, F2, F3 |
| CU-03 — votes d'un député | `DeputyVoteRepository::votes_of` → `ListDeputyVotes` → `GET /api/deputes/{uid}/votes` | F2 |
| CU-04 — participation | `DeputyVoteRepository::participation_ledger` → `Participation::count` → `GetDeputyParticipation` → `GET /api/deputes/{uid}/participation` | F2 |
| RM-04 — groupe publié au scrutin | `scrutin_votes.group_uid` lu par `votes_of`, sans jointure sur les appartenances | F2 |
| RM-05, RM-06 — X et Y | `MandatePeriods`, `Participation::count`, `PARTICIPATION_RULE` | F2 |
| RM-07 — du plus récent au plus ancien | tri de `votes_of` (date, numéro) et des lectures d'initiatives | F2, F3 |
| RM-09 — député sans vote | `DeputyVotesView::mandate_periods` | F2 |
| RM-10 — filtre de thème et lacune | `DeputyVoteQuery::family`, `DeputyVotePage::without_theme` | F2 |
| RM-12 — mise au point | `DeputyVote::correction` (position revendiquée, dysfonctionnement) | F2 |
| CU-05 — initiatives | `DeputyInitiativeRepository` → `BrowseDeputyInitiatives` → `GET /api/deputes/{uid}/dossiers`, `/amendements`, `/explications` | F3 |
| T1 — liste en une réponse ou paginée | Liste servie en une seule réponse | F1 |
| T2 — URL officielle des scrutins | Lien construit par `scrutin_official_url`, non stocké | F2 |
| T3 — calcul de Y | Y calculé à la lecture, sur un registre d'une ligne par scrutin | F2 |
| T4 — routes des initiatives | Une route par nature | F3 |
| T5 — fiche existante enrichie | Champs ajoutés, aucun champ retiré | F1 |
| T6 — tri sans accents | Tri dans le domaine | F1 |

## 3. DDD and Architecture design <!-- kit:ddd-design -->

| RM/CU | Owning aggregate | Invariant / code consequence | Consistency | Batch |
|-------|------------------|------------------------------|-------------|-------|
| RM-03, RM-11 / CU-01 | `DeputyRoster` (vue de lecture du domaine) | l'ordre et le groupe affiché sont calculés une fois dans le domaine ; ni le SQL ni l'API ne trient ni ne choisissent | lecture seule | F1 |
| RM-05, RM-06 / CU-04 | `Participation` (VO, `deputy_participation.rs`) | X ≤ Y par construction (un scrutin compte dans X seulement s'il compte dans Y) ; aucun pourcentage n'existe dans le type | lecture seule | F2 |
| RM-04, RM-10, RM-12 / CU-03 | `DeputyVote` (vue de lecture du port) | le groupe vient du décompte, jamais d'une appartenance ; la mise au point ne remplace jamais la position | lecture seule | F2 |
| RM-01, RM-02 / CU-02 → CU-05 | `DeputyProfile` (existant) | chaque use case passe par `load_profile` : un uid hors 17e donne `None`, puis le même 404 | lecture seule | F1, F2, F3 |

## 4. Cross-cutting elements (if applicable) <!-- kit:cross-cutting -->

- **DI** : `AppState` reçoit `deputy_votes` (F2) et `deputy_initiatives` (F3), câblés dans `src/main.rs` et dans les 4 suites de routes qui construisent l'état.
- **Routes** : `/api/deputes` (F1) ; `/api/deputes/{uid}/votes`, `/participation` (F2) ; `/api/deputes/{uid}/dossiers`, `/amendements`, `/explications` (F3). Aucune collision : seule `/api/deputes/{uid}` existe.
- **Bounds** (APP-05) : la pagination est normalisée à la création des requêtes par `DEFAULT_PER_PAGE` / `MAX_PER_PAGE` (`browse_dossiers.rs`). La liste n'est pas paginée : sa lecture est bornée par le nombre de mandats de la législature (environ 690).
- **Migrations** : aucune.
