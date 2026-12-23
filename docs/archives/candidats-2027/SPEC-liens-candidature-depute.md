# CANDIDATS — Relier une candidature 2027 à la fiche député par une source officielle

> Relier une candidature à l'élection présidentielle 2027 à sa fiche de député de la 17e législature lorsqu'une source vérifiée l'établit, et rendre ce lien consultable sur la page de la candidature. Aucun rapprochement par le nom n'est fait.

## 1. Contexte <!-- kit:context -->

Les pages de candidature affichent aujourd'hui la déclaration, les organisations ou soutiens, les extraits de programme et les groupes parlementaires explicitement associés, mais rien ne mène à la fiche d'un candidat qui siège ou a siégé à l'Assemblée. Le lecteur qui veut vérifier son parcours doit chercher lui-même. À l'inverse, un rapprochement informel exposerait le site à confondre deux personnes homonymes ou à présenter comme établi un lien qu'aucune source ne porte (README §3.3).

## 2. Vocabulaire <!-- kit:vocabulary -->

| Terme | Définition |
|---|---|
| Candidature 2027 | Personne déclarée à l'élection présidentielle de 2027, enregistrée avec sa déclaration primaire |
| Fiche député | Parcours d'un acteur ayant au moins un mandat de député de la 17e législature dans le référentiel des députés, même mandat terminé |
| Identifiant AN | Identifiant officiel de l'acteur au référentiel de l'Assemblée nationale |
| Source du lien | Publication officielle ou primaire vérifiée qui établit que la personne de la candidature est ce député, avec son adresse et son libellé |

## 3. Vue d'ensemble <!-- kit:overview -->

```mermaid
flowchart TD
    S[Source vérifiée reliant une candidature à un député] --> L{Le député a-t-il une fiche 17e ?}
    L -- non --> N[Aucun lien sur la candidature]
    L -- oui --> R[Lien sourcé enregistré CU-01]
    R --> P[Visiteur consulte la candidature CU-02]
    P --> A{Source présente et fiche toujours existante ?}
    A -- non --> N
    A -- oui --> D[Lien vers la fiche député et source consultable]
```

## 4. Cas d'usage <!-- kit:use-cases -->

### CU-01 — Enregistrer le lien sourcé d'une candidature à son député
**Acteur** : éditeur du site · **Intention** : porter le lien entre une candidature déclarée et la fiche du député correspondant, sans aucun rapprochement automatique · **Fréquence** : à chaque nouvelle candidature déclarée ou mise à jour du référentiel

**Scénario nominal :**
1. Éditeur examine les candidatures déclarées et les députés ayant une fiche de la 17e législature.
2. Pour une candidature dont la personne est députée de la 17e législature, éditeur vérifie une source publique qui relie explicitement cette candidature à l'identifiant AN du député.
3. Éditeur enregistre l'identifiant AN, l'adresse de la source et son libellé sur la candidature.
4. Système rend le lien disponible sur la candidature (CU-02).

**Variantes :** candidature sans source vérifiée → aucun lien enregistré ; source dont la personne correspond à un acteur sans mandat de 17e → aucun lien.
**Erreurs :** identifiant AN inconnu du référentiel ou sans fiche de député de la 17e → le lien est refusé à l'enregistrement ; aucune fiche n'est créée et la candidature reste consultable sans lien.

### CU-02 — Consulter une candidature reliée à une fiche député
**Acteur** : visiteur · **Intention** : accéder à la fiche du député candidat et vérifier sur quelle source repose le rapprochement · **Fréquence** : chaque consultation d'une candidature reliée

**Scénario nominal :**
1. Visiteur consulte la liste ou la comparaison des candidatures 2027.
2. La candidature porte un lien sourcé vers un identifiant AN ayant une fiche de député de la 17e législature.
3. Système affiche un lien vers la fiche du député et la source du rapprochement, consultable par le visiteur.

**Variantes :** candidature sans lien enregistré → aucun lien ; identifiant AN sans fiche de député de la 17e → aucun lien (un tel lien est refusé à l'enregistrement, CU-01, et n'est pas affiché s'il subsistait).
**Erreurs :** référentiel des députés indisponible → le reste de la candidature s'affiche, aucun lien n'est présenté comme établi.

## 5. Règles métier <!-- kit:business-rules -->

### RM-01 — Aucun rapprochement par le nom
- **Énoncé** : une candidature n'est reliée à une fiche député que par l'identifiant AN porté par une source ; aucun rapprochement n'est fait par homonymie, proximité de nom, de parti ou de circonscription. · **Origine** : README §3.3, ACTEURS RM-04 · **Sévérité** : bloquant
- **Applies to** : CU-01, CU-02
- **Non conforme** : deux personnes nommées « Jean Dupont », dont seule l'une siège, affichent le même lien.

### RM-02 — Lien seulement par source vérifiée
- **Énoncé** : un lien candidature → député n'existe que si une source publique vérifiée, portant une adresse `https://` et un libellé non vides, relie explicitement la personne de la candidature à l'identifiant AN ; sans source, la candidature n'a aucun lien et la source est consultable sur la page. · **Origine** : README §6 et §8.2 (traçabilité et sources primaires), choix produit · **Sévérité** : bloquant
- **Applies to** : CU-01, CU-02
- **Non conforme** : un lien affiché sans source ou avec un simple libellé interne « rapprochement manuel ».

### RM-03 — Destinataire : une fiche de député de la 17e législature
- **Énoncé** : seul un identifiant AN ayant une fiche de député, c'est-à-dire au moins un mandat de député de la 17e législature même terminé, peut recevoir un lien ; un acteur inconnu ou sans mandat de 17e est traité comme sans fiche, le lien est refusé à l'enregistrement et, en défense, n'est jamais affiché. Le lien vers la fiche est rendu dès que celle-ci existe, même sans page officielle renseignée pour l'acteur. · **Origine** : DEPUTES RM-01, choix produit · **Sévérité** : bloquant
- **Applies to** : CU-01, CU-02
- **Non conforme** : un sénateur ou un ancien député de la 16e législature seulement donne lieu à un lien ; ou une fiche existante perd son lien parce que la page officielle est absente.

### RM-04 — Périmètre des candidatures reliées
- **Énoncé** : seules les candidatures dont la personne est députée de la 17e législature dans le référentiel sont reliées, chacune après vérification individuelle de sa source ; une candidature sans lien vérifié reste affichée sans lien. · **Origine** : choix produit · **Sévérité** : bloquant
- **Applies to** : CU-01

### RM-05 — Le lien ne conclut aucun alignement
- **Énoncé** : le lien vers la fiche du député ne présente jamais les votes de ce député comme la position de la candidature et ne modifie pas les groupes parlementaires associés à la candidature ; la limite du §3.3 reste affichée sur la page. · **Origine** : README §3.3 (comportement produit existant) · **Sévérité** : bloquant
- **Applies to** : CU-02
- **Non conforme** : la page de la candidature affiche « a voté pour » à côté du lien vers la fiche.

### RM-06 — Les trois données du lien vont ensemble
- **Énoncé** : une candidature porte au plus un lien, porté par l'identifiant AN, l'adresse de sa source et son libellé ensemble ou aucun ; retirer la source retire le lien, sans toucher au reste de la candidature. · **Origine** : choix produit (cohérence des liens sourcés) · **Sévérité** : bloquant
- **Applies to** : CU-01, CU-02

## 6. Données <!-- kit:data -->

| Donnée | Description | Source | Importance |
|---|---|---|---|
| Identifiant AN du député | Identifiant officiel de l'acteur au référentiel de l'Assemblée nationale | Importée (référentiel) puis saisie vérifiée | Essentiel |
| Source du lien | Adresse `https://` et libellé de la publication qui relie la candidature au député | Saisie | Essentiel |
| Fiche député existante | Au moins un mandat de député de la 17e législature, même terminé | Importée (référentiel) | Essentiel |

## 8. Comportements transverses <!-- kit:cross-cutting -->

### Absence de lien
Une candidature sans lien sourcé ou dont la fiche député n'existe plus s'affiche exactement comme aujourd'hui, sans emplacement vide ni mention d'un rapprochement impossible. Le lien est un ajout facultatif, jamais un état requis de la candidature.

## 9. Relations <!-- kit:relations -->

| Upstream | Downstream |
|---|---|
| Référentiel des députés (mandats de la 17e législature) | Fiche député et existence du lien |
| Registre des candidatures 2027 | Page de candidature et comparaison |
| Sources vérifiées du rapprochement | Lien cliquable et source consultable |

## 10. Hors périmètre <!-- kit:out-of-scope -->

| Exclusion | Reason |
|---|---|
| Appariement automatique par nom ou similarité | Interdit par README §3.3 et ACTEURS RM-04 |
| Sénateurs, ministres, anciens députés sans mandat de 17e | Hors périmètre de la fiche député (DEPUTES RM-01) |
| Affichage des votes du député sur la page de candidature | Le lien ne conclut pas de position (README §3.1–§3.3) |
| Mise à jour automatique du lien depuis la source | Le lien est vérifié individuellement (CU-01) |
| Création d'une fiche pour un identifiant absent du référentiel | Le référentiel fait foi |

## 11. Hypothèses <!-- kit:assumptions -->

| # | Assumption | To be validated by |
|---|---|---|
| H1 | La source peut être une publication officielle ou primaire de l'Assemblée nationale ou de la personne elle-même ; l'éditeur juge de son caractère probant | Éditeur du site |
| H2 | Le lien est enregistré par le registre des candidatures, sans nouvelle relation entre candidature et acteur | Éditeur du site |

## 13. Décisions <!-- kit:decisions -->

### D-01 — Relier seulement les députés de la 17e, source vérifiée candidature par candidature
Choix : seules les candidatures dont la personne est députée de la 17e législature sont reliées, chacune avec une adresse et un libellé de source vérifiés individuellement.
Pourquoi : le référentiel des fiches s'arrête aux députés de la 17e et une source vérifiée par candidature évite tout appariement silencieux.
Rejeté : schéma seul sans aucun lien (aucun lien visible à la livraison) ; toutes les personnes connues comme députées actuelles ou passées (périmètre plus large et risque de liens vers d'anciens députés).
Liens : RM-03, RM-04, CU-01

### D-02 — « Connu du référentiel » signifie ayant une fiche député
Choix : le lien n'est affiché que si l'identifiant AN a une fiche de député de la 17e législature, même critère que la fiche député.
Pourquoi : un acteur existant sans mandat de 17e n'a pas de fiche et mènerait à une page inexistante.
Rejeté : existence dans le répertoire des acteurs quel que soit le rôle (liens vers des fiches inexistantes) ; présence d'un lien vers la page officielle du député (critère implicite).
Liens : RM-03, CU-02

### D-03 — Le lien est porté par la candidature
Choix : une candidature porte au plus un lien, composé de l'identifiant AN, de l'adresse et du libellé de sa source, ensemble ou aucun.
Pourquoi : un seul député correspond à une personne et les trois données n'ont de sens qu'ensemble.
Rejeté : table dédiée de liens candidature → acteur (plus lourde sans besoin) ; réutilisation d'une table existante (aucune ne porte de lien candidature → acteur).
Liens : RM-02, RM-06, CU-01

## 14. Points techniques <!-- kit:technical-points -->

| # | Point | Raised by |
|---|---|---|
| T1 | Migration ajoutant l'identifiant AN et la source sur la candidature, avec contrainte des trois ensemble ou aucun, et mise à jour du registre des candidatures alimenté par le script de seed | CU-01, RM-06, D-03 |
| T2 | Exposition des données du lien dans la réponse candidatures et résolution de l'existence de la fiche député côté serveur | CU-02, RM-03 |
| T3 | Réemploi du composant de lien vers une fiche député sur la page de candidature et affichage de la source | CU-02, RM-02 |
