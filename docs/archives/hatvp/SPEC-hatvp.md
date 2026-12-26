# HATVP — Reprendre les déclarations publiées par la Haute Autorité

> Afficher sur la fiche d'un député et d'un membre du Gouvernement ce que la personne a déclaré à la HATVP, mot pour mot, avec la déclaration en lien. Issue #1519, chantier #76.

## 1. Contexte <!-- kit:context -->

La fiche d'un député annonce aujourd'hui que les déclarations d'intérêts ne sont pas reprises par le site. Elles sont publiques, réutilisables et répondent à une question que le lecteur se pose : quelles activités, quels mandats, quelles participations cette personne a-t-elle déclarés ? Sans reprise, il doit les chercher lui-même sur un autre site.

## 2. Vocabulaire <!-- kit:vocabulary -->

| Terme | Définition |
|---|---|
| Déclaration d'intérêts | Déclaration d'intérêts et d'activités d'un député, ou déclaration d'intérêts d'un membre du Gouvernement |
| Déclaration de patrimoine | Déclaration de situation patrimoniale |
| Déclaration modificative | Nouvelle déclaration déposée en cours de mandat ; elle reprend la déclaration entière (contrôlé le 26/12/2026 sur les 1 188 déclarations publiées des députés) |
| Déclaration publiée | Déclaration que la HATVP indique comme livrée, avec son contenu en ligne |
| Déclaration en attente | Déclaration déposée, que la HATVP n'a pas encore publiée |
| Rubrique | Partie de la déclaration : activités professionnelles, consultant, organes dirigeants, participations financières, conjoint, fonctions bénévoles, mandats électifs, collaborateurs, observations |
| Qualité | L'une de deux valeurs : député, ou membre du Gouvernement ; changer de fonction ministérielle ne change pas de qualité |
| Tiers | Conjoint, partenaire ou concubin, et collaborateurs parlementaires |

## 3. Vue d'ensemble <!-- kit:overview -->

```mermaid
flowchart TD
  L[Liste de la HATVP] --> T{Nature de la déclaration}
  T -->|Patrimoine d'un député| X[Écartée, contenu jamais demandé - RM-01]
  T -->|Patrimoine d'un ministre| G[Lot séparé, après avis juridique - RM-02]
  T -->|Intérêts| R{Personne reconnue ?}
  R -->|Non| N[Non rattachée, listée - RM-04]
  R -->|Oui| D[Dernière déclaration publiée retenue - RM-05]
  D --> M[Noms des collaborateurs masqués - RM-07]
  M --> F[Fiche député ou membre du Gouvernement - CU-02]
  L -->|Déclaration disparue de la liste| S[Retirée du site - RM-06]
```

## 4. Cas d'usage <!-- kit:use-cases -->

### CU-01 — Mettre à jour les déclarations

**Acteur** : tâche d'ingestion · **Intention** : tenir le site égal à ce que la HATVP publie · **Fréquence** : à chaque ingestion

**Scénario nominal :**
1. La liste des déclarations de la HATVP est lue.
2. Les déclarations d'intérêts des députés de la 17e législature et des membres de ses gouvernements sont retenues (RM-01, RM-02).
3. Chaque déclaration est rattachée à une personne connue du site (RM-03, RM-04).
4. Le contenu de chaque déclaration retenue est lu dès qu'elle est nouvelle, puis relu une fois par jour, noms des collaborateurs masqués (RM-06, RM-07).
5. Les déclarations que la HATVP ne publie plus sont retirées (RM-06).

**Erreurs :**
- Liste indisponible, illisible, ou donnant moins de la moitié des députés déclarants de l'ingestion précédente → rien n'est modifié ni retiré ; l'échec est inscrit au journal d'ingestion et les autres sources continuent. Une chute réelle (dissolution) est validée par le mainteneur.
- Contenu d'une déclaration illisible → la version précédente reste affichée si la HATVP la publie encore, sinon elle est retirée (RM-06) et la section dit que la déclaration n'est pas reprise ; nouvel essai à l'ingestion suivante.

### CU-02 — Consulter les déclarations d'une personne

**Acteur** : lecteur · **Intention** : savoir ce que la personne a déclaré · **Fréquence** : à la demande

**Scénario nominal :**
1. Le lecteur ouvre l'onglet « Déclarations » de la fiche d'un député, ou la fiche d'un membre du Gouvernement.
2. La section « Déclaré à la HATVP » donne la nature de la déclaration, sa date de dépôt et son lien (RM-08).
3. Les rubriques sont listées dans l'ordre de la déclaration, fermées ; celles que la personne déclare sans contenu portent « Néant déclaré », celles laissées vides sans cette mention portent « Rubrique laissée vide ».
4. Le lecteur ouvre une rubrique et lit chaque ligne avec les mots de la personne (RM-09), y compris la mention « conservée pendant le mandat ».

**Variantes :**
- Aucune déclaration d'intérêts publiée selon la liste → « Aucune déclaration d'intérêts publiée par la HATVP à ce jour. », sans autre commentaire.
- Aucune déclaration reprise sans que la liste permette de le conclure (personne non rattachée, contenu illisible, source jamais lue) → « Déclarations non reprises par ce site », avec le lien vers l'annuaire de la HATVP.
- Déclaration d'intérêts plus récente en attente → sa date de dépôt est indiquée : « Une déclaration déposée le … n'est pas encore publiée. »
- Membre du Gouvernement → pas de rubrique « Collaborateurs parlementaires » : son formulaire ne la demande pas.
- Personne à la fois députée et membre du Gouvernement → une section par qualité, jamais fusionnées, présentes sur sa fiche de député comme sur sa fiche de membre du Gouvernement.

## 5. Règles métier <!-- kit:business-rules -->

### RM-01 — Aucun patrimoine de député
- **Énoncé** : une déclaration de patrimoine déposée au titre d'un mandat de député n'est ni demandée, ni conservée, ni affichée, même si la liste de la HATVP lui donne un fichier. Sa présence n'est pas signalée. Seules les natures connues comme déclarations d'intérêts sont demandées : toute autre nature est écartée, et un contenu qui se révèle d'une autre nature est rejeté sans être conservé.
- **Origine** : art. LO 135-2, I du code électoral (consultation en préfecture) ; art. 26, III de la loi n° 2013-907 (divulgation punie des peines de l'art. 226-1 du code pénal) · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02

### RM-02 — Patrimoine des ministres après avis juridique
- **Énoncé** : la déclaration de patrimoine déposée au titre d'une fonction gouvernementale est reprise dans un lot séparé, qui n'est mis en ligne qu'après confirmation écrite que sa réutilisation est permise. D'ici là, la page renvoie vers la HATVP.
- **Origine** : art. 5, I (publicité) et IV (réutilisation, qui ne cite que les déclarations d'intérêts) de la loi n° 2013-907 ; choix produit · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02

### RM-03 — Député rattaché par son identifiant officiel
- **Énoncé** : une déclaration de député est rattachée par l'identifiant de l'Assemblée que la HATVP publie avec elle, jamais par le nom. Une déclaration déposée avant le 8 juillet 2024, premier jour des mandats de la 17e législature, est écartée.
- **Origine** : issue #1519 · **Sévérité** : bloquante
- **S'applique à** : CU-01

### RM-04 — Membre du Gouvernement rattaché sans ambiguïté, sinon listé
- **Énoncé** : la HATVP ne publie aucun identifiant pour les membres du Gouvernement. La déclaration est rattachée si une seule personne ayant siégé dans un gouvernement de la législature porte ce prénom et ce nom complets (casse, accents et traits d'union ignorés) et si le dépôt n'est pas antérieur au début réel de sa première fonction dans un gouvernement de la législature, même commencée avant celle-ci. Toute déclaration non rattachée, député ou ministre, est listée dans le compte rendu d'ingestion avec son motif.
- **Origine** : issue #1519 (homonymes) · **Sévérité** : bloquante
- **S'applique à** : CU-01
- **Exemple** : au 26/12/2026, trois députés ont des déclarations sans identifiant ; elles restent non rattachées.

### RM-05 — Dernière déclaration publiée
- **Énoncé** : pour une personne et une qualité, seule la déclaration d'intérêts publiée au dépôt le plus récent est affichée, qu'elle soit initiale ou modificative. À date égale, la modificative l'emporte. Les précédentes ne sont pas conservées.
- **Origine** : issue #1519 · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02

### RM-06 — Retrait suivi
- **Énoncé** : une déclaration que la HATVP ne publie plus disparaît du site à l'ingestion suivante, contenu compris. Ce que la HATVP occulte ou corrige dans une déclaration déjà reprise l'est aussi, dans les 24 heures.
- **Origine** : la HATVP retire les déclarations à la fin du mandat ou des fonctions · **Sévérité** : bloquante
- **S'applique à** : CU-01

### RM-07 — Collaborateurs sans leur nom
- **Énoncé** : le nom d'un collaborateur n'est ni conservé ni affiché ; il est remplacé par « [nom non repris] », y compris là où il figure en entier, dans un ordre ou l'autre, ailleurs dans la déclaration, et là où un autre champ de sa ligne en répète une partie. Ses autres activités et celles du conjoint sont reprises. La rubrique annonce ce masquage et renvoie à la déclaration.
- **Origine** : choix produit ; réutilisation soumise au RGPD · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02

### RM-08 — Source sur chaque bloc
- **Énoncé** : chaque rubrique affichée porte « Déclaré à la HATVP le [date de dépôt] » et le lien vers la déclaration. La section cite la HATVP et la Licence Ouverte.
- **Origine** : issue #1519 ; charte §6 ; Licence Ouverte · **Sévérité** : bloquante
- **S'applique à** : CU-02

### RM-09 — Texte tel que déclaré
- **Énoncé** : textes, montants, années et mentions brut ou net sont reproduits sans correction, résumé, total ni conversion. Ce que la HATVP a occulté est affiché « Donnée non publiée par la HATVP ». Aucun modèle de langage n'intervient.
- **Origine** : charte §6 et §8 · **Sévérité** : bloquante
- **S'applique à** : CU-01, CU-02
- **Exemple** : « fondateur trésorier de l'association » ✅ ; « 3 mandats, 42 000 € au total » ❌

### RM-10 — Aucun agrégat
- **Énoncé** : aucun nombre de déclarations, d'intérêts ou de montants n'est calculé, comparé, trié ni mentionné hors de la fiche de la personne. Une absence ou un retard de publication n'est jamais qualifié.
- **Origine** : charte §6 · **Sévérité** : bloquante
- **S'applique à** : transverse

## 6. Données <!-- kit:data -->

| Donnée | Description | Source | Importance |
|---|---|---|---|
| Identité du déclarant | Identifiant de l'Assemblée ; à défaut prénom et nom | importée | essentielle |
| Qualité | Député, ou fonction gouvernementale telle que publiée | importée | essentielle |
| Nature et dates | Initiale ou modificative ; dépôt, publication | importée | essentielle |
| Lien | Page de la personne et document sur le site de la HATVP | importée | essentielle |
| Rubriques | Lignes déclarées, ou néant | importée | essentielle |

Ne sont jamais conservés, même publiés : date de naissance, coordonnées, régime matrimonial, photo.

## 8. Comportements transverses <!-- kit:cross-cutting -->

### Mentions existantes
La phrase « Les déclarations d'intérêts de la HATVP ne sont pas reprises par ce site. » quitte la fiche député. À sa place : le patrimoine des députés n'est consultable qu'en préfecture. La charte §10 reçoit la HATVP comme source.

### Journal d'ingestion
La HATVP devient la cinquième source suivie par le journal et par l'affichage de fraîcheur, aujourd'hui limités à quatre (`todo/fraicheur`, RM-F2 à modifier).

## 9. Relations <!-- kit:relations -->

| Amont | Aval |
|---|---|
| Référentiel des députés (#1515) : identifiant et fiche | Fiche député |
| Composition des gouvernements (#1520) : personnes et dates de nomination | Page Gouvernement, fiche d'un membre |

## 10. Hors périmètre <!-- kit:out-of-scope -->

| Exclusion | Raison |
|---|---|
| Sénateurs, députés européens, élus locaux, candidats 2027 | Le site ne leur donne pas de fiche ; un candidat qui est député a la sienne |
| Appréciations de la HATVP | Jugement d'une autorité, à traiter à part |
| Historique et comparaison des déclarations | Reste consultable à la HATVP |
| Recherche dans les déclarations | Mènerait à des listes par intérêt (RM-10) |

## 11. Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|---|---|
| H1 | Les textes de loi lus dans le recueil de la HATVP d'octobre 2024 n'ont pas changé depuis | Relecture sur Légifrance |

## 13. Décisions <!-- kit:decisions -->

### D-01 — Les déclarations d'intérêts sont réutilisables
Choix : reprise sous Licence Ouverte, avec source et date de dépôt.
Pourquoi : l'art. LO 135-2, IV du code électoral et l'art. 5, IV de la loi n° 2013-907 permettent la réutilisation (code des relations entre le public et l'administration, L. 321-1 à L. 322-2) ; la page open data de la HATVP y ajoute la Licence Ouverte.
Écarté : appliquer l'interdiction d'usage commercial des mentions légales de la HATVP (elle vise son site, pas ses fichiers ouverts ; le site n'est de toute façon pas commercial).
Liens : RM-08, RM-09

### D-02 — Les tiers sans leur nom
Choix : activités des collaborateurs et du conjoint reprises, noms des collaborateurs masqués.
Pourquoi : la rubrique renseigne sur l'élu ; le nom rendrait des personnes privées trouvables par les moteurs de recherche.
Écarté : tout reprendre (issue #1519) ; ne rien reprendre des tiers.
Liens : RM-07

### D-03 — Le patrimoine des ministres dans un lot à part
Choix : le reprendre, après avis juridique.
Pourquoi : il est publié en ligne, mais la loi ne cite que les déclarations d'intérêts parmi les informations réutilisables.
Écarté : l'exclure ; le reprendre dès le premier lot.
Liens : RM-02

### D-04 — Un onglet à part, rubriques fermées
Choix : quatrième onglet « Déclarations » sur la fiche député, toutes les rubriques fermées à l'ouverture (maquettes : canevas, page « Députés (projet) »).
Pourquoi : une source par onglet, un lien direct, et une page courte même pour une déclaration longue.
Écarté : section à la fin de Parcours ; onglet avec toutes les rubriques ouvertes.
Liens : CU-02

## 14. Points techniques <!-- kit:technical-points -->

| # | Point | Soulevé par |
|---|---|---|
| T1 | Lire les déclarations une à une plutôt que le fichier fusionné (86 Mo), qui peut contenir des patrimoines | RM-01 |
| T2 | Débit de quelque 580 lectures de contenu par jour (mesuré : 1 188 en 10 s, six à la fois) | CU-01 |
| T3 | L'indicateur « modificative » du contenu contredit la nature donnée par la liste dans 201 cas sur 1 188 ; lequel fait foi | RM-05 |
