# CANDIDATS-PLAN — Relier une candidature 2027 à sa fiche député par une source officielle

> Plan dérivé de `todo/candidats-2027/SPEC-liens-candidature-depute.md`.
> Fiches de lot : `CANDIDATS-PLAN-F1.md`, `CANDIDATS-PLAN-F2.md`.

## 0. Résumé <!-- kit:summary -->

**Avancement** : `0 / 2` (`0 %`)

### Batch execution

| Batch | Intent | RM/CU | Depends on | Repo | Execution | Reason |
|-------|--------|-------|------------|------|-----------|--------|
| F1 | Porter sur la candidature le lien sourcé vers un député, gardé par le domaine, la migration et le seed | RM-02, RM-03, RM-04, RM-06 / CU-01 | — | . | sequential | fondation : value object, colonnes, lecture persistée |
| F2 | N'exposer et n'afficher le lien que si la fiche député 17e existe, sa source à l'appui | RM-01, RM-02, RM-03, RM-05, RM-06 / CU-02 | F1 | . | sequential | consomme `DeputyLink` et la lecture persistée de F1 |

### Batch F1 — Le lien sourcé porté par la candidature — ✅ DONE (2026-12-23)
- [ ] 1. Un lien candidature → député n'existe qu'avec un identifiant AN et une source https:// libellée
- [ ] 2. Le registre des candidatures conserve et relit le lien sourcé de chaque candidature

### Batch F2 — Publier le lien vérifié et sa source sur la candidature — ✅ DONE (2026-12-23)
- [ ] 1. Le lien n'est publié que si la fiche du député existe en 17e, sa source à l'appui
- [ ] 2. La page de la candidature affiche le lien vers la fiche du député et sa source, sans conclure d'alignement

## 1. Périmètre <!-- kit:scope -->

- **Spec** : `todo/candidats-2027/SPEC-liens-candidature-depute.md`
- **Contexte** : candidatures 2027 et référentiel des députés (fiches 17e législature)
- **Couches** : domaine / application / infrastructure (persistance, script de seed) / API / frontend
- **Réutilisation** : `ActorUid`, `CandidateRecord`, `CandidateRepository::list_candidates`, `DeputyProfileRepository::list_deputies`, `CURRENT_LEGISLATURE`, `RosterEntry`, `InMemoryCandidates` et `InMemoryDeputyProfileRepository`, `CandidateDto`, `DeputyLink` frontend, `CandidateSources` (page de candidature et onglet Par candidature)
- **Hors périmètre** : appariement par nom (RM-01), route d'écriture du lien (l'enregistrement reste le seed, CU-01), affichage de votes sur la page de candidature (RM-05), préremplissage des liens (chaque source se vérifie candidature par candidature, RM-04)
- **Hypothèses** : H1 de la spec (source appréciée par l'éditeur) ; H2 retenue : le lien vit sur la candidature sans nouvelle table (D-03) ; aucun lien n'est prérempli dans le seed (voir F1)
- **Règles non applicables** <!-- kit:na-rules --> : DDD-02: N/A — aucune commande applicative ne modifie un agrégat, l'écriture est le seed SQL contraint par le schéma ; DDD-03: N/A — même raison ; DDD-06: N/A — pas de fabrique d'agrégat, `CandidateRecord` est construit par projection de lecture ; DDD-07: N/A — aucune mutation par événement ; DDD-08: N/A — aucune commande d'écriture ; APP-03: N/A — aucune persistance d'agrégat par événements, seule la lecture est étendue ; APP-05: N/A — aucune route nouvelle, la liste candidatures garde sa taille et le répertoire 17e est borné

## 2. Traçabilité <!-- kit:traceability -->

<!-- kit:cols item,owner,batch -->
| RM/CU | Code owner(s) | Batch |
|-------|---------------|-------|
| RM-01 — aucun rapprochement par le nom | `BrowseCandidates` ne vérifie que l'`ActorUid` porté par la candidature ; `DeputyLinkDto` sans nom | F2 |
| RM-02 — lien seulement par source vérifiée | `DeputyLink::new` + `CHECK` de la migration ; `deputy_link` exposé avec `source_url` et `source_label` | F1, F2 |
| RM-03 — destinataire : fiche député de la 17e | déclencheur de la migration (refus à l'enregistrement) ; filtre `list_deputies(CURRENT_LEGISLATURE)` dans `BrowseCandidates` (défense en lecture) ; `DeputyLink` avec `linked` | F1, F2 |
| RM-04 — périmètre des candidatures reliées | seed : `deputyLink` facultatif, vérifié candidature par candidature | F1 |
| RM-05 — le lien ne conclut aucun alignement | `CandidateDto` n'expose que uid et source ; `GROUPS_NOTE` inchangée ; `CandidateSources` sans donnée de vote | F2 |
| RM-06 — les trois données vont ensemble | `Option<DeputyLink>` ; `CHECK` des trois colonnes ; `deputy_link: Option<DeputyLinkDto>` | F1, F2 |
| CU-01 — enregistrer le lien sourcé | `scripts/seed-candidates-2027.mjs` (`deputyLink`) → `presidential_candidates` | F1 |
| CU-02 — consulter une candidature reliée | `BrowseCandidates` → `CandidateDto.deputy_link` → `GET /api/candidats-2027` → `CandidateSources` | F2 |
| T1 — migration et registre de seed | ADR-012 — trois colonnes liées sur la candidature / `DeputyLink` | F1 |
| T2 — exposition et résolution de la fiche | Résolution de l'existence de la fiche par le répertoire 17e / `BrowseCandidates` | F2 |
| T3 — réemploi du lien député et affichage de la source | Réemploi de `DeputyLink` pour la fiche du candidat / `CandidateSources` | F2 |

## 3. Conception DDD et architecture <!-- kit:ddd-design -->

| RM/CU | Owning aggregate | Invariant / code consequence | Consistency | Batch |
|-------|------------------|------------------------------|-------------|-------|
| RM-02, RM-06 / CU-01 | `DeputyLink` (VO) + `CandidateRecord` | trois données ensemble ou aucune ; source `https://` et libellé non blanc → refus au VO et au schéma | écriture atomique par la transaction du seed | F1 |
| RM-03 / CU-01 | schéma `presidential_candidates` | déclencheur : lien refusé sans mandat de 17e ; aucune clé étrangère vers `actors` (ADR-012) | dans la transaction du seed | F1 |
| RM-01, RM-03 / CU-02 | `BrowseCandidates` (lecture) | lien retiré si l'uid n'a pas de fiche 17e ou si le répertoire est indisponible ; candidature conservée | lecture seule | F2 |
| RM-05 / CU-02 | `CandidateDto` + `CandidateSources` | réponse et page sans vote ni position ; note de limite inchangée | lecture seule | F2 |

## 4. Éléments transverses <!-- kit:cross-cutting -->

- **Câblage** : `BrowseCandidates::new` reçoit `state.deputy_profiles` dans `candidate_handlers::list_candidates` ; aucun champ d'`AppState` ajouté
- **Routes** : `GET /api/candidats-2027` existante, réponse enrichie de `deputy_link` ; aucune route nouvelle
- **Bornes** (APP-05) : aucune route ni lecture non bornée nouvelle ; `list_deputies(CURRENT_LEGISLATURE)` est bornée par le répertoire des députés 17e
- **Migration** : `migrations/20261223120000_add_candidate_deputy_link.sql` (sqlx, ce dépôt) — trois colonnes, contrainte `CHECK` et déclencheur RM-03, planifiée en F1
