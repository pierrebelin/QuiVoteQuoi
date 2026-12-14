# DEPUTES-VOTES — Députés de la 17e législature et leurs votes

> Exposer la liste exhaustive des députés de la 17e législature, la fiche de chacun, ses votes nominaux avec le groupe publié à la date du scrutin, ses initiatives et sa participation en nombres bruts. Destinataires : le front des fiches (#1517, #1518) et tout lecteur de l'API. Le lot respecte les règles d'exhaustivité (§2), d'appartenance datée (§3.2) et de neutralité (§6) du README. Issue #1516, chantier « fiches des députés » de #76.

## 1. Contexte <!-- kit:context -->

Aujourd'hui, on ne voit les votes d'un député qu'en ouvrant chaque scrutin. La fiche d'un député donne son parcours mais ni ses votes, ni ses appartenances de groupe, ni ses initiatives, et aucune liste des députés n'existe. Sans ce lot, le front ne peut ni lister les députés ni relier une mention à une fiche (#1517, #1518). Le référentiel dont dépend le lot (mandats terminés, fonctions, profession) est livré : #1515, commit 337893b.

## 2. Vocabulaire <!-- kit:vocabulary -->

| Terme | Définition |
|---|---|
| Député de la législature | Personne qui détient au moins un mandat de député de la 17e législature, en cours ou terminé. |
| Période de mandat | Intervalle entre la prise de fonction et la fin d'un mandat de la 17e législature. Un député peut en avoir plusieurs (sortie du Gouvernement, reprise de mandat). |
| Scrutin public | Scrutin publié par l'Assemblée avec son décompte nominatif (ordinaire ou solennel). Les votes à main levée sont absents de la source. |
| Groupe publié au scrutin | Groupe sous lequel l'Assemblée range le député dans le décompte nominatif de ce scrutin. |
| Prendre part | Avoir voté pour, contre ou s'être abstenu dans un scrutin. Un non-votant n'a pas pris part. |
| Non-votant | Député inscrit au décompte nominatif comme non-votant (président de séance, membre du Gouvernement…), avec la cause publiée. |
| Mise au point | Déclaration publiée après un scrutin où le député indique la position qu'il voulait exprimer. Elle ne modifie pas le décompte. |
| Initiative | Dossier dont le député est à l'origine, amendement dont il est auteur ou cosignataire, explication de vote prononcée en séance. |
| Thème | Une des 16 familles de thèmes. Le thème est porté par le texte débattu, et un scrutin hérite des familles de son texte. Ce n'est jamais un jugement sur le vote. |

## 3. Vue d'ensemble <!-- kit:overview -->

```mermaid
flowchart TD
    L[Liste des députés de la 17e<br/>CU-01] --> F[Fiche d'un député<br/>CU-02]
    F --> Q{Député de la 17e ? RM-01}
    Q -- non --> NF[Fiche absente,<br/>même message pour tout identifiant RM-02]
    Q -- oui --> V[Votes nominaux<br/>CU-03]
    Q -- oui --> P[Participation X sur Y<br/>CU-04]
    Q -- oui --> I[Initiatives<br/>CU-05]
    V --> G[Groupe publié au scrutin RM-04]
    V --> E{Votes trouvés ?}
    E -- aucun --> EV[Liste vide + périodes de mandat<br/>et causes de fin RM-09]
    E -- oui --> T{Filtre thème ?}
    T -- oui --> TL[Scrutins du thème +<br/>nombre de votes sans thème RM-10]
    P --> PY[Y = scrutins des périodes de mandat RM-06<br/>X = pour + contre + abstention RM-05]
```

## 4. Cas d'utilisation <!-- kit:use-cases -->

### CU-01 — Lister les députés de la législature

**Acteur** : lecteur ou front · **Intention** : parcourir tous les députés de la 17e législature · **Fréquence** : à chaque ouverture de la liste

**Scénario nominal :**
1. Le lecteur demande la liste des députés.
2. Le système renvoie chaque député de la législature, mandats terminés compris (RM-01, RM-03).
3. Chaque entrée porte le nom, la circonscription du dernier mandat de la 17e, l'état du mandat et le groupe : l'appartenance en cours, ou à défaut la dernière avec sa date de fin (RM-11).
4. Les entrées sont triées par ordre alphabétique stable (RM-03).
5. Chaque entrée porte le lien vers la fiche officielle du député (RM-08).

**Variantes :** un député sans aucune appartenance de groupe connue est listé avec la mention explicite « groupe non publié », jamais omis.

### CU-02 — Consulter la fiche d'un député

**Acteur** : lecteur ou front · **Intention** : connaître le parcours daté d'un député · **Fréquence** : à chaque ouverture d'une fiche

**Scénario nominal :**
1. Le lecteur demande la fiche par identifiant de député.
2. Le système renvoie l'identité, la profession publiée et les mandats de toutes les législatures, y compris l'état, les causes d'entrée et de fin, le suppléant et le mandat repris.
3. Il renvoie les appartenances de groupe datées (groupe, qualité, début, fin), du plus récent au plus ancien (RM-11).
4. Il renvoie les fonctions datées (Bureau, présidences de commission permanente, présidences de groupe).
5. Chaque fait porte le lien vers sa source officielle (RM-08).

**Erreurs :** un identifiant vide, invalide, inconnu, ou celui d'une personne sans mandat de la 17e renvoie une fiche absente, avec le même message dans tous les cas (RM-01, RM-02).

### CU-03 — Consulter les votes d'un député

**Acteur** : lecteur ou front · **Intention** : voir comment le député a voté, scrutin par scrutin · **Fréquence** : à chaque ouverture de l'onglet des votes

**Scénario nominal :**
1. Le lecteur demande les votes d'un député, page par page, avec ou sans filtre de thème et de position.
2. Le système renvoie les votes nominaux du député dans les scrutins publics de la 17e législature, du plus récent au plus ancien (RM-07).
3. Chaque vote porte la date et le numéro du scrutin, son objet, son résultat, la position du député au décompte nominatif (y compris non-votant, avec la cause publiée ou la mention « cause non publiée »), le vote par délégation s'il y a lieu, le groupe publié au scrutin (RM-04), les thèmes hérités du texte débattu et le lien officiel du scrutin (RM-08).
4. Une mise au point publiée accompagne le vote sans en changer la position (RM-12).
5. Avec un filtre de thème, la réponse donne aussi le nombre de votes du député sans thème qui satisfont les autres filtres (RM-10).

**Variantes :**
- Filtre de position : pour, contre, abstention ou non-votant. Avec deux filtres, seuls les votes qui satisfont les deux sont gardés.
- Une page au-delà de la dernière renvoie une liste vide, pas une erreur.
- Un député qui ne figure dans aucun décompte nominatif reçoit une liste vide avec ses périodes de mandat et leurs causes de fin (RM-09).

**Erreurs :** un député inconnu donne la même réponse qu'en CU-02 (RM-02). Une valeur de thème ou de position inconnue est refusée avec la liste des valeurs admises.

### CU-04 — Consulter la participation d'un député

**Acteur** : lecteur ou front · **Intention** : savoir à combien de scrutins le député a pris part, sur combien de scrutins tenus pendant son mandat · **Fréquence** : avec la fiche

**Scénario nominal :**
1. Le lecteur demande la participation d'un député.
2. Le système compte Y, le nombre de scrutins publics tenus pendant les périodes de mandat de la 17e (RM-06).
3. Il compte X, le nombre de ces scrutins où le député a voté pour, contre ou s'est abstenu (RM-05).
4. Il compte aussi les scrutins de Y où le député est non-votant, par cause publiée ; les non-votants sans cause publiée forment le total « cause non publiée ».
5. Il renvoie « X sur Y », les périodes de mandat retenues, et le texte de la règle de calcul (RM-06).

**Résultat attendu :** deux nombres bruts et la règle qui les produit, sans pourcentage, rang ni comparaison (RM-13).

### CU-05 — Consulter les initiatives d'un député

**Acteur** : lecteur ou front · **Intention** : voir ce que le député a déposé et défendu en séance · **Fréquence** : à chaque ouverture de l'onglet des initiatives

**Scénario nominal :**
1. Le lecteur demande les initiatives d'un député dans la 17e législature, par nature (dossiers, amendements ou explications de vote), page par page. Les initiatives ne sont pas restreintes aux périodes de mandat.
2. Dossiers : ceux dont la source nomme le député parmi les initiateurs, avec le groupe publié à la date de référence et le lien officiel.
3. Amendements : ceux dont il est auteur ou cosignataire, son rôle indiqué, avec le texte visé, le sort publié et le lien officiel. Il porte le groupe du député sur cet amendement : selon son origine (publié, au dépôt, inconnu) s'il en est l'auteur, celui publié pour lui s'il est cosignataire. L'auteur figure à côté avec son propre groupe.
4. Explications de vote : celles qu'il a prononcées en séance, citées mot pour mot, avec la séance, le scrutin ou le texte concerné, le groupe et sa base (scrutin, appartenance, indéterminé), et le lien vers le compte rendu.
5. Chaque liste va du plus récent au plus ancien (RM-07) et porte les sources officielles (RM-08).

**Variantes :** une nature sans élément renvoie une liste vide, pas une erreur.

**Erreurs :** un député inconnu donne la même réponse qu'en CU-02 (RM-02).

## 5. Règles métier <!-- kit:business-rules -->

### RM-01 — Périmètre : les députés de la 17e législature

- **Énoncé** : une personne figure dans la liste, et a une fiche, des votes, une participation et des initiatives, si et seulement si elle détient au moins un mandat de député de la 17e législature, en cours ou terminé. · **Origine** : README §2 (exhaustivité) et comportement existant de la fiche · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02, CU-03, CU-04, CU-05.
- **Exemple conforme** : PA718674, devenu ministre le 2024-10-21, est listé avec son mandat terminé. **Non conforme** : il disparaît de la liste parce que son mandat est terminé.

### RM-02 — Fiche absente : un message unique

- **Énoncé** : un identifiant vide, invalide, inconnu, ou celui d'une personne hors du périmètre de RM-01 produisent tous la même réponse « fiche absente », sans distinguer le cas. · **Origine** : comportement existant du produit · **Sévérité** : bloquante
- **S'applique à** : CU-02, CU-03, CU-04, CU-05.

### RM-03 — Liste exhaustive, ordre alphabétique stable

- **Énoncé** : la liste contient tous les députés de RM-01, sans sélection ni filtre par défaut. Elle est triée par nom de famille tel que publié, particule comprise (« de Courson » à D), puis prénom, sans tenir compte de la casse ni des accents, et à égalité par identifiant de député, si bien que deux appels sur les mêmes données donnent le même ordre. · **Origine** : README §2, issue #1516 · **Sévérité** : bloquante
- **S'applique à** : CU-01.

### RM-04 — Le groupe d'un vote est celui publié au scrutin

- **Énoncé** : chaque vote porte le groupe sous lequel l'Assemblée range le député dans ce scrutin, jamais son groupe actuel ni un groupe déduit d'une autre date. Si la source ne publie pas ce groupe, le vote porte « groupe non publié », jamais complété par l'appartenance datée. · **Origine** : README §3.2, choix produit (D-01) · **Sévérité** : bloquante
- **S'applique à** : CU-03.
- **Exemple conforme** : un député passé du groupe A au groupe B en 2025 voit ses votes de 2024 affichés avec A. **Non conforme** : ils sont affichés avec B.

### RM-05 — Prendre part : pour, contre ou abstention

- **Énoncé** : X compte les scrutins de Y où le député a voté pour, contre ou s'est abstenu, votes par délégation compris. Un non-votant n'est pas compté dans X mais dans un total à part, avec sa cause publiée. · **Origine** : choix produit (D-02) · **Sévérité** : bloquante
- **S'applique à** : CU-04.

### RM-06 — Dénominateur Y : les scrutins des périodes de mandat

- **Énoncé** : Y compte les scrutins publics de la 17e législature tenus pendant une période de mandat du député. Le jour de prise de fonction compte, de même que les jours suivants jusqu'à la veille de la fin. Le jour de fin ne compte que pour les scrutins où le député figure au décompte nominatif, quelle que soit sa position, non-votant compris. Un mandat en cours s'étend jusqu'au dernier scrutin connu. La règle est rendue avec chaque participation. · **Origine** : issue #1516 (critère d'acceptation), choix produit (D-03) · **Sévérité** : bloquante
- **S'applique à** : CU-04.
- **Exemple conforme** : un mandat du 2024-07-18 au 2024-10-21 compte les scrutins du 18/07 au 20/10, plus ceux du 21/10 où le député figure. Les scrutins tenus pendant ses fonctions au Gouvernement sont exclus.

### RM-07 — Du plus récent au plus ancien

- **Énoncé** : les votes sont triés par date de scrutin décroissante, puis par numéro de scrutin décroissant. Les initiatives sont triées par date décroissante (dépôt, ou séance pour les explications), puis par identifiant publié. · **Origine** : issue #1516 · **Sévérité** : avertissement
- **S'applique à** : CU-03, CU-05.

### RM-08 — Chaque fait porte sa source officielle

- **Énoncé** : chaque député, scrutin, dossier, amendement et explication de vote exposé porte l'adresse de sa page officielle (Assemblée nationale). Les faits du parcours (mandats, appartenances, fonctions, profession) portent celle de la page officielle du député. · **Origine** : README §6 · **Sévérité** : bloquante
- **S'applique à** : transverse.

### RM-09 — Un député sans vote n'est pas une erreur

- **Énoncé** : un député de RM-01 absent de tout décompte nominatif reçoit une liste vide et une participation « 0 sur Y », accompagnées de ses périodes de mandat de la 17e avec leurs dates et causes de fin publiées, jamais une erreur. · **Origine** : issue #1516 (critère d'acceptation) · **Sévérité** : bloquante
- **S'applique à** : CU-03, CU-04.
- **Exemple conforme** : un député nommé au Gouvernement deux jours après sa prise de fonction voit une liste vide, sa période de deux jours et la cause « Nomination comme membre du Gouvernement ».

### RM-10 — Filtre de thème : la lacune est affichée

- **Énoncé** : le filtre de thème ne garde que les votes dont le texte débattu du scrutin porte ce thème. Un scrutin à plusieurs thèmes est gardé pour chacun. La réponse donne le nombre de votes du député dont le scrutin n'a aucun thème et qui satisfont les autres filtres (position). · **Origine** : README §2 (lacune affichée), §5, choix produit (D-04) · **Sévérité** : bloquante
- **S'applique à** : CU-03.

### RM-11 — Appartenances de groupe datées, sans traduction en parti

- **Énoncé** : les appartenances sont exposées avec leurs dates de début et de fin publiées, sous le nom officiel du groupe. Aucune n'est supprimée parce qu'elle est terminée, et aucun parti n'est déduit d'un groupe. · **Origine** : README §3.1, §3.2 · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02.

### RM-12 — Une mise au point ne change pas le vote

- **Énoncé** : la position d'un vote est celle du décompte nominatif publié. Une mise au point est exposée à côté (position revendiquée, indicateur de dysfonctionnement publié, sans date car la source n'en publie pas) et ne modifie ni la position, ni X, ni Y. · **Origine** : comportement existant du produit (détail du scrutin) · **Sévérité** : bloquante
- **S'applique à** : CU-03, CU-04.

### RM-13 — Ni taux, ni rang, ni comparaison

- **Énoncé** : aucune réponse ne contient de pourcentage, de rang, de score, d'indice de loyauté ou de cohésion, de moyenne, ni de comparaison entre députés ou avec un groupe. La participation se limite aux nombres bruts de RM-05 et RM-06. · **Origine** : README §6, issue #1516 · **Sévérité** : bloquante
- **S'applique à** : transverse.

## 6. Données <!-- kit:data -->

| Donnée | Description | Source | Importance |
|---|---|---|---|
| État du mandat | En cours, ou terminé avec la date et la cause de fin publiée, pour le dernier mandat de la 17e | calculé | essentielle |
| Groupe de la liste | Appartenance en cours, ou la dernière avec sa date de fin | calculé | essentielle |
| Groupe publié au scrutin | Groupe du député dans le décompte nominatif | importé (Assemblée) | essentielle |
| X | Scrutins de Y où le député a voté pour, contre ou s'est abstenu | calculé | essentielle |
| Y | Scrutins publics tenus pendant les périodes de mandat de la 17e | calculé | essentielle |
| Non-votants par cause | Nombre de scrutins de Y où le député est non-votant, par cause publiée | calculé | secondaire |
| Règle de participation | Texte public de RM-05 et RM-06 | saisi | essentielle |
| Votes sans thème | Nombre de votes du député dont le scrutin n'a pas de thème, rendu sous filtre de thème | calculé | secondaire |
| Rôle sur un amendement | Auteur ou cosignataire | importé (Assemblée) | essentielle |
| Base du groupe d'une explication | Scrutin, appartenance ou indéterminé | importé | expert |

## 8. Comportements transverses <!-- kit:cross-cutting -->

### Lacune des votes à main levée

Les réponses de votes et de participation signalent que seuls les scrutins publics sont couverts et que les votes à main levée sont absents de la source (README §7).

## 9. Relations <!-- kit:relations -->

| Amont | Aval |
|---|---|
| Référentiel des députés (#1515) : mandats, fonctions, profession | Fiche (CU-02), périmètre (RM-01), périodes de mandat (RM-06) |
| Appartenances de groupe datées (Assemblée) | Liste (CU-01), fiche (CU-02) |
| Scrutins et décomptes nominatifs, mises au point | Votes (CU-03), participation (CU-04) |
| Thématisation des textes débattus | Filtre de thème (RM-10) |
| Dossiers, amendements, comptes rendus de séance | Initiatives (CU-05) |
| Ce lot | Front : fiche et liste (#1517), liens vers les fiches (#1518) |

## 10. Hors périmètre <!-- kit:out-of-scope -->

| Exclusion | Raison |
|---|---|
| Déclarations HATVP | Issue #1519 |
| Photo officielle | Pas de licence de reproduction (décision de #1515) |
| Votes et participation des législatures antérieures | Leurs scrutins ne sont pas ingérés (D-05) |
| Ministres non députés, page « Gouvernement » | Issues #1520, #1521 |
| Taux de participation par député | Règle de neutralité (RM-13) |
| Recherche ou filtres sur la liste | Non demandés : la liste est exhaustive et triée |

## 11. Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|---|---|
| H1 | Une page officielle stable existe pour chaque amendement et pour l'ancre de chaque explication de vote dans le compte rendu | Plan d'implémentation |
| H2 | Les mentions « position revendiquée » des mises au point sont rattachées à un député identifié | Plan d'implémentation |
| H3 | Le « dernier mandat de la 17e » de la liste est celui dont la prise de fonction est la plus récente | Pierre Belin |

## 13. Décisions <!-- kit:decisions -->

### D-01 — Le groupe d'un vote vient du décompte publié

Choix : le groupe d'un vote est celui que l'Assemblée publie dans le décompte du scrutin.
Pourquoi : c'est la source officielle, datée par construction, et sans calcul de notre part.
Écarté : appartenance datée à la date du scrutin (déduction qui peut diverger de la source le jour d'un changement de groupe).
Liens : RM-04

### D-02 — Les non-votants ne comptent pas comme participation

Choix : X = pour + contre + abstention ; les non-votants forment un total à part, par cause.
Pourquoi : « prendre part » au vote, c'est exprimer une position ; la cause d'un non-vote (présidence de séance…) se lit à part.
Écarté : toute position publiée dans X (gonfle X avec les présidences de séance).
Liens : RM-05

### D-03 — Le jour de fin compte si le vote existe

Choix : prise de fonction incluse ; le jour de fin ne compte que pour les scrutins où le député figure au décompte, quelle que soit sa position.
Pourquoi : garantit X ≤ Y sans décider de l'heure de fin du mandat ; figurer au décompte, même non-votant, suffit.
Écarté : bornes incluses (absent à tort l'après-midi du départ) ; fin exclue (un vote du jour sortirait de X).
Liens : RM-06

### D-04 — Le filtre de thème exclut les scrutins sans thème mais les compte

Choix : les scrutins sans thème sont exclus d'un filtre de thème, et leur nombre est rendu.
Pourquoi : un scrutin dont le texte n'est pas thématisé existe ; une lacune silencieuse violerait le §2.
Écarté : valeur de filtre « sans thème » (non demandée, ajoutable plus tard).
Liens : RM-10

### D-05 — Votes et participation sur la seule 17e législature

Choix : votes et participation ne portent que sur les mandats de la 17e législature ; les mandats antérieurs restent sur la fiche.
Pourquoi : seuls les scrutins de la 17e sont ingérés.
Écarté : toutes les législatures (exige d'ingérer les scrutins passés).
Liens : RM-01, RM-06

## 14. Points techniques <!-- kit:technical-points -->
<!-- kit:cols n,point,raised-by -->
| # | Point | Levé par |
|---|---|---|
| T1 | Liste en une seule réponse ou paginée (environ 690 mandats de la 17e) | CU-01 |
| T2 | Les scrutins n'ont pas de colonne d'URL officielle : il faut la construire depuis la législature et le numéro, ou la stocker | RM-08 |
| T3 | Le calcul de Y sur environ 690 députés, à chaque fiche : à la volée ou précalculé | CU-04 |
| T4 | Initiatives : une route par nature ou une route avec paramètre de nature | CU-05 |
| T5 | La fiche existante (`/api/deputes/{uid}`) gagne les appartenances datées sans casser les champs actuels | CU-02 |
| T6 | Tri alphabétique sans accents ni casse : collation de la base ou tri applicatif | RM-03 |
