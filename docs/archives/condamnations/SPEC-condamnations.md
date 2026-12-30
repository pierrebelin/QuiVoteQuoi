# CONDAMNATIONS — Registre des condamnations définitives, premier lot

> Saisir, relire et publier les condamnations pénales définitives des députés, des membres du Gouvernement et des candidatures déclarées pour 2027, puis les afficher sur leur fiche avec leur source officielle. Premier lot de #1599. Règles de la charte : §8.4.

## 1. Contexte <!-- kit:context -->

Le site montre les votes, les déclarations d'intérêts et les programmes, pas les condamnations. Aucune source publique ne les recense de façon exhaustive : chaque entrée est donc saisie et relue à la main, depuis une source officielle qui nomme la personne. Le registre comptera peu d'entrées au départ ; l'onglet dédié, les nombres et le récap attendent qu'il soit alimenté.

## 2. Vocabulaire <!-- kit:vocabulary -->

| Terme | Définition |
|---|---|
| Condamnation définitive | Condamnation pénale qui n'est plus susceptible d'appel ni de pourvoi |
| Entrée | Une condamnation définitive d'une personne, telle que le registre la porte |
| Source officielle | Décision du Conseil constitutionnel, Journal officiel, communiqué d'une juridiction ou d'un parquet |
| Déchéance | Perte du mandat de député constatée par le Conseil constitutionnel après une condamnation ; source possible d'une entrée, jamais une entrée |
| Fiche | Fiche de député, fiche de membre du Gouvernement ou candidature dans la vue « Par candidature » |
| Relecture | Contrôle humain de l'entrée contre sa source, préalable à toute publication |
| Vérification | Contrôle daté qu'une entrée publiée est toujours exacte et publiable |
| Date de rappel | Date facultative, interne, à laquelle une réhabilitation de plein droit est à contrôler |
| Trace | Date et nature d'une correction, ou date et motif d'un retrait, sans aucun élément sur la personne ni sur l'affaire |

## 3. Vue d'ensemble <!-- kit:overview -->

```mermaid
flowchart TD
    A[Source officielle trouvée] --> B[Saisir l'entrée CU-01]
    B --> C[Brouillon, invisible du public]
    C -- abandon --> X[Effacé, sans trace RM-09]
    C --> D{Relecture CU-02 : définitive, nommée, bonne personne ? RM-01 à RM-04}
    D -- non --> C
    D -- oui --> E[Publiée sur les fiches CU-05]
    E -- vérification CU-03 --> E
    E -- correction relue CU-02 --> E
    E -- motif de retrait RM-12 --> F[Retirer CU-04]
    F --> G[Entrée effacée, trace anonyme RM-09]
```

## 4. Cas d'usage <!-- kit:use-cases -->

### CU-01 — Saisir une entrée
**Acteur** : mainteneur · **Intention** : enregistrer une condamnation trouvée dans une source officielle · **Fréquence** : rare

**Scénario nominal :**
1. Le mainteneur choisit la personne parmi les fiches du site et saisit son identifiant Wikidata (RM-04).
2. Il saisit juridiction, date de la décision, infractions, peine, puis nature et lien de chaque source (RM-05) et, s'il peut l'estimer, une date de rappel (RM-13).
3. Le brouillon est enregistré avec son auteur ; le public ne le voit pas.

**Variantes :** un brouillon se modifie ou s'abandonne (RM-09).
**Erreurs :** champ obligatoire manquant, date de décision future, date de rappel passée, identifiant Wikidata mal formé ou lien non sécurisé → refus, avec le champ en cause ; une condamnation dont les sources ne disent pas tout n'est donc pas saisie (RM-03). Entrée de même personne, juridiction et date déjà présente → avertissement, le mainteneur confirme ou renonce (RM-06).

### CU-02 — Relire et publier
**Acteur** : mainteneur · **Intention** : ne publier qu'une entrée contrôlée contre sa source · **Fréquence** : à chaque saisie ou correction

**Scénario nominal :**
1. Le mainteneur ouvre le brouillon et ses sources.
2. Il confirme séparément trois points : condamnation définitive (RM-01), sources officielles nommant la personne (RM-02), bonne personne, fiche et élément Wikidata ouverts et concordants (RM-04).
3. Il publie ; l'entrée paraît sur les fiches, vérifiée à la date du jour.

**Variantes :** la correction d'une entrée publiée passe par la même relecture ; la version publiée reste affichée jusqu'à la publication de la correction, qui l'efface et laisse une trace (RM-09). Une correction abandonnée ne change rien à l'entrée publiée. Mauvaise personne → retrait pour erreur (CU-04) et nouvelle saisie, jamais une correction.
**Erreurs :** un point non confirmé → publication refusée, le brouillon reste.

### CU-03 — Revérifier les entrées publiées
**Acteur** : mainteneur · **Intention** : s'assurer que chaque entrée reste exacte · **Fréquence** : hebdomadaire

**Scénario nominal :**
1. L'écran d'administration liste les entrées à revérifier, la plus ancienne vérification d'abord (RM-08), celles dont la date de rappel est atteinte (RM-13) et celles dont la personne n'a plus de fiche (RM-12).
2. Le mainteneur rouvre les sources et contrôle l'entrée.
3. Il confirme ; la date de vérification devient celle du jour.

**Variantes :** date de rappel atteinte → retrait pour réhabilitation si elle est acquise (CU-04), sinon nouvelle date de rappel ou suppression de celle-ci ; entrée inexacte, ou source perdue mais remplacée par une autre source officielle → correction (CU-02) ; entrée qui n'a plus à figurer → retrait (CU-04).

### CU-04 — Retirer une entrée publiée
**Acteur** : mainteneur · **Intention** : faire disparaître une entrée qui n'a plus à figurer · **Fréquence** : exceptionnelle

**Scénario nominal :**
1. Le mainteneur choisit un motif (RM-12).
2. Il confirme, averti que l'effacement est irréversible.
3. L'entrée disparaît aussitôt des fiches et du registre ; seule reste la trace de retrait (RM-09).

### CU-05 — Consulter les condamnations d'une personne
**Acteur** : lecteur · **Intention** : lire les condamnations définitives et remonter à la source · **Fréquence** : courante

**Scénario nominal :**
1. Le lecteur ouvre une fiche ; une ligne donne le nombre de condamnations définitives inscrites au registre.
2. Il lit, de la plus récente à la plus ancienne : infractions, juridiction, date, peine, lien vers chaque source, date de vérification.
3. Sous la liste : « Condamnations définitives seulement. Ce registre peut être incomplet. », un lien pour signaler une erreur, un lien vers la méthode.

**Variantes :** fiche de député → liste repliée, dépliée à la demande ; membre du Gouvernement et candidature → liste visible d'emblée. Aucune entrée publiée → rien ne s'affiche (RM-07).
**Erreurs :** registre indisponible → la fiche s'affiche et dit que le registre n'a pas pu être chargé ; jamais une absence silencieuse.

### CU-06 — Lire la méthode du registre
**Acteur** : lecteur · **Intention** : comprendre ce que contient le registre et demander une correction · **Fréquence** : occasionnelle

**Scénario nominal :**
1. Le lecteur ouvre la page de méthode depuis un bloc, ou depuis le pied de page du site quand aucune entrée n'est affichée.
2. Elle énonce : personnes couvertes, règle de comptage (une entrée compte pour une condamnation), condamnations définitives seulement, sources admises, relecture, revérification, motifs de retrait, incomplétude, dont les personnes sans identifiant Wikidata vérifié (RM-07), moyen de signaler une erreur (RM-10).

## 5. Règles métier <!-- kit:business-rules -->

### RM-01 — Condamnation pénale définitive
- **Énoncé** : seule une condamnation pénale définitive est publiée ; enquête, mise en examen, décision frappée d'appel ou de pourvoi, décision électorale non pénale sont exclues · **Origine** : charte §8.4 · **Sévérité** : bloquante
- **S'applique à** : CU-02, CU-03

### RM-02 — Source officielle nommant la personne
- **Énoncé** : une entrée est publiée seulement si elle renvoie à au moins une source officielle ; chaque source citée nomme la personne ; presse, Wikipédia et décision pseudonymisée ne suffisent jamais · **Origine** : charte §8.4 · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02, CU-03

### RM-03 — Déchéance comme source
- **Énoncé** : une décision de déchéance peut être la source d'une entrée ; l'entrée porte la condamnation d'origine, pas la déchéance. Ce que la décision ne donne pas (juridiction, date, infraction, peine) vient d'une autre source officielle citée à côté ; à défaut, l'entrée n'est pas saisie · **Origine** : choix produit (D-01) · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02

### RM-04 — Rattachement vérifié
- **Énoncé** : une entrée est rattachée à une personne désignée par l'identifiant de sa fiche, choisie par le mainteneur, et par son identifiant Wikidata, contrôlé à la relecture ; sans identifiant Wikidata vérifié, l'entrée n'est pas publiée ; aucun rapprochement n'est fait sur le nom seul, un cas ambigu n'est pas publié. Une personne qui a plusieurs fiches voit la même entrée sur chacune, si le lien entre ces fiches est établi par un identifiant ou par le mainteneur · **Origine** : charte §8.4, #1599 (D-05) · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02, CU-05

### RM-05 — Contenu d'une entrée
- **Énoncé** : une entrée porte juridiction, date de la décision, une ou plusieurs infractions, peine, nature et lien d'une ou plusieurs sources ; infractions et peine reprennent les termes des sources, sans résumé, qualificatif, icône ni couleur d'alerte, et rien n'est produit par un modèle de langage · **Origine** : charte §8 et §8.4 · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02, CU-05

### RM-06 — Une condamnation, une entrée
- **Énoncé** : une même affaire donne une seule entrée, celle de la décision devenue définitive ; plusieurs infractions jugées ensemble restent dans la même entrée · **Origine** : choix produit · **Sévérité** : avertissement
- **S'applique à** : CU-01, CU-02

### RM-07 — Exhaustivité et lacune affichée
- **Énoncé** : toutes les entrées publiées d'une personne sont affichées ; la fiche sans entrée n'affiche rien, et la page de méthode dit que l'absence d'entrée n'est pas un casier vierge · **Origine** : charte §2 et §8.4 · **Sévérité** : bloquante
- **S'applique à** : CU-05, CU-06

### RM-08 — Vérification hebdomadaire
- **Énoncé** : une entrée publiée dont la vérification remonte à plus de 7 jours est listée comme à revérifier dans l'administration ; elle reste affichée au public avec sa date de vérification · **Origine** : charte §8.4, choix produit (D-03) · **Sévérité** : avertissement
- **S'applique à** : CU-03, CU-05

### RM-09 — Effacement au retrait et à la correction
- **Énoncé** : le retrait d'une entrée efface toutes ses données, correction en attente comprise, et ne garde que la date et le motif ; la publication d'une correction efface la version remplacée et ne garde que la date ; l'abandon d'un brouillon ne laisse aucune trace · **Origine** : charte §8.4 et §9, choix produit (D-02) · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02, CU-04

### RM-10 — Rien de nominatif dans le dépôt public
- **Énoncé** : aucune entrée, aucun brouillon et aucun signalement nominatif ne passe par le dépôt public · **Origine** : charte §8.4 · **Sévérité** : bloquante
- **S'applique à** : transverse
- **Conforme** : signaler une erreur par e-mail, à l'adresse de contact du site. **Non conforme** : y inviter par une issue publique.

### RM-11 — Administration réservée
- **Énoncé** : brouillons, saisie, relecture, vérification et retrait sont réservés au mainteneur authentifié ; le public ne lit que les entrées publiées · **Origine** : comportement existant des écritures du site · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02, CU-03, CU-04

### RM-12 — Motifs de retrait
- **Énoncé** : une entrée est retirée pour réhabilitation, amnistie, annulation, erreur, source indisponible (aucune source officielle ne la prouve plus) ou hors périmètre (la personne n'a plus aucune fiche) ; dans ce dernier cas l'entrée cesse d'être affichée et l'administration la liste jusqu'au retrait · **Origine** : charte §8.4, choix produit · **Sévérité** : bloquante
- **S'applique à** : CU-03, CU-04

### RM-13 — Rappel de réhabilitation
- **Énoncé** : une entrée peut porter une date de rappel, jamais publiée ; à partir de cette date, l'administration la liste comme à contrôler pour réhabilitation, même vérifiée depuis moins de 7 jours, jusqu'au retrait ou au changement de la date. Le rappel ne retire ni ne masque rien ; modifier la date n'est pas une correction et ne laisse aucune trace · **Origine** : choix produit (D-04) · **Sévérité** : avertissement
- **S'applique à** : CU-01, CU-03

## 6. Données <!-- kit:data -->

| Donnée | Description | Source | Importance |
|---|---|---|---|
| Personne | Fiche ou fiches auxquelles l'entrée est rattachée | saisie | essentielle |
| Identifiant Wikidata | Celui de la personne, interne, jamais publié | saisie | essentielle |
| Juridiction, date de la décision | Celles de la décision devenue définitive | saisie | essentielle |
| Infractions, peine | Dans les termes des sources | saisie | essentielle |
| Sources | Nature et lien de chacune, une au moins | saisie | essentielle |
| Date de vérification | Dernier contrôle humain | calculée | essentielle |
| Date de rappel | Contrôle d'une réhabilitation de plein droit, facultative, jamais publiée | saisie | secondaire |
| Date de première publication | Servira au récap de la semaine | calculée | secondaire |
| Auteur de la saisie et de la relecture | Interne, jamais publié | saisie | secondaire |
| Trace | Date et motif d'un retrait, ou date d'une correction | calculée, saisie | essentielle |
| Adresse de contact | Destinataire des signalements, réglée sur le serveur | saisie | essentielle |

## 7. États et transitions <!-- kit:states -->

| État | Événement | État suivant | Condition |
|---|---|---|---|
| — | saisie | Brouillon | données complètes (RM-05) |
| Brouillon | publication | Publiée | trois confirmations (CU-02) |
| Brouillon | abandon | effacée | jamais publiée |
| Publiée | vérification | Publiée | contrôle conforme |
| Publiée | changement de la date de rappel | Publiée | aucune trace (RM-13) |
| Publiée | publication d'une correction | Publiée, trace | trois confirmations |
| Publiée | abandon d'une correction | Publiée | entrée inchangée |
| Publiée | retrait | effacée, trace | motif choisi (RM-12) |

## 9. Relations <!-- kit:relations -->

| Amont | Aval |
|---|---|
| Référentiel des députés et des membres du Gouvernement : fiches et identifiants | Fiches de député et de membre du Gouvernement |
| Registre des candidatures 2027, avec son lien vers la fiche de député | Page de candidature |
| — | Lots suivants : onglet, nombres, récap de la semaine |

## 10. Hors périmètre <!-- kit:out-of-scope -->

| Exclusion | Raison |
|---|---|
| Onglet du registre, nombres par parti, groupe, année et infraction | Lot suivant, quand le registre aura assez d'entrées |
| Parti et groupe à la date de la décision | Utiles aux seuls regroupements du lot suivant |
| Récap de la semaine, site et Instagram | Lot suivant ; la date de première publication et la trace de retrait le préparent |
| Affichage public des traces de correction et de retrait | Lot suivant, avec le récap ; ce lot les enregistre |
| Repérage automatique sur Wikipédia et Wikidata | Lot suivant ; la saisie part ici d'une source déjà trouvée |
| Décisions électorales non pénales | Restent dans #1523 |
| Mises en examen | Abandonnées (#1600) |

## 11. Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|---|---|
| H1 | La même personne peut saisir et relire : le site n'a qu'un mainteneur, la relecture est une étape distincte, pas une seconde personne | Mainteneur |
| H2 | Une personne sans élément Wikidata n'a pas d'entrée publiable ; la page de méthode le dit (RM-07) | Mainteneur |
| H3 | Le bloc reprend le rendu des maquettes, sans la ligne parti et groupe | Mainteneur |

## 12. Questions ouvertes <!-- kit:open-questions -->
<!-- kit:cols n,severity,question,impact,options -->

Aucune.

## 13. Décisions <!-- kit:decisions -->

### D-01 — La déchéance prouve la condamnation, elle n'est pas affichée à part
Choix : le registre porte la condamnation et cite la décision de déchéance comme source ; #1523 garde les décisions électorales non pénales
Pourquoi : une affaire n'apparaît qu'une fois, et le registre ne contient que du pénal
Écarté : déchéance dans #1523 seulement (registre privé de ses principales sources) ; aux deux endroits (doublon sur la fiche)
Liens : RM-01, RM-03

### D-02 — Un retrait ne laisse qu'une trace anonyme
Choix : effacer l'entrée, garder la date et le motif ; même principe pour une version corrigée
Pourquoi : l'information retirée ne doit pas subsister, et le récap doit pouvoir signaler un retrait
Écarté : entrée masquée (l'information subsiste) ; aucune trace (retrait impossible à signaler)
Liens : RM-09, CU-04

### D-03 — Une vérification en retard ne masque pas l'entrée
Choix : laisser l'entrée en ligne avec sa date, la signaler au mainteneur
Pourquoi : une semaine d'absence viderait le registre
Écarté : masquage automatique (disparitions sans rapport avec les faits)
Liens : RM-08, CU-03

### D-04 — Une date de rappel signale la réhabilitation de plein droit
Choix : une date facultative saisie avec l'entrée, qui la signale au mainteneur le jour venu
Pourquoi : cette réhabilitation s'acquiert avec le temps et aucune source ne la publie
Écarté : contrôle humain seul (oubli probable) ; retrait automatique (l'échéance dépend de faits que le site ignore)
Liens : RM-13, CU-03

### D-05 — Identifiant Wikidata vérifié en plus de la fiche
Choix : chaque entrée porte l'identifiant de la fiche et l'identifiant Wikidata de la personne
Pourquoi : c'est le rattachement demandé par #1599, et il écarte les homonymes
Écarté : fiche du site seule
Liens : RM-04, CU-02

## 14. Points techniques <!-- kit:technical-points -->
<!-- kit:cols n,point,raised-by -->

| # | Point | Raised by |
|---|---|---|
| T1 | Les entrées doivent survivre aux réécritures du référentiel des acteurs et du registre des candidatures | RM-04 |
| T2 | Effacement au retrait et données contenues dans les sauvegardes et les journaux | RM-09 |
| T3 | Caches des fiches après un retrait ou une correction | CU-04 |
| T4 | Adresse de contact lue dans la configuration du serveur, jamais versionnée | RM-10 |
| T5 | Données de test et maquettes fictives seulement | RM-10 |
