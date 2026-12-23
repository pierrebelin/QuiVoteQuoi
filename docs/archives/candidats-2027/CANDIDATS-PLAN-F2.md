# CANDIDATS-PLAN-F2 — Publier le lien vérifié et sa source sur la candidature — ✅ DONE (2026-12-23)

> Lot F2 du plan `CANDIDATS-PLAN.md`. Spec : `todo/candidats-2027/SPEC-liens-candidature-depute.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail des signatures ; **Cycles** les tests, les chemins exacts et l'ordre des cycles TDD.

## Intention <!-- kit:intent -->

N'exposer le lien vers une fiche député que lorsqu'une fiche de la 17e législature existe, avec sa source, et l'afficher sur la page de la candidature sans conclure d'alignement (CU-02). **RM** : RM-01, RM-02, RM-03, RM-05, RM-06 | **CU** : CU-02

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-05, DDD-10, DDD-11, APP-01, APP-02, APP-04, PERF-01 |
| Owning aggregate | aucune écriture ; `BrowseCandidates` (lecture) résout l'existence de la fiche et projette `CandidateComparisonView` |
| Invariants | RM-03 : lien retiré si l'uid n'a pas de fiche 17e ou si le répertoire est indisponible, la candidature reste ; RM-02 : le lien sort avec sa source complète ou pas du tout (VO de F1) ; RM-01 : seul l'uid porté par la candidature est vérifié ; RM-05 : aucune donnée de vote ajoutée, `GROUPS_NOTE` reste la limite |
| Consistency | lecture seule : `list_candidates` puis au plus une lecture bornée du répertoire 17e ; erreur du répertoire absorbée, tous les liens retirés |
| Events | N/A — requête |
| Access cost | `BrowseCandidates` : +1 lecture au plus (`list_deputies`), bornée par le répertoire 17e, indépendante du nombre de candidatures ; `GET /api/candidats-2027` inchangé par ailleurs |

## Décisions <!-- kit:decisions -->

### Résolution de l'existence de la fiche par le répertoire 17e
Choice: `BrowseCandidates::new(repository, deputy_profiles)` ; après `list_candidates`, si au moins une candidature porte un lien, une seule lecture `list_deputies(CURRENT_LEGISLATURE)` ; ensemble des uid des `RosterEntry::actor().uid()` ; le lien est retiré si l'uid n'y figure pas, dans `candidates` comme dans `selected` ; une erreur du port retire tous les liens sans faire échouer la requête.
Why: RM-03 (défense en lecture) et CU-02 erreurs ; réemploi du port existant `DeputyProfileRepository::list_deputies` et de sa doublure ; coût borné (PERF-01).
Rejected: `load_profile` par candidature liée (N lectures dépendantes de l'entrée) ; nouvelle méthode de port (port et doublures à étendre pour un besoin couvert) ; remonter l'erreur en 500 (le reste de la candidature disparaîtrait, CU-02).
Links: T2, RM-03, CU-02

### Forme de la réponse
Choice: `CandidateDto` ajoute `deputy_link: Option<DeputyLinkDto>` sérialisé `null` sans lien ; `DeputyLinkDto { deputy_uid, source_url, source_label }` ; miroir TS `DeputyLinkDto` et `deputy_link: DeputyLinkDto | null`.
Why: RM-02, RM-06 et comportement transverse « Absence de lien » (rien de nouveau affiché sans lien).
Rejected: trois champs à plat dans `CandidateDto` (un objet unique dit que les trois vont ensemble).
Links: T2, RM-02, RM-06

### Réemploi de `DeputyLink` pour la fiche du candidat
Choice: `DeputyLink` reçoit une prop facultative `linked` (défaut faux) ; `linked` vrai rend le lien vers `deputyPath(uid)` dès que `uid` est présent, même sans `officialUrl` ; `CandidateSources` affiche, si `deputy_link` existe, le lien vers la fiche et la source cliquable (`source_url`, `source_label`), sans aucune donnée de vote.
Why: T3 (réemploi), RM-03 (fiche existante sans page officielle), RM-05 (aucune conclusion d'alignement), RM-02 (source consultable).
Rejected: second composant de lien (doublon) ; condition actuelle `uid && officialUrl` (retirerait le lien d'une fiche sans page officielle, RM-03).
Links: T3, RM-02, RM-03, RM-05

### Fichiers préexistants hors lot
Choice: le lot ne modifie ni `.opencode/.gitignore` ni `opencode.json`, présents avant le démarrage du lot (configuration de l'outillage) et enregistrés comme préexistants ; ils sont isolés du commit.
Why: la vérification de périmètre les signale hors du lot, sans qu'ils portent de changement du lot.
Links: aucun

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : cas d'usage sur doubles d'état (`InMemoryCandidates` et `InMemoryDeputyProfileRepository`, plus un double local en erreur défini dans le test) ; DTO testé en ligne ; route assertée par `tower::ServiceExt::oneshot` comme `tests/deputy_profile_route.rs` ; le frontend n'a pas de harnais de test React : vérifié par `npm run lint && npm run build` et revue visuelle de la page (lien vers la fiche, source cliquable, aucun vote ni position à côté, RM-05).

**Périmètre de non-régression** : `cargo test --lib application::use_cases::browse_candidates api::candidate_dto` ; `cargo test --test candidate_deputy_link_route` ; `cargo test --test deputy_profile_route write_routes_guard`.

**Vert global** : `cargo test` ; `cargo clippy --all-targets -- -D warnings` ; `cd frontend && npm run lint && npm run build` ; tests ignorés non joués sans base.

**E2E** : omis — lecture filtrée, route et page couvertes séparément.

## Éléments de code <!-- kit:code-elements -->

### Application

**`BrowseCandidates`** (`src/application/use_cases/browse_candidates.rs`) — _modifié_
- `new(repository: &'a dyn CandidateRepository, deputy_profiles: &'a dyn DeputyProfileRepository) -> Self`
- `execute(command)` : inchangé jusqu'à `candidates` ; si au moins un lien, `list_deputies(CURRENT_LEGISLATURE)` → ensemble des uid ; retire `deputy_link` des candidatures dont l'uid n'y figure pas ; erreur du port → retire tous les liens ; `selected` dérivé après filtrage
- **Invariants** : RM-03, RM-01 (aucun autre critère que l'uid)

**`InMemoryCandidates`** (`src/application/use_cases/candidate_fakes.rs`) — _modifié_
- `with_records(Vec<CandidateRecord>) -> Self` : candidatures servies par `list_candidates` à la place de `REGISTRY` ; défaut inchangé

**`InMemoryDeputyProfileRepository`** (`src/application/use_cases/fakes/deputy_profile_repository.rs`) — _inchangé_ : `with_profile` et `and_profile` existent ; le double en erreur est local au test

### API

**`DeputyLinkDto`** (`src/api/candidate_dto.rs`) — _nouveau_
- `{ deputy_uid: String, source_url: String, source_label: String }`, derive `Serialize` ; `From<&DeputyLink>`

**`CandidateDto`** — _modifié_ : champ `pub deputy_link: Option<DeputyLinkDto>` ; `From<&CandidateRecord>` mappe `value.deputy_link.as_ref().map(DeputyLinkDto::from)`

**`list_candidates`** (`src/api/handlers/candidate_handlers.rs`) — _modifié_ (ripple de C1) : `BrowseCandidates::new(state.candidate_repository.as_ref(), state.deputy_profiles.as_ref())`

### Frontend

**`frontend/src/types/candidates.ts`** — _modifié_ : `DeputyLinkDto` ; `CandidateDto.deputy_link: DeputyLinkDto | null`

**`frontend/src/components/DeputyLink.tsx`** — _modifié_ : prop `linked?: boolean` (défaut faux) ; rend le lien quand `uid` est présent et (`linked` ou `officialUrl` présent) ; texte brut sinon

**`frontend/src/components/candidates/CandidateDetails.tsx`** — _modifié_ : dans `CandidateSources`, si `candidate.deputy_link` : `<DeputyLink uid={link.deputy_uid} linked className="link font-medium">Fiche du député</DeputyLink>` et la source cliquable (`source_url`, `source_label`) ; aucune mention de vote ni de position

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Le lien vers la fiche député n'est gardé que lorsque le député a une fiche de la 17e législature",
   "rmcu": "RM-01, RM-03 / CU-02",
   "steps": [
    "1. Le lien n'est publié que si la fiche du député existe en 17e, sa source à l'appui"
   ],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "browse_candidates",
   "fixture": "InMemoryCandidates (with_records) et InMemoryDeputyProfileRepository, double local en erreur",
   "methods": [
    "browse_candidates.deduplicates_requested_candidates_without_selecting_anyone_else",
    "browse_candidates.rejects_a_candidate_not_in_the_declared_registry",
    "browse_candidates.a_theme_without_selection_reads_the_excerpts_of_every_candidate",
    "browse_candidates.no_theme_and_no_selection_reads_no_excerpt",
    "browse_candidates.the_face_to_face_stays_bounded",
    "browse_candidates.keeps_a_link_when_the_deputy_has_a_17e_fiche",
    "browse_candidates.drops_a_link_when_the_deputy_has_no_17e_fiche",
    "browse_candidates.drops_a_link_from_the_selected_list_when_the_deputy_has_no_17e_fiche",
    "browse_candidates.drops_every_link_but_keeps_candidates_when_the_deputy_registry_is_unavailable"
   ],
   "full": [
    "src/application/use_cases/browse_candidates.rs"
   ],
   "bounded": [
    "src/application/use_cases/candidate_fakes.rs",
    "src/application/use_cases/fakes/deputy_profile_repository.rs",
    "src/domain/deputy_link.rs (nouveau, créé en F1)",
    "src/domain/legislature.rs",
    "src/domain/deputy_roster.rs"
   ],
   "observation": "CandidateComparisonView.candidates et .selected : deputy_link conservé ou None ; candidature toujours présente ; Err du répertoire absorbée",
   "outOfScope": "exposition API et affichage (C2)",
   "toCreate": [],
   "production": [
    "src/application/use_cases/browse_candidates.rs",
    "src/application/use_cases/candidate_fakes.rs"
   ],
   "ripple": [
    "src/api/handlers/candidate_handlers.rs — passe state.deputy_profiles à BrowseCandidates::new"
   ],
   "boundedGreen": [],
   "models": [
    "src/application/use_cases/get_deputy_profile.rs — cas d'usage de lecture et ses tests",
    "src/application/use_cases/fakes/deputy_profile_repository.rs — double d'état des fiches"
   ]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "La réponse candidatures expose le lien et sa source quand la fiche existe, et la page de la candidature l'affiche sans conclusion d'alignement",
   "rmcu": "RM-02, RM-03, RM-05, RM-06 / CU-02",
   "steps": [
    "1. Le lien n'est publié que si la fiche du député existe en 17e, sa source à l'appui",
    "2. La page de la candidature affiche le lien vers la fiche du député et sa source, sans conclure d'alignement"
   ],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "candidate_deputy_link_route",
   "fixture": "AppState à pool paresseux, faux CandidateRepository et DeputyProfileRepository, modèle tests/deputy_profile_route.rs",
   "methods": [
    "candidate_deputy_link_route.serves_the_deputy_link_and_its_source_for_a_linked_candidate",
    "candidate_deputy_link_route.omits_the_deputy_link_when_the_deputy_has_no_17e_fiche",
    "candidate_deputy_link_route.keeps_the_candidate_list_when_the_deputy_registry_is_unavailable",
    "candidate_dto.maps_the_deputy_link_with_its_deputy_and_source",
    "candidate_dto.omits_the_deputy_link_when_the_candidate_has_none",
    "candidate_dto.exposes_only_the_deputy_and_source_beside_the_link"
   ],
   "full": [
    "tests/candidate_deputy_link_route.rs (to create)",
    "src/api/candidate_dto.rs"
   ],
   "bounded": [
    "src/api/handlers/candidate_handlers.rs",
    "src/api/routes.rs",
    "tests/deputy_profile_route.rs",
    "src/application/use_cases/browse_candidates.rs",
    "src/application/use_cases/candidate_fakes.rs",
    "src/application/use_cases/fakes/deputy_profile_repository.rs",
    "src/domain/deputy.rs",
    "src/domain/deputy_roster.rs"
   ],
   "observation": "JSON de GET /api/candidats-2027 : deputy_link avec deputy_uid, source_url et source_label, ou null ; 200 avec candidatures sans lien si le répertoire échoue ; deputy_link sérialisé sans autre clé",
   "outOfScope": "—",
   "toCreate": [
    "tests/candidate_deputy_link_route.rs"
   ],
   "production": [
    "src/api/candidate_dto.rs",
    "frontend/src/types/candidates.ts",
    "frontend/src/components/DeputyLink.tsx",
    "frontend/src/components/candidates/CandidateDetails.tsx"
   ],
   "ripple": [],
   "boundedGreen": [
    "frontend/src/lib/deputies.ts",
    "frontend/src/components/candidates/CandidateProgram.tsx"
   ],
   "models": [
    "src/api/deputy_dto.rs — DTO sérialisé et mapping From",
    "tests/deputy_profile_route.rs — route GET avec AppState doublé",
    "frontend/src/components/DeputyLink.tsx — lien vers une fiche député"
   ]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

_Vide à l'écriture du plan._
