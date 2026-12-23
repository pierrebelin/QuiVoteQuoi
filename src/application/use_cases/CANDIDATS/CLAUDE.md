# CANDIDATS

Relie une candidature présidentielle 2027 à la fiche d'un député de la 17e législature par une source vérifiée, portée sur la candidature et enregistrée par le script de seed.

## Règles métier <!-- kit:rules -->

<!-- kit:cols id,rule,outcome -->
| ID | Règle | Exception / Résultat |
|----|-------|----------------------|
| RM-02 | Un lien n'existe que par une source publique vérifiée, d'adresse `https://` et de libellé non blanc ; une source absente, non `https://` ou sans libellé est refusée à l'enregistrement et à la relecture | `DeputyLinkError::InvalidSourceUrl`, `DeputyLinkError::EmptySourceLabel`, `CHECK 23514` |
| RM-03 | Seul un identifiant AN ayant au moins un mandat de député de la 17e législature, même terminé, peut recevoir un lien ; un acteur inconnu ou sans mandat de 17e est refusé | Déclencheur `P0001` |
| RM-04 | Chaque candidature reliée l'est par une source vérifiée individuellement ; une candidature sans lien vérifié reste consultable sans lien | `deputy_link` absent (`None`) |
| RM-06 | L'identifiant AN, l'adresse de la source et son libellé vont ensemble ou aucun ; retirer la source retire le lien | `Option<DeputyLink>`, `CHECK 23514` |

## Flux <!-- kit:flow -->

Seed `scripts/seed-candidates-2027.mjs` → `INSERT`/`UPDATE presidential_candidates` (CHECK des trois colonnes et déclencheur RM-03) → `PgCandidateRepository::list_candidates` → `CandidateRecord.deputy_link` (`Option<DeputyLink>`)

## Événements émis <!-- kit:events -->

Aucun — le registre est un état de lecture semé, sans événement de domaine.
