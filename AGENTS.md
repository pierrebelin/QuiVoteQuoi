# QuiVoteQuoi — Transparence des votes parlementaires

Site de consultation des votes de l'Assemblée nationale, par thème et par groupe parlementaire, en vue de 2027. Backend Rust (API REST), frontend SPA React/TypeScript.

**Lire la « Charte produit » en fin de ce fichier avant toute décision produit** — elle porte les règles non négociables : exhaustivité (§2), groupe ≠ parti et appartenance datée (§3), neutralité (§6), aucun chiffre produit par un LLM (§8).

Le produit a pivoté en août 2026 : l'ancienne cible « génération de posts Instagram / TikTok » est abandonnée. Le socle d'ingestion et le domaine législatif sont conservés. Du code et de l'interface portent encore le vocabulaire éditorial d'avant (curation, suggestions, short-list) — c'est de la dette, pas une intention.

## Stack

### Backend
- **Rust** — Axum 0.8.x, Tokio, sqlx (requêtes vérifiées à la compilation), serde, tower-http
- **Base de données** : PostgreSQL local sur le VPS — connexion par connection string, pas de couche BaaS

### Frontend
- **Vite + React + TypeScript** — SPA sans SSR (le backend est en Rust, pas de couche backend JS)
- **TanStack Query** pour la communication API
- **Tailwind** pour le style
- Types TS à terme générés depuis les structs Rust via `ts-rs`

## Architecture

Clean Architecture + DDD. Dépendances pointant vers l'intérieur. Couche application découpée par use case : un fichier par use case, tests inline.

```
src/
  main.rs, lib.rs                     → racine de composition (câblage, AppState)
  bin/                                → binaires d'exploitation (câblage seulement)
  domain/{aggregate}.rs               → aggregate roots, value objects, erreurs domaine
  application/ports/{port}.rs         → traits (ports)
  application/use_cases/{uc}.rs       → use case, sa command, ses tests
  infrastructure/persistence/         → impls sqlx des ports (pg_*_repository.rs)
  infrastructure/national_assembly/   → clients des sources open data de l'AN
  infrastructure/llm/                 → fournisseurs LLM (thématisation, synthèses)
  infrastructure/{config,security}.rs → configuration, secret admin
  api/                                → routes Axum, handlers, DTOs
tests/                                → tests d'intégration
```

Les conventions détaillées de chaque couche sont dans `.claude/rules/{domain,application,infrastructure,api}.md`, chargées automatiquement sur les fichiers concernés.

## Commandes

```bash
cargo build                    # compilation
cargo test                     # tests
cargo run                      # lancer le serveur
```

## Dépôt public — règles de confidentialité

Ce dépôt a vocation à être public. Tout commit est définitif : réécrire l'historique après une fuite ne suffit pas, un secret poussé est un secret à révoquer.

**Ne jamais versionner :**
- Secrets et identifiants : `DATABASE_URL` réel, `ANTHROPIC_API_KEY`, `ADMIN_TOKEN`, clés SSH/TLS, tokens GitHub ou npm. Ils vivent dans `.env` en local (ignoré), dans `/home/hemicycle/shared/.env` en production, dans les *GitHub Secrets* pour la CI.
- Infrastructure nominative : IP du VPS, empreintes d'hôtes, chemins absolus de la machine de dev (`/Users/...`). La documentation utilise des placeholders — `<IP_DU_VPS>` — et rien d'autre.
- Données personnelles : adresses e-mail privées, dumps de base, exports contenant autre chose que de la donnée publique de l'Assemblée nationale.
- Artefacts locaux : `.DS_Store`, `target/`, `node_modules/`, `dist/`.

**Toujours :**
- Un nouveau paramètre sensible s'ajoute à `.env.example` avec une valeur factice, jamais avec la vraie.
- Les secrets et paramètres d'infrastructure (URL, clés, hôtes, ports) se lisent via `std::env::var`, jamais en dur dans le code ni dans un test. Un test utilise une valeur factice explicite. Les valeurs par défaut métier (taille de lot, pagination) sont des constantes nommées.
- Avant d'ouvrir une PR, vérifier `git diff` : pas de `sk-ant-`, pas de `postgresql://user:motdepasse@`, pas d'IP, pas de fichier `.env`.
- La documentation de déploiement (`todo/SPEC-DEPLOIEMENT.md`) décrit la procédure, jamais l'instance : commandes et placeholders, pas d'hôte réel.

## Conventions

- Langue du code : anglais
- Langue de la documentation et des communications : français
- Pas de mediator, pas de trait par réflexe, pas de mapping implicite type AutoMapper
- Tests : fakes écrits à la main pour tous les ports, d'état comme d'effet ; pas de mockall
- Value objects = newtypes avec constructeur validant
- Branches de fonctionnalité : préfixe `feature/` (et non `codex/`)
- Commits et titres de PR en Conventional Commits : `type(scope): description`

## Démarrage local

Prérequis : Rust stable, Node 22+, une base Postgres accessible.

```bash
cp .env.example .env
```

Renseigner `DATABASE_URL` dans `.env`. Les migrations sont jouées automatiquement au démarrage du binaire.

Variables reconnues :

| Variable | Rôle |
|---|---|
| `DATABASE_URL` | connexion Postgres (obligatoire) |
| `PORT` | port d'écoute de l'API (défaut `3000`) |
| `BIND_ADDR` | adresse d'écoute (défaut `127.0.0.1`) |
| `ADMIN_TOKEN_SECRET` | secret maître des routes d'écriture ; absent, toute écriture est fermée |
| `ALLOWED_ORIGINS` | origines tierces autorisées par CORS, séparées par des virgules ; vide par défaut |
| `CONTACT_EMAIL` | adresse publique de signalement ; absente, le signalement est affiché comme indisponible |
| `LLM_PROVIDER` | fournisseur des traitements LLM : `anthropic`/`claude`, `openai`/`chatgpt` ou `mistral` ; défaut `anthropic` |
| `ANTHROPIC_API_KEY` | clé Claude, utilisée seulement si `LLM_PROVIDER=anthropic` |
| `OPENAI_API_KEY` | clé OpenAI/ChatGPT, utilisée seulement si `LLM_PROVIDER=openai` |
| `MISTRAL_API_KEY` | clé Mistral, utilisée seulement si `LLM_PROVIDER=mistral` |
| `ANTHROPIC_MODEL` / `OPENAI_MODEL` / `MISTRAL_MODEL` | modèle par défaut du fournisseur correspondant (Mistral : `mistral-small-latest`, un identifiant daté est préférable) |
| `THEME_MODEL` | surcharge facultative du modèle de thématisation |
| `AMENDMENT_BATCH_PER_REFRESH` | amendements écrits par passe d'ingestion (défaut `40000`) ; `0` lève la borne |
| `DOSSIER_SUMMARY_BATCH_PER_REFRESH` | dossiers examinés pour les synthèses après ingestion (défaut `10`) |
| `DOSSIER_SUMMARY_MODEL` | surcharge facultative du modèle de synthèse ; à défaut, modèle du fournisseur sélectionné |

Le fournisseur se change dans `.env`, puis le service doit être redémarré. Les
adaptateurs envoient le même paquet de faits et appliquent les mêmes
validations ; aucune clé n'est utilisée en repli automatique. Une clé absente
ou une erreur d'appel laisse les données brutes accessibles et les synthèses
indisponibles, sans faire échouer l'ingestion.

### Routes d'écriture

Les routes de consultation sont ouvertes : le site publie de la donnée
publique, et un jeton embarqué dans un bundle JavaScript public ne protégerait
rien — pas plus que `Origin` ou `Referer`, qu'un `curl` falsifie.

Les routes d'écriture (ingestion, rattachement thématique, synchronisation)
exigent en revanche un jeton, présenté en `x-admin-token` ou en
`Authorization: Bearer`.
Ce jeton **change chaque jour** : il est dérivé de `ADMIN_TOKEN_SECRET` et de la
date UTC, jamais stocké. Le serveur accepte celui du jour et celui de la veille,
pour qu'une tâche lancée avant minuit ne tombe pas en 401 après.

```bash
# jeton du jour, à coller dans l'écran d'administration
ADMIN_TOKEN_SECRET=... cargo run --bin admin-token
```

Un jeton qui fuite meurt en 48 h au plus. Pour révoquer immédiatement : changer
`ADMIN_TOKEN_SECRET` et redémarrer.

Backend :

```bash
cargo run
```

Frontend, dans un second terminal :

```bash
cd frontend && npm ci && npm run dev
```

Le serveur de développement Vite relaie `/api` vers `http://localhost:3000` (surchargeable via `VITE_API_TARGET`).

Tests :

```bash
cargo test
cd frontend && npm run lint && npm run build
```

Les tests de use case reposent sur des fakes in-memory : aucune base n'est nécessaire.

## Contribution

Les règles des sections §1 à §12 encadrent toute évolution. Une contribution qui ajoute un jugement, un classement ou un filtrage de votes sera refusée sur ce motif, même bien intentionnée. Toute contribution est proposée sous [PolyForm Noncommercial 1.0.0](LICENSE) ; son auteur confirme avoir le droit de la soumettre. Avant toute proposition, vérifier les tests Rust et le lint puis le build du frontend.

Ne jamais versionner de secret, d'adresse d'hôte ni de donnée personnelle — voir « Dépôt public » ci-dessus.

# Charte produit

Ses sections sont numérotées et le code y renvoie : une règle citée est une contrainte d'implémentation, pas une intention. Les renvois `README.md §N` (ou `README §N`) du code et des documents désignent les sections ci-dessous, qui se trouvaient auparavant dans le README. Ne pas renuméroter.

## 1. Intention

Le débat électoral se joue sur des déclarations. Les actes de vote, eux, sont vérifiables. L'outil sert à confronter les uns aux autres.

- **Public visé** : électeurs qui veulent vérifier un discours contre un acte. Curieux, peu experts.
- **Promesse** : « sur ce sujet, voici les votes — chiffres bruts, source cliquable ».
- **Anti-promesse** : aucune note, aucun classement, aucun jugement sur un groupe.
- **Posture** : instrument de vérification, pas média d'opinion.

Le test qualité est constant : *une personne de droite et une personne de gauche trouveraient-elles la page juste ?*

## 2. Règle structurante — exhaustivité

C'est la contrainte la plus lourde du produit, et elle n'est pas négociable.

Sur un site de transparence en période électorale, **le choix de ce qu'on montre est déjà un acte éditorial**. Afficher 30 votes sur le logement et en taire 12 est indéfendable, quelle que soit la raison technique.

Conséquences directes :

- On ingère et on expose **tous** les scrutins de la législature, sans sélection.
- Le scoring **ordonne** l'affichage (pertinence, ampleur), il ne **filtre** jamais.
- Tout critère de classement est **public et consultable** sur le site.
- Toute lacune connue (source indisponible, vote à main levée) est **affichée comme telle**, jamais silencieuse.
- Les publications sur les réseaux sont des vitrines de l'outil, pas un second canal éditorial. Une publication par jour paraît sur Instagram à 18 h : le **carrousel du scrutin de la veille** qui a réuni **le plus de votants** (pour, contre, abstention ; égalité départagée par le plus petit numéro de scrutin), en cinq images, complétées quand les données existent par l'exposé sommaire de l'amendement voté et des extraits d'explications de vote en séance (cités et attribués, jamais rédigés), puis d'une ou deux images qui résument en format court les autres scrutins du jour (un texte par ligne : texte adopté ou rejeté et son décompte, ou le nombre de scrutins adoptés et rejetés). Une seule story, la première image en 9:16, annonce le post quelques minutes après. Un jour sans scrutin public la veille ne produit aucune publication.

  Le samedi à 10 h paraît en plus le **récap de la semaine** de la veille, du lundi au dimanche : le nombre de scrutins publics, adoptés et rejetés, le nombre de scrutins jour par jour, les **textes votés sur l'ensemble** (trois par image, numérotés dans l'ordre chronologique, avec leur issue et leur décompte), puis la grille « Qui a voté quoi », qui donne pour chaque groupe et chaque texte la **position majoritaire publiée par l'Assemblée**, jamais recalculée. Le carrousel compte dix images au plus : de dix à quinze textes, la grille tient sur deux images ; au-delà, les quatorze premiers figurent sur les images et une ligne renvoie à la légende, qui les liste tous. Une semaine sans vote sur l'ensemble ne publie que les chiffres et le jour par jour ; une semaine sans scrutin public ne produit aucune publication. Sa story, la première image en 9:16, paraît à 10 h 05. Quand des condamnations ont été ajoutées au registre (§8.4) dans la semaine, le récap les annonce toutes, sur le site et sur Instagram, avec le nom, l'infraction, la juridiction, la date et la peine ; une semaine sans ajout n'affiche rien de plus. Un retrait est signalé sans nom ni détail.

  Chaque chiffre, chaque libellé et chaque position de groupe vient de l'API du site, avec les intitulés officiels de l'Assemblée ; aucun n'est rédigé à la main ni produit par un modèle de langage (§8), la source (Assemblée nationale, avec le numéro du scrutin sur le carrousel du jour) figure sur chaque image et le lien officiel dans la légende, et les règles de forme du §6 s'y appliquent. La chaîne prépare la publication en début d'après-midi et la **programme** pour 18 h (le récap de la semaine, le samedi à partir de 8 h 30 pour 10 h) : elle paraît seule à l'heure, et l'éditeur garde jusque-là la main pour la relire, la corriger ou la retenir. La règle est publiée sur le site, page `/reels/methode`.

  Le lundi à 18 h paraît en plus le **post des changements** : les changements arrivés sur `main` la semaine passée, du lundi au dimanche, ceux des **programmes** (commits `feat` et `fix` de scope `candidats`) s'il y en a, sinon ceux du **site** (commits `feat` des scopes `dossiers`, `accueil`, `semaine`, `design`, `themes`, `deputes`) ; une semaine sans changement retenu ne publie rien. **Exception nommée** à la règle ci-dessus : chaque ligne est le sujet d'un commit, repris mot pour mot (seuls le préfixe `type(scope):` et le numéro de PR final sont retirés), jamais réécrit ni produit par un modèle de langage ; son texte ne vient pas de l'API.

  Pendant une suspension des travaux de l'Assemblée, à 18 h un jour sans autre carrousel, peuvent paraître en plus les **posts des programmes**, deux au plus par période : les **passages réécrits** (l'extrait affiché sur le site avant la période, puis celui relevé ensuite sur la même page source, dans le même thème) et les **extraits ajoutés** sur le site. La période figure sur la première image. **Tous** les extraits concernés y sont, sans sélection, rangés par candidature dans l'ordre alphabétique ; seuls manquent ceux dont la page source a changé, non comparables, et la légende le dit. Chaque extrait est cité mot pour mot et attribué (§8.2), sans commentaire ni qualification du changement ; la légende précise que la date est celle du relevé et que le nombre d'extraits ne dit rien d'un programme. **Exception nommée** à la règle ci-dessus : ces textes viennent des sites officiels des candidatures, et l'éditeur prépare et programme ces posts lui-même.

## 3. Modèle politique — les trois pièges

### 3.1 Groupe parlementaire ≠ parti

L'Assemblée publie des **groupes**. Le public raisonne en **partis**. Ce ne sont pas les mêmes objets : certains groupes rassemblent plusieurs partis, des députés y sont rattachés sans en être membres, et certains partis n'ont aucun groupe.

**Règle** : on affiche le groupe, nommé comme tel, avec une page de composition. Aucune traduction silencieuse groupe → parti. Une équivalence approximative présentée comme un fait est une fausse information.

### 3.2 Appartenance datée

Un député change de groupe en cours de législature. Un vote de 2024 doit être compté avec le groupe du député **à la date du vote**, jamais avec son groupe actuel.

**Règle** : l'appartenance est stockée avec ses dates de validité ; toute agrégation de votes joint sur l'appartenance à la date du scrutin. Une jointure sur l'appartenance courante réécrit l'histoire des votes.

### 3.3 Candidat ≠ député

Beaucoup de personnalités en lice n'ont jamais siégé à l'Assemblée, ou plus depuis plusieurs législatures. Leur absence de votes n'est pas une information sur elles.

**Règle** : le site ne présente jamais « la position de X » à partir de votes parlementaires. Il présente « les votes du groupe Y ». Une page de programme peut montrer, séparément, des extraits attribués à une candidature déclarée et les votes d'un groupe que des sources relient explicitement à cette candidature ; elle ne conclut jamais à un alignement. La limite est affichée sur les pages concernées, pas enfouie dans une FAQ.

## 4. Architecture fonctionnelle

```
Ingestion continue AN (dossiers + scrutins + députés + appartenances)
  → Base de faits horodatés
  → Thématisation (rattachement texte débattu → familles, hérité par scrutins et dossiers)
  → Pages structurées : thème × groupe × période
  → Chat (couche de routage, sans production de chiffres)
```

- L'ingestion tourne **au fil de l'eau**, sans validation humaine préalable : la donnée est brute et sourcée, il n'y a rien à valider éditorialement.
- Le point de contrôle humain porte sur **la thématisation** (§5) et sur la **qualité de l'ingestion**, pas sur le contenu affiché.

## 5. Thématisation

Un jugement n'entre dans le produit qu'à **deux endroits** : rattacher un texte à un ou plusieurs thèmes, et simplifier chaque article en une ligne dans le résumé « En bref » (§8.1). Les deux sont traités comme tels : critères explicites, résultat inspectable, correction possible. Ni l'un ni l'autre ne porte sur un vote ou un groupe.

**Le porteur du thème est le texte débattu, pas le dossier.** La source publie le lien vers le dossier de façon irrégulière *à l'intérieur d'un même texte* : la proposition de loi relative au droit à l'aide à mourir porte 297 scrutins avec dossier et 541 sans. Thématiser le dossier laisserait 541 votes du même texte hors thème — exactement la sélection éditoriale que §2 interdit.

Le texte est extrait de l'objet du scrutin par une règle déterministe : 8 428 scrutins sur 8 434 se regroupent en 322 textes. Un scrutin hérite des familles de son texte ; un dossier hérite du texte que ses propres scrutins nomment, et n'est classé directement que s'il n'a aucun scrutin.

Familles cibles — **seize**, référentiel fermé :

- Pouvoir d'achat (prix et tarifs, dont ceux de l'énergie, protection du consommateur, frais bancaires des particuliers, impôts et taxes des ménages)
- Économie / finances publiques (budget et comptes de l'État, lois de finances, fiscalité des entreprises, droit des sociétés, commerce, concurrence, banque et marchés financiers, commande publique, industrie)
- Logement / urbanisme / foncier (loyers, accès à la propriété, construction, locations de courte durée, urbanisme, droit immobilier)
- Travail / emploi (droit du travail, chômage, formation professionnelle, fonction publique, dialogue social, indépendants)
- Protection sociale / retraites (retraites, prestations et minima sociaux, politique familiale, protection de l'enfance, handicap, dépendance, financement de la sécurité sociale)
- Santé (accès aux soins, hôpital, médicament, professions de santé, prévention et santé publique)
- Environnement / énergie (transition et production d'énergie, transports, eau, biodiversité, déchets)
- Agriculture / alimentation (revenu agricole, pêche, phytosanitaires, foncier agricole)
- Numérique (données, IA, réseaux sociaux, fraude en ligne)
- Justice / sécurité (pénal, police, gendarmerie, prisons, terrorisme, sécurité civile, organisation des juridictions ; procédure judiciaire lorsqu'elle est l'objet du texte)
- Immigration (séjour, asile, éloignement, nationalité — **terrain sensible : factuel uniquement**)
- Éducation / culture (école, université, recherche, sport, culture, médias)
- Société / libertés (égalité, droits des personnes, fin de vie, bioéthique, laïcité, libertés publiques, mémoire et reconnaissance — **terrain sensible : factuel uniquement**)
- International / défense (ratification de traités, armées, aide au développement, Europe)
- Institutions / vie politique (Constitution, Parlement, motions de censure, élections, statut des élus, organisation de l'État)
- Collectivités / outre-mer (décentralisation, organisation et finances des collectivités, statuts de l'outre-mer et de la Corse)

Le référentiel est passé de huit à treize familles le 9 août 2026. Les huit précédentes concentraient justice, sécurité, immigration, éducation et culture dans « société / libertés » — les sujets les plus disputés de la législature dans le bac qu'on avait soi-même marqué sensible — et n'accueillaient ni l'international ni la défense.

Il est passé de treize à seize le 2 novembre 2026, après relecture des 341 textes en base. Trois familles mêlaient des sujets qu'un lecteur cherche séparément : « pouvoir d'achat / fiscalité » réunissait le budget de l'État et la consommation des ménages ; « santé / social » réunissait les soins et la protection sociale, retraites comprises ; « institutions / procédure » servait de fourre-tout, collectivités et volet procédural des lois de finances compris. Elles deviennent « pouvoir d'achat » et « économie / finances publiques », « santé » et « protection sociale / retraites », « institutions / vie politique » et « collectivités / outre-mer ». Les rattachements existants ont d'abord été renommés sur leur historique (dates, auteurs et motifs conservés) ; le reclassement texte par texte se fait ensuite par arbitrage, famille par famille.

Dans les deux cas, le découpage porte sur l'**objet** des textes ; il ne dit rien de leur orientation (§6).

Règles :

- Un texte peut appartenir à **plusieurs** familles, trois au plus ; on ne force pas l'unicité.
- On rattache sur le **sujet du texte**, jamais sur le code qu'il modifie ni sur le public qu'il vise : un texte qui touche au code de la sécurité sociale ou qui s'adresse aux étudiants relève de ce qu'il fixe, pas de son véhicule ni de ses destinataires.
- Une **résolution européenne** est rattachée sur son dispositif — ce qu'elle demande ou propose —, pas sur ses considérants.
- Le rattachement est **révisable** et son historique conservé.
- Un texte non rattaché reste **consultable** (liste dédiée), il n'est pas perdu.
- La méthode de rattachement est publiée sur le site, table de règles comprise.
- Trois chemins mènent à un rattachement : une **règle publiée** tranche quand la nature juridique du texte suffit (un projet de loi de finances est un texte budgétaire) ; sinon le modèle **propose** ; un humain peut **arbitrer** après coup, et son arbitrage prime. Le modèle ne voit que le libellé du texte.
- **Le rattachement ne s'affiche pas avec une étiquette d'origine.** Le site montre la famille, pas qui l'a décidée : lire « logement — auto » plutôt que « logement » déplace l'attention sans rien apprendre sur le vote. La traçabilité reste entière — l'auteur de chaque rattachement (règle, modèle ou mainteneur), sa justification et l'historique des révisions sont consultables sur la fiche du texte (§9).

**Économie d'appels.** Le rattachement est le seul poste du produit qui appelle un modèle, donc le seul qui coûte à l'usage. Trois leviers, dans cet ordre : le porteur est le texte et non le scrutin (8 434 scrutins tiennent en 322 textes, et scrutins comme dossiers en héritent) ; les règles publiées prennent ce qu'elles savent prendre sans un jeton ; le reste part au modèle **par lot**, le cadrage n'étant payé qu'une fois par lot. Un objet déjà rattaché n'est jamais resoumis. Un rafraîchissement de routine ne coûte donc que ce qui est nouveau, pas la taille de la base.

## 6. Neutralité — règles dures

- **Faits uniquement** : quel texte, ce qu'il prévoit, qui a voté quoi, résultat, étape.
- **Aucune évaluation du texte** (bon/mauvais, juste/injuste, efficace/non).
- **Aucune évaluation d'un groupe** : pas de score de cohérence, pas de taux de présence présenté comme un mérite, pas d'agrégat qui se lit comme un classement. **Exception nommée** : le registre des condamnations (§8.4) donne des nombres par parti et par groupe, en ordre alphabétique, jamais triés par nombre.
- **Des nombres, pas d'adverbes** : « rejeté par 280 voix contre 250 » ✅ ; « massivement rejeté » ❌.
- **Positions attribuées et on-record uniquement** : exposé des motifs, interventions en séance, position de vote ; pour une candidature déclarée, extrait exact de son programme primaire. Jamais de commentaire média ni de synthèse libre.
- **Lien vers la source officielle sur chaque chiffre affiché.**
- **Le LLM ne produit jamais un chiffre** (§8).

## 7. Traitement des votes

- **Répartition par groupe** (pour / contre / abstention / non-votants), chiffres bruts.
- **Vote sur l’ensemble** : un « vote final » désigne ici un scrutin dont l’objet officiel porte sur l’ensemble d’un texte. Il tranche la version soumise à cette lecture, pas nécessairement le devenir final de la loi. Un même texte peut donc avoir plusieurs votes sur l’ensemble.
- **Vote le plus récent d’un dossier** : lorsqu’un aperçu doit n’en retenir qu’un, il prend le vote sur l’ensemble le plus récent parmi ceux que la source rattache explicitement à ce dossier (date décroissante, puis numéro de scrutin publié). Les autres lectures restent accessibles. Aucun lien dossier ↔ scrutin n’est déduit d’une ressemblance de titres ; un scrutin sans dossier reste affiché comme tel.
- **Position nominale par député** disponible au détail du scrutin — c'est le niveau de preuve qui rend le site vérifiable.
- **Trou de couverture, pas second régime** : tous les scrutins publiés par l'Assemblée portent le décompte nominatif. Les votes à main levée ne sont pas publiés *sans* répartition — ils sont **absents du jeu de données**. Le site ne peut donc rien en dire. Cette lacune est **affichée comme telle** sur les pages concernées ; la taire laisserait croire à une exhaustivité que la source ne permet pas.
- **Scrutins sans dossier** : conservés et exposés. **69 % des scrutins de la législature en cours ne portent aucun rattachement à un dossier** — les écarter viderait le site des deux tiers des votes.
- **Ne jamais inventer de chiffres.**

## 8. Interfaces

### 8.1 Pages structurées — le socle

URL stables et partageables : thème, groupe, dossier, scrutin, député. Servies directement depuis la base : aucun risque d'invention, indexables, citables.

La fiche dossier comporte aussi une vue « Actes publiés par groupe ». Elle
réunit, dans un ordre stable et sans classement, les groupes dont la période
d'existence recouvre celle du dossier, les seuls votes finaux séparés par
lecture, et les amendements associés à la date du dépôt. Un groupe sans acte
reste affiché avec cet état explicite : son absence de ligne ne devient jamais
une abstention.

Un court paragraphe peut être publié sous le label **« Synthèse automatique »**.
Il est généré après ingestion à partir d'un paquet fermé de faits officiels et
d'identifiants de sources. Il est descriptif uniquement : aucun chiffre,
classement, comparaison, évaluation, intention, causalité ou position globale
de groupe ne peut y figurer. Les chiffres sont calculés et rendus par le code,
et les sources originales restent accessibles dans les listes exhaustives
« Scrutins » et « Amendements ».

Cette synthèse ne remplace donc jamais le verbatim des exposés sommaires. Les
déclarations externes de partis ou de groupes restent hors périmètre, sauf les
sources primaires explicitement publiées dans la page de programme décrite ci-dessous.

#### Ce que prévoit le texte

**« En bref »** dit, en mots de tous les jours, ce que change chaque article du
texte débattu (le porteur du thème, §5). Il s'affiche sur la fiche du dossier,
qui porte les versions publiées du texte. Le lien vers le texte officiel suit
toujours. Labellisé « Synthèse automatique ».

- **Une ligne par article**, 25 mots au plus, rangées sous les titres du texte.
  Aucun article n'est omis : rien à choisir entre les articles (§2). Un article
  de pure forme est dit comme tel (« date d'entrée en vigueur »). Un texte long
  s'affiche replié par grande partie.
- **La version est affichée** : la dernière version officielle publiée
  (déposée, adoptée par une chambre, définitive), avec sa date. Les lignes des
  versions précédentes restent consultables.
- **Sources du modèle** : les articles de cette version et le texte des
  articles de loi qu'ils modifient, dans leur rédaction en vigueur à la date de
  la version (Légifrance). Ni exposé des motifs, ni intitulés rédigés par les
  auteurs, ni presse.
- **Avant / après** quand l'article modifie une règle existante. Pas
  d'intention (« vise à »), pas de jugement, pas de jargon.
- **Contrôles du code**, ligne rejetée sinon : 25 mots au plus ; chaque nombre
  figure avec son unité dans les sources, en chiffres ou en lettres ; aucun
  calcul, arrondi ni conversion.
- **Ligne rejetée** : « Article N — résumé indisponible » et lien vers
  l'article. Jamais d'omission silencieuse.
- **Traçabilité** (§9) : chaque ligne garde l'empreinte de son article, le
  modèle et la version du prompt. Une erreur signalée est corrigée et inscrite
  au journal des corrections.

**Régénération — seulement ce qui a changé.**

- **Déclencheur** : la publication d'une nouvelle version officielle du texte.
  Une ingestion sans nouvelle version ne produit aucun appel.
- **Empreinte par article**, calculée sur le texte normalisé : marqueurs de
  navette (« (nouveau) », « (Supprimé) »), numéros d'alinéa, espaces et
  guillemets retirés. Un article dont l'empreinte est connue garde sa ligne,
  même renuméroté. Seuls les articles nouveaux ou modifiés sont envoyés au
  modèle, en un appel par version.
- **Changement de prompt** : les lignes existantes restent. Le nouveau prompt
  ne s'applique qu'aux versions publiées ensuite, sauf décision explicite de
  régénérer.
- **Plafond par passage** : un nombre maximal de textes traités par refresh,
  les textes votés le plus récemment en premier.

### 8.2 Programmes déclarés 2027

La page « Programmes et votes associés — 2027 » recense les candidatures dont une déclaration publique primaire est disponible. Pour chaque candidat, elle publie la déclaration, les organisations ou soutiens explicitement sourcés, le lien vers le programme et des extraits attribués à celui-ci, rattachés au référentiel fermé des thèmes.

- **Seul le site officiel du candidat fait foi.** Le lien vers le programme et la source de chaque extrait sont sur ce site, ou sur un document hébergé ailleurs mais lié directement depuis lui. Un candidat sans programme vérifiable n'affiche rien plutôt qu'une source tierce.
- Le site officiel est le site au nom du candidat, quel qu'en soit l'éditeur légal (mentions légales à l'appui) ; à défaut de site personnel, celui de son parti. Un réseau social n'en est jamais un ; en cas de doute, aucun site n'est retenu.
- Un extrait est retrouvé mot pour mot dans sa source, sans reformuler ni compléter : seules la casse, les accents, la ponctuation et les espaces peuvent différer. `scripts/seed-candidates-2027.mjs` refuse toute source hors du site officiel, `scripts/check-candidate-sources.mjs` revérifie la présence des extraits.
- **Un PDF connu dispense de reparcourir le site.** Pour une candidature qui cite un PDF, on ne lit que ce PDF et, pour repérer une nouvelle version, une seule page de son site. Certains sites bannissent les visiteurs trop assidus.
- Un extrait porte toujours son lien source et sa date lorsqu'elle est publiée.
- Les sources de programme (lien du programme, sources des extraits, page qui annoncerait un nouveau PDF) sont relues chaque jour ; la déclaration de candidature et les pages d'organisation ne le sont pas. Une source modifiée ouvre une issue de revue par candidature, avec les fragments ajoutés et retirés, ou complète celle déjà ouverte pour cette candidature. Le texte gardé pour ce calcul n'est jamais publié sur le site.
- Parti, soutien de campagne et groupe parlementaire sont des objets distincts. Un groupe n'est associé à une candidature que lorsqu'une source le dit ; son vote reste celui du groupe, à la date du scrutin.
- La comparaison est côte à côte : aucun score, étiquette « aligné / non aligné », résumé libre ni position personnelle déduite n'est produit.
- Tant qu'aucune déclaration vérifiable n'est enregistrée, la page affiche explicitement cet état au lieu de données de démonstration.

### 8.3 Chat — surcouche

Le chat **route et cite**, il ne rédige pas les faits.

- Le LLM interprète la demande (thème + groupe + période) et sélectionne les données.
- Les chiffres affichés proviennent de la base, jamais du texte généré.
- Chaque réponse renvoie vers les pages et les sources officielles.

Motif : une seule hallucination sur un chiffre de vote détruit la crédibilité de l'ensemble, et c'est irrattrapable en période électorale.

### 8.4 Condamnations définitives

Un registre recense les condamnations pénales définitives des députés de la législature, des membres du Gouvernement et des candidatures déclarées pour 2027. Il s'affiche sur leur fiche, dans un onglet dédié et dans le récap de la semaine (§2).

- **Définitives seulement** : ni enquête, ni mise en examen, ni décision frappée d'appel ou de pourvoi.
- **Source officielle nommant la personne** : une entrée sans lien vers une telle source n'est pas publiée. Ni la presse ni Wikipédia ne suffisent ; Wikipédia et Wikidata servent au repérage interne. Une décision pseudonymisée n'est jamais rapprochée d'une personne.
- **Relecture humaine** avant toute publication. Le rattachement se fait par identifiant vérifié, jamais par le seul nom ; un cas ambigu n'est pas publié.
- Une entrée porte la juridiction, la date, l'infraction telle que qualifiée, la peine, le lien et la date de vérification. Aucun résumé, aucun qualificatif, aucune icône ni couleur d'alerte.
- **Toutes les entrées vérifiées sont affichées** (§2). La page dit que le registre ne contient que ce qu'une source officielle publie, et que l'absence d'entrée n'est pas un casier vierge.
- **Nombres** par personne, parti, groupe, année et infraction : calculés par le code, chacun ouvre la liste comptée, la règle de comptage est publiée. Parti et groupe restent distincts (§3.1), à la date de la condamnation et à la date du jour.
- **Revérification** au moins hebdomadaire. Réhabilitation, amnistie, annulation ou erreur : l'entrée et les nombres sont corrigés, sans rappeler l'information retirée. Chaque page permet de signaler une erreur.
- **Rien de nominatif dans le dépôt** : les entrées vivent en base seulement, l'historique Git ne permettant pas un retrait.

## 9. Défense méthodologique

Un site qui rapproche votes et forces politiques avant une présidentielle sera contesté sur sa méthode. La défense se construit en amont, pas après :

- Méthode de thématisation et de tri **publiée**.
- Chaque chiffre **traçable** jusqu'à la source officielle.
- Données sous **Licence Ouverte** (open data AN), réutilisation licite.
- Corrections **journalisées** publiquement.
- Aucun agrégat comparatif entre groupes qui ressemble à une note. Les nombres du registre des condamnations suivent la règle du §8.4.

## 10. Sources de données

### Socle Assemblée nationale — `data.assemblee-nationale.fr`

Colonne vertébrale. XML / JSON. Jeux clés :

- **Scrutins** : position de vote de chaque député (→ §7). Priorité absolue.
- **Acteurs et organes** : députés, groupes, **mandats et appartenances datées** (→ §3.2).
- Dossiers législatifs (titres, dépôts, commissions, rapporteurs, dates).
- **Amendements** : auteur, cosignataires, **exposé sommaire**, sort. Ingérés depuis l'archive de la législature. Ce sont les seules raisons de vote que la source publie sous forme structurée — il n'existe aucun champ « raison du vote » dans le jeu des scrutins.
- Comptes rendus de séance : explications de vote sur l'ensemble d'un texte, reproduites mot pour mot (SPEC-explications-vote).

### Vie publique — `vie-publique.fr`

- « Panorama des lois » : résumés en langage clair et neutre, aide à la thématisation.
- Depuis avril 2026, l'accès aux dossiers législatifs passe par Vie publique (redirections depuis Légifrance).

### Légifrance via PISTE

API officielle : textes promulgués, droit en vigueur, Journal officiel. Auth OAuth, sandbox + production.

### Journal officiel en open data — `echanges.dila.gouv.fr/OPENDATA/JORF`

Archives quotidiennes de la DILA, sans identifiant. Décrets relatifs au Gouvernement (nominations, compositions, démissions, attributions), rattachés aux mandats par date de parution et nom complet.

### HATVP — `hatvp.fr`

Déclarations d'intérêts des députés et des membres du Gouvernement, sous Licence Ouverte, reprises mot pour mot avec leur date de dépôt et leur lien. Les noms des collaborateurs ne sont pas repris ; aucune déclaration de patrimoine d'un député n'est demandée.

### Condamnations définitives

Sources officielles nommant la personne : Conseil constitutionnel (déchéances), Journal officiel, communiqués de juridictions ou de parquets. Wikipédia et Wikidata : repérage seulement, jamais citées comme source (§8.4).

### Couches tierces (vérifier la pérennité avant d'en dépendre)

- **CIVIX** : agrège scrutins, votes individuels, groupes, dossiers, sans interprétation.
- **Tricoteuses** (`@tricoteuses/assemblee`) : données AN nettoyées.
- **NosDéputés.fr / ParlAPI.fr** (Regards Citoyens) : recherche plein texte.

### Sénat — `data.senat.fr`

**Hors périmètre initial**, choix assumé : l'Assemblée est élue au suffrage universel direct, ses votes sont les plus lisibles pour l'usage visé. À rouvrir si besoin.

## 11. Stack

- **Backend Rust** — Axum, Tokio, sqlx, serde.
- **Frontend React/TypeScript** — Vite, SPA, TanStack Query, Tailwind.
- **Base** : PostgreSQL local sur le VPS.
- Clean Architecture + DDD, couche application découpée par use case. Les consignes détaillées vivent dans les fichiers locaux `.agents/`.
- LLM en BYOK, cantonné à la thématisation et aux synthèses descriptives
  strictement bornées — **jamais à la production de chiffres**.

## 12. Feuille de route

- [x] **Phase 0** — Repo, ingestion des dossiers législatifs AN.
- [x] **Phase 1** — Enrichissement du domaine dossier (étape, initiateurs, commission, documents, résumé).
- [x] **Phase 2** — **Acteurs** : référentiel députés et groupes, appartenances datées (§3.2).
- [x] **Phase 3** — **Scrutins** : ingestion, positions nominales, répartition par groupe.
- [x] **Phase 4** — **Thématisation** : textes débattus, familles, méthode publiée (§5).
- [x] **Phase 4bis** — **Amendements** : ingestion, rattachement au dossier, exposé sommaire verbatim sur la page dossier.
- [x] **Phase 4ter** — **Actes par groupe** : votes finaux par lecture, amendements associés et synthèse automatique descriptive pré-calculée.
- [ ] **Phase 4quater** — **En bref** (§8.1) : ingestion des versions du texte et des articles modifiés (Légifrance), une ligne par article, chiffres et longueur vérifiés, régénération par empreinte d'article.
- [ ] **Phase 5** — Pages publiques thème × groupe × période.
- [ ] **Phase 5bis** — Programmes déclarés 2027 : candidatures, extraits sourcés et accès séparé aux votes des groupes associés.
- [ ] **Phase 6** — Chat de routage (§8.2).
- [ ] **Phase 7** — Page méthodologie, journal des corrections (§9).

## Non-objectifs

- Pas de note, de classement ni de score attribué à un groupe ou à une personne. Les nombres du registre des condamnations (§8.4) ne sont ni triés ni commentés.
- Pas d'opinion, pas de conclusion éditoriale, pas de recherche de viralité : les publications Instagram (§2) montrent l'outil et ses données, elles ne forment pas un média d'opinion, et aucun contenu n'est choisi ni formulé pour son potentiel de partage.
- Pas de traduction groupe → parti sans base factuelle.
- Pas de prédiction électorale, pas de comparaison de programmes.
- Pas de chiffre produit par un LLM.
