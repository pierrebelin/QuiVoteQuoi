# Budget de l'État voté (LFI)

Un exercice = trois fichiers, versionnés tels quels :

- `lfi-<année>-credits-ae-cp.xls` : « Crédits AE et CP votés », budget.gouv.fr
  (Documentation › Exercice <année> › Loi de finances initiale). Crédits de
  paiement par mission, programme, action et catégorie. L'import garde les
  actions et leur nature de dépense (catégorie, dont le premier chiffre est le
  titre de la LOLF, art. 5) ; il refuse un titre contraire à la catégorie et des
  actions dont la somme diffère des CP de leur programme.
- `lfi-<année>-nomenclature-destination.xls` : « Nomenclature par
  destination », même page. Seule source des programmes dotés de 0 €, que le
  fichier des crédits omet (README §2 : tous les programmes sont montrés).
- `lfi-<année>.json` : le manifeste. Loi (numéro, date, article des crédits,
  procédure d'adoption, lien Légifrance), URL et dates des deux fichiers, leurs
  empreintes SHA-256, et les attendus tirés de la loi : total des crédits de
  paiement du budget général (article de crédits, état B), nombre de missions
  et de programmes (état B), comptes hors budget retenus et leur total (état D).

Les attendus se recopient depuis le texte de la loi, jamais depuis les fichiers
eux-mêmes, ni d'une maquette, ni d'un LLM (README §8) : un fichier faux de la
même façon que ses propres totaux passerait sinon tous les contrôles.

budget.gouv.fr refuse les téléchargements automatisés : les fichiers se
récupèrent depuis un navigateur. `shasum -a 256 <fichier>` donne l'empreinte.

## Ajouter un exercice

1. Télécharger les deux fichiers de la LFI, les nommer comme ci-dessus.
2. Écrire `lfi-<année>.json` sur le modèle de `lfi-2026.json`.
3. `cargo run --bin import-budget -- data/budget/lfi-<année>.json --dry-run`.
   Une mission nouvelle, sans sujet, est refusée : la rattacher dans
   `MISSION_FAMILIES` (`src/domain/budget.rs`) après décision.
   Un nombre de programmes supérieur à l'état B vient en général d'un programme
   clos que la nomenclature (référentiel Chorus) garde à 0 € : vérifier qu'il
   manque bien à l'état B, puis le lister dans `nomenclature.absent_from_law`
   (369 en 2025). Un programme ainsi écarté qui porterait des crédits fait
   échouer l'import.
4. En production, après le déploiement qui apporte les fichiers (les migrations
   tournent au démarrage du service), sur le VPS :

   ```bash
   ./target/release/import-budget data/budget/lfi-<année>.json --dry-run
   ./target/release/import-budget data/budget/lfi-<année>.json
   ```

   Tout contrôle en échec arrête l'import avant la moindre écriture ; le
   rejouer remplace l'exercice à l'identique.

## Flux de la page budget

Le graphique s’appuie sur la loi de finances initiale (LFI) de 2025 ou 2026.
Il décrit des prévisions et des autorisations de l’État. Les comptes nationaux,
les budgets propres des collectivités, ceux de la Sécurité sociale et les
paiements effectivement exécutés ont un autre périmètre.

### Sources et reproductibilité

Les deux classeurs ci-dessus fournissent la nomenclature et les crédits de
paiement (CP), jusqu’au croisement programme, action, sous-action et catégorie.
Les données sont réutilisées sous Licence Ouverte 2.0. Les annexes des lois de
finances, publiées par la DILA sur Légifrance, fournissent le reste.

| Exercice | Texte officiel | Équilibre | Annexe LEGI |
| --- | --- | --- | --- |
| 2025 | [Loi n° 2025-127](https://www.legifrance.gouv.fr/jorf/id/JORFTEXT000051168007) | art. 138 | [LEGIARTI000051173291](https://raw.githubusercontent.com/lexifina/france-law/b0b5d8b7d4d27263019f37ce81775f3c1cd8c640/textes/loi/2025/loi-2025-127/LEGIARTI000051173291.md) |
| 2026 | [Loi n° 2026-103](https://www.legifrance.gouv.fr/jorf/id/JORFTEXT000053508155) | art. 147 | [LEGIARTI000053511458](https://raw.githubusercontent.com/lexifina/france-law/b0b5d8b7d4d27263019f37ce81775f3c1cd8c640/textes/loi/2026/loi-2026-103/LEGIARTI000053511458.md) |

`scripts/budget-flows.py` lit une copie des annexes LEGI dans
`lexifina/france-law` à une révision fixe. Il vérifie le SHA-256 de chaque
annexe et de chaque classeur, rapproche les sous-totaux de l’état A, les CP des
états B à D (mission, programme et personnel), les plafonds de l’état E et les
fonds de concours de l’état F. La nomenclature 2025 conserve le
programme 834 sans crédits. Il est absent de l’état D pour cette année, puis
revient à zéro en 2026. La génération reproduit cette différence.
Les soldes des articles d’équilibre sont publiés au million d’euros près.
Les autres montants sont en euros entiers. Une case vide vaut `null`.
Un zéro publié reste un zéro.

La génération ponctuelle requiert Python 3.10 ou plus et `xlrd`. Ces outils ne
sont utilisés ni au démarrage ni à la compilation du site. Ces commandes
régénèrent les données depuis la racine du dépôt et vérifient les calculs
avec Node 22.6 ou plus récent.

```bash
python3 scripts/budget-flows.py 2025 > frontend/src/data/budget/2025.json
python3 scripts/budget-flows.py 2026 > frontend/src/data/budget/2026.json
node --experimental-strip-types --test frontend/tests/budget-flow.test.mjs
```

Le navigateur charge uniquement le JSON de l’année choisie. Il compare le
numéro de loi, l’exercice, le total brut et les CP de chaque programme du
budget général à l’API. Il vérifie aussi le solde de l’article d’équilibre.
La vue brute reste disponible si les données supplémentaires manquent ou divergent.
Pour un nouvel exercice, ajouter la référence et l’empreinte de l’annexe, les
soldes et les contrôles correspondants, puis déclarer le JSON dans `BudgetFlows.tsx`.

### Conventions comptables

- Les recettes fiscales de l’état A sont nettes des remboursements d’impôts
  d’État. L’article d’équilibre retranche aussi le programme 200 des CP bruts.
  Le programme 201, impôts locaux, reste dans les dépenses nettes.
- Les prélèvements sur recettes (PSR) pour les collectivités et l’Union européenne
  apparaissent à droite. Les recettes à gauche sont donc prises avant PSR.
  Les recettes fiscales nettes, les recettes non fiscales et le déficit du
  budget général financent ensemble les CP nets et les PSR.
- Le programme 200, les fonds de concours et attributions de produits, les
  budgets annexes et les comptes spéciaux à crédits de paiement ont des vues
  distinctes. Les transferts internes empêchent d’additionner les périmètres.
  Les découverts de l’état E sont des plafonds. Le tableau d’équilibre donne
  les soldes du commerce et des opérations monétaires.
- Les rubriques fiscales 14 et 17 en 2025 présentent respectivement +1 € et
  −1 € d’écart entre le montant de la rubrique et la somme de ses lignes.
  La somme des rubriques dépasse de 1 € le total fiscal. Le total officiel
  prévaut au premier niveau, les valeurs détaillées sont conservées.
- La simulation compose 1 000 € d’impôts nets selon les poids de l’état A,
  puis répartit indépendamment 1 000 € au prorata des CP nets et des PSR.
  La méthode des plus forts restes répartit les centimes à chaque niveau.
  Les rubans croisés réutilisent les sommes arrondies de leurs lignes.
  Changer d’axe peut déplacer quelques centimes. Aucun lien
  entre un impôt particulier et une dépense n’est déduit de ces proportions.
