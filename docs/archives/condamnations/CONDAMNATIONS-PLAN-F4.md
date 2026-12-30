# CONDAMNATIONS-PLAN-F4 — Consultation — ✅ DONE (2026-12-30)

> Lot F4 du plan `CONDAMNATIONS-PLAN.md`. Spec : `todo/condamnations/SPEC-condamnations.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** donne les signatures ; **Cycles** les tests, les chemins exacts et l'ordre.

## Intention <!-- kit:intent -->

Le lecteur voit sur une fiche les condamnations définitives publiées, remonte à leur source et comprend les limites du registre. **RM** : RM-04, RM-05, RM-07, RM-08, RM-10, RM-12 | **CU** : CU-05, CU-06

## Conception <!-- kit:design -->

| Point | Décision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-04, DDD-05, DDD-10, DDD-11, APP-01, APP-02, APP-04, APP-05, PERF-01 |
| Agrégat | `Conviction`, en lecture seule |
| Invariants | seule la version publiée sort (RM-11) ; toutes les entrées de la personne sortent (RM-07) ; une fiche disparue ne montre plus rien (RM-12) |
| Cohérence | lecture seule |
| Événements | N/A — aucune écriture |
| Coût d'accès | 1 requête par fiche ; aucune pour l'adresse de contact |

## Décisions <!-- kit:decisions -->

### Une route par nature de fiche
Choix : `GET /api/acteurs/{uid}/condamnations` pour député et membre du Gouvernement, `GET /api/candidats-2027/{id}/condamnations` pour une candidature
Pourquoi : les deux premiers partagent leur identifiant, comme pour les déclarations d'intérêts ; une route séparée laisse la fiche s'afficher si le registre est en panne
Écarté : champ ajouté aux réponses de fiche (une panne du registre emporterait la fiche) ; route unique à paramètre (deux espaces d'identifiants mélangés)
Liens : CU-05, RM-04

### Adresse lue dans `CONTACT_EMAIL`, servie par l'API
Choix : `GET /api/contact` rend `{ "email": … }` ou `null` ; le bloc et la méthode ouvrent un courriel ; sans adresse, la méthode dit que le signalement est indisponible
Pourquoi : l'adresse ne doit pas être versionnée, et une variable `VITE_*` la figerait dans le bundle à la construction
Écarté : variable de construction du front (adresse dans l'artefact) ; formulaire (données nominatives à stocker) ; issue publique (RM-10)
Liens : T4, RM-10

- Le DTO public est un type distinct du DTO d'administration : Wikidata, rappel, auteurs, révision et identifiant interne n'y ont aucun champ.
- `Cache-Control: no-store` et aucun `staleTime` côté front (T3, décision de F1).
- Toutes les entrées publiées du même identifiant Wikidata sortent sur chaque fiche de la personne, même si une seule d'entre elles désigne cette fiche (RM-04, RM-07).
- Fiche de député : bloc au-dessus des onglets, donc visible quel que soit l'onglet. Candidature : bloc dans `CandidateProgram`, la vue « Par candidature » ; `CandidateSources` sert aussi à « Par sujet » et le répéterait.
- Sans adresse, ou `/api/contact` en panne, le bloc dit comme la méthode que le signalement est indisponible.
- Une personne inconnue rend une liste vide, comme les déclarations ; le bloc n'affiche alors rien (RM-07).
- Le nombre affiché est la longueur de la liste reçue : une entrée compte pour une condamnation.

## Politique de test et périmètres <!-- kit:test-policy -->

**Politique** : requête testée en ligne avec `InMemoryConvictions` ; sélection par fiche testée sur Postgres jetable (`#[ignore]`) ; routes testées par requête HTTP, corps JSON comparé en entier pour qu'aucun champ interne ne sorte. Le front n'a pas de lanceur de tests : `npm run lint` et `npm run build`.

**Périmètre de non-régression** : `cargo test --lib -- convict config` ; `cargo test --test conviction_route --test contact_route --test conviction_admin_route` ; `cargo test --test conviction_read_back -- --ignored --test-threads=1`.

**Vert global** : `cargo test --locked` ; `cargo clippy --all-targets -- -D warnings` ; `cd frontend && npm run lint && npm run build`. Autres tests ignorés non joués : réseau ou base, hors du lot.

**E2E** : omis, lecture seule.

## Éléments de code <!-- kit:code-elements -->

### Domaine

**`FicheRef`** — _nouveau_ (`src/domain/convicted_person.rs`) : `Actor(ActorUid)` ou `Candidate(CandidateId)`

### Application

**`GetPersonConvictions`** — _nouveau_ ; `execute(FicheRef) -> Result<Vec<PublishedVersion>, RepositoryError>` : `published_for`, versions publiées, décision la plus récente d'abord, puis identifiant décroissant

**`ConvictionRepository`** — _modifié_ : `published_for(&FicheRef) -> Vec<Conviction>` : entrées publiées désignant cette fiche ou une fiche liée par `deputy_uid`, et celles du même identifiant Wikidata, si la fiche demandée existe

### Infrastructure

**`PgConvictionRepository`** — _modifié_ : `published_for`, une requête, sur la version publiée seulement

### API

**`conviction_handlers`** — _modifié_, dans `read_routes` : `get_actor_convictions`, `get_candidate_convictions` → `PublicConvictionsResponse { convictions }` ; identifiant vide → liste vide ; panne → 500

**`conviction_dto`** — _modifié_ : `PublicConvictionDto { offences, court, decided_on, sentence, sources: [{ kind, url }], verified_on }`

**`contact_handlers`** — _nouveau_ (`src/api/handlers/contact_handlers.rs`) : `GET /api/contact` → `ContactResponse { email: Option<String> }`

**`contact_email`** — _nouveau_ (`src/config.rs`) : `contact_email() -> Option<String>`, sur `parse_contact_email(Option<String>)` : vide ou sans `@` → `None`

### Front

**`Convictions`** — _nouveau_ (`frontend/src/components/convictions/Convictions.tsx`) : `{ source: 'actor' | 'candidate', id, collapsed }`
- ligne du nombre, liste, « Condamnations définitives seulement. Ce registre peut être incomplet. », liens de signalement et de méthode ; liste vide → rien ; erreur → « Le registre des condamnations n'a pas pu être chargé. »
- sans icône ni couleur d'alerte ; replié sur la fiche de député, visible d'emblée sur `GovernmentMemberSheet` et `CandidateProgram`

**`ConvictionMethodPage`** — _nouveau_ (`frontend/src/pages/ConvictionMethodPage.tsx`), route `condamnations/methode`, lien dans le pied de page : personnes couvertes, règle de comptage, définitives seulement, sources admises, relecture, revérification, motifs de retrait, incomplétude et personnes sans identifiant Wikidata vérifié, absence d'entrée qui n'est pas un casier vierge, signalement par courriel

## Cycles

```json
{
 "declaratives": [".env.example — after ALLOWED_ORIGINS; CONTACT_EMAIL = contact@example.org, adresse factice", "AGENTS.md — after ALLOWED_ORIGINS; CONTACT_EMAIL = adresse publique de signalement, absente : signalement affiché comme indisponible", "todo/SPEC-DEPLOIEMENT.md — after ADMIN_TOKEN_SECRET; CONTACT_EMAIL = contact@example.org dans le .env du serveur, valeur factice"],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Toutes les condamnations publiées d'une personne sont lues, la plus récente d'abord",
   "rmcu": "RM-07 / CU-05",
   "steps": ["1. Chaque fiche d'une personne montre toutes ses condamnations publiées, ou dit que le registre est indisponible"],
   "level": "UT",
   "skill": "tests-unit-tests",
   "testClass": "get_person_convictions::tests",
   "fixture": "InMemoryConvictions",
   "methods": ["get_person_convictions.returns_every_published_entry_latest_decision_first", "get_person_convictions.returns_the_published_version_while_a_correction_waits", "get_person_convictions.returns_nothing_for_a_person_without_an_entry", "get_person_convictions.passes_on_a_registry_failure"],
   "full": ["src/application/use_cases/get_person_convictions.rs (to create)"],
   "bounded": ["src/domain/conviction.rs (nouveau, créé en F1)"],
   "observation": "versions publiées dans l'ordre ; RepositoryError",
   "outOfScope": "choix des entrées par fiche en base (C2)",
   "toCreate": ["src/application/use_cases/get_person_convictions.rs"],
   "production": ["src/application/use_cases/get_person_convictions.rs", "src/application/use_cases/mod.rs", "src/domain/convicted_person.rs (nouveau, créé en F1)", "src/application/ports/conviction_repository.rs (nouveau, créé en F1)"],
   "ripple": ["src/application/use_cases/conviction_fakes.rs (nouveau, créé en F1) — méthode published_for", "src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1) — méthode published_for rendant une erreur explicite, remplie en C2", "tests/conviction_admin_route.rs (nouveau, créé en F1) — méthode published_for du double"],
   "boundedGreen": [],
   "models": ["src/application/use_cases/get_actor_declarations.rs — lecture par personne"]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Une entrée publiée se lit depuis chaque fiche liée de la personne, et d'aucune fiche disparue",
   "rmcu": "RM-04, RM-12 / CU-05",
   "steps": ["1. Chaque fiche d'une personne montre toutes ses condamnations publiées, ou dit que le registre est indisponible"],
   "level": "IT",
   "skill": "tests-integration-tests",
   "testClass": "conviction_read_back",
   "fixture": "Postgres jetable, acteurs et candidature fictifs",
   "methods": ["conviction_read_back.finds_an_entry_from_the_deputy_and_the_linked_candidate", "conviction_read_back.finds_an_entry_from_a_minister_and_the_candidate_designated_by_the_maintainer", "conviction_read_back.never_returns_a_draft_never_published", "conviction_read_back.ignores_the_fiche_added_by_a_waiting_correction", "conviction_read_back.returns_nothing_for_a_candidate_removed_from_the_site", "conviction_read_back.finds_every_entry_of_a_person_when_only_one_designates_the_fiche", "conviction_read_back.keeps_the_entry_on_the_deputy_after_the_linked_candidate_is_removed"],
   "full": ["tests/conviction_read_back.rs (nouveau, créé en F1)"],
   "bounded": ["src/application/ports/conviction_repository.rs (nouveau, créé en F1)", "src/domain/convicted_person.rs (nouveau, créé en F1)"],
   "observation": "identifiants des entrées rendues par published_for",
   "scenarios": "le lien candidat-député est semé dans les deux sens : entrée saisie sur le député puis lue du candidat, et l'inverse",
   "outOfScope": "forme publique (C3)",
   "toCreate": [],
   "production": ["src/infrastructure/persistence/pg_conviction_repository.rs (nouveau, créé en F1)"],
   "ripple": [],
   "boundedGreen": ["src/infrastructure/persistence/pg_candidate_repository.rs"],
   "models": ["src/infrastructure/persistence/pg_interest_declaration_repository.rs — lecture par personne"]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "Les fiches chargent les condamnations publiées sans aucun champ interne ni cache",
   "rmcu": "RM-05, RM-07, RM-08 / CU-05",
   "steps": ["1. Chaque fiche d'une personne montre toutes ses condamnations publiées, ou dit que le registre est indisponible"],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "conviction_route",
   "fixture": "application montée avec un dépôt de condamnations doublé",
   "methods": ["conviction_route.serves_the_published_convictions_of_an_actor", "conviction_route.serves_the_published_convictions_of_a_candidate", "conviction_route.serves_only_the_public_fields", "conviction_route.serves_an_empty_list_without_an_entry", "conviction_route.forbids_any_cache", "conviction_route.hides_the_detail_of_a_registry_failure"],
   "full": ["tests/conviction_route.rs (to create)"],
   "bounded": ["tests/actor_declarations_route.rs"],
   "observation": "statut, corps JSON entier, en-tête Cache-Control ; 500 au message générique",
   "outOfScope": "contact et méthode (C4)",
   "toCreate": ["frontend/src/components/convictions/Convictions.tsx"],
   "production": ["src/api/handlers/conviction_handlers.rs (nouveau, créé en F1)", "src/api/conviction_dto.rs (nouveau, créé en F1)", "src/api/routes.rs", "frontend/src/types/convictions.ts", "frontend/src/components/convictions/Convictions.tsx", "frontend/src/pages/DeputyDetailPage.tsx", "frontend/src/components/government/GovernmentMemberSheet.tsx", "frontend/src/components/candidates/CandidateProgram.tsx"],
   "ripple": [],
   "boundedGreen": ["src/application/use_cases/get_person_convictions.rs (nouveau, créé en C1)", "frontend/src/components/candidates/CandidateDetails.tsx"],
   "models": ["tests/actor_declarations_route.rs — lecture par personne, panne masquée", "frontend/src/components/declarations/Declarations.tsx — bloc de fiche chargé par sa route"]
  },
  {
   "id": "C4",
   "wave": 4,
   "behaviour": "La page de méthode donne l'adresse de signalement réglée sur le serveur, ou dit qu'elle manque",
   "rmcu": "RM-07, RM-10 / CU-06",
   "steps": ["2. La page de méthode explique le registre et donne l'adresse de signalement"],
   "level": "contract",
   "skill": "tests-integration-tests",
   "testClass": "contact_route, config::tests",
   "fixture": "application montée, pool connect_lazy",
   "methods": ["contact_route.serves_the_configured_address", "contact_route.serves_no_address_when_none_is_configured", "config.ignores_a_blank_or_malformed_contact_address"],
   "full": ["tests/contact_route.rs (to create)", "src/config.rs"],
   "bounded": ["tests/reels_method_route.rs"],
   "observation": "corps JSON de /api/contact",
   "scenarios": "contact_route : les deux cas dans un même processus partagent l'environnement, ils posent et retirent CONTACT_EMAIL sous un tokio::sync::Mutex commun (un verrou std tenu pendant un await échoue à clippy) ; adresse factice contact@example.org",
   "outOfScope": "envoi d'un message par le site",
   "toCreate": ["src/api/handlers/contact_handlers.rs", "frontend/src/pages/ConvictionMethodPage.tsx"],
   "production": ["src/config.rs", "src/api/handlers/contact_handlers.rs", "src/api/handlers/mod.rs", "src/api/routes.rs", "frontend/src/pages/ConvictionMethodPage.tsx", "frontend/src/components/convictions/Convictions.tsx (nouveau, créé en C3)", "frontend/src/main.tsx", "frontend/src/App.tsx"],
   "ripple": [],
   "boundedGreen": [],
   "models": ["frontend/src/pages/ReelsMethodPage.tsx — page de méthode statique", "src/api/handlers/health_handlers.rs — lecture simple"]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|------------|--------------------|
