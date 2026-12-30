# CONDAMNATIONS-PLAN — Registre des condamnations définitives, premier lot

> Plan dérivé de `todo/condamnations/SPEC-condamnations.md`.
> Fiches de lot : `CONDAMNATIONS-PLAN-F1.md` à `CONDAMNATIONS-PLAN-F4.md`.

## 0. Résumé <!-- kit:summary -->

**Avancement** : `4 / 4` (`100 %`)

### Batch execution

| Batch | Intent | RM/CU | Depends on | Repo | Execution | Reason |
|-------|--------|-------|------------|------|-----------|--------|
| F1 | Saisir, modifier et abandonner un brouillon, réservé au mainteneur | RM-02, RM-03, RM-04, RM-05, RM-06, RM-09, RM-10, RM-11, RM-13 / CU-01 | — | . | sequential | fondation : agrégat, tables, port, écran d'administration |
| F2 | Publier une entrée relue et retirer une entrée publiée | RM-01, RM-02, RM-04, RM-09, RM-11, RM-12 / CU-02, CU-04 | F1 | . | sequential | même agrégat, même dépôt, mêmes routes |
| F3 | Corriger et revérifier les entrées publiées | RM-04, RM-06, RM-08, RM-09, RM-11, RM-12, RM-13 / CU-02, CU-03 | F2 | . | sequential | étend la publication et la liste d'administration de F1-F2 |
| F4 | Afficher les condamnations sur les fiches et publier la méthode | RM-04, RM-05, RM-07, RM-08, RM-10, RM-12 / CU-05, CU-06 | F3 | . | sequential | ouvre la lecture publique une fois retrait et correction en place |

### Batch F1 — Saisie — ✅ DONE (2026-12-30)
- [x] 1. Une condamnation complète et sourcée est enregistrée en brouillon, toute saisie incomplète est refusée avec le champ en cause
- [x] 2. Une saisie qui ressemble à une entrée existante attend la confirmation du mainteneur
- [x] 3. Un brouillon se modifie ou s'abandonne sans laisser de trace
- [x] 4. Les brouillons ne sont lus et écrits que par le mainteneur authentifié

### Batch F2 — Publication et retrait — ✅ DONE (2026-12-30)
- [x] 1. Un brouillon n'est publié qu'après trois confirmations séparées de la version relue
- [x] 2. Une entrée retirée disparaît entièrement, seule reste une trace anonyme
- [x] 3. Le mainteneur publie et retire depuis l'écran d'administration

### Batch F3 — Correction et revérification — ✅ DONE (2026-12-30)
- [x] 1. Une correction ne remplace l'entrée publiée qu'à sa propre publication, et ne laisse que sa date
- [x] 2. Une vérification ou un changement de date de rappel met l'entrée à jour sans trace
- [x] 3. L'administration liste les entrées à revérifier, à contrôler pour réhabilitation et sans fiche

### Batch F4 — Consultation — ✅ DONE (2026-12-30)
- [x] 1. Chaque fiche d'une personne montre toutes ses condamnations publiées, ou dit que le registre est indisponible
- [x] 2. La page de méthode explique le registre et donne l'adresse de signalement

## 1. Périmètre <!-- kit:scope -->

- **Spec** : `todo/condamnations/SPEC-condamnations.md`
- **Contexte** : registre des condamnations (nouveau) ; lit le référentiel des acteurs, la composition du Gouvernement et les candidatures 2027 sans les modifier
- **Couches** : domaine / application / infrastructure (persistance) / API / front
- **Réutilisation** : `ActorUid` (député et membre du Gouvernement partagent le même identifiant), `CandidateId` ; lien candidature-député `presidential_candidates.deputy_uid` ; garde `require_admin_token` ; `adminFetch` et `AdminTokenField` ; `paris_today` (ADR-006) ; listes publiques `/api/deputes`, `/api/gouvernement`, `/api/candidats-2027` pour choisir la personne, sans nouvelle route de recherche ; route et bloc des déclarations HATVP comme modèles
- **Hors périmètre** : tout le §10 de la spec ; affichage des traces, enregistrées seulement
- **Hypothèses** : la base de production n'est pas sauvegardée (réponse de l'utilisateur, 29/12/2026), la règle à suivre si cela change est dans ADR-016 ; `todo/SPEC-DEPLOIEMENT.md` dit le contraire et sera corrigé en F2 ; H1 à H3 de la spec reprises, non bloquantes
- **Règles non applicables** <!-- kit:na-rules --> : DDD-07: N/A — aucune persistance par événement dans ce dépôt, le dépôt écrit l'état de l'agrégat

## 2. Traçabilité <!-- kit:traceability -->

<!-- kit:cols item,owner,batch -->
| RM/CU | Code owner(s) | Batch |
|-------|---------------|-------|
| RM-01 — condamnation pénale définitive | `Conviction::publish` + `Review.definitive` | F2 |
| RM-02 — source officielle nommant la personne | `OfficialSource`, `SourceKind` ; `Review.sources_name_person` | F1, F2 |
| RM-03 — déchéance comme source | `ConvictionRecord::new` : tous les champs exigés, sources multiples ; aide du formulaire | F1 |
| RM-04 — rattachement vérifié | `ConvictedPerson`, `WikidataId` ; `Review.right_person` ; `published_for` | F1, F2, F3, F4 |
| RM-05 — contenu d'une entrée | `ConvictionRecord` ; `PublicConvictionDto` | F1, F4 |
| RM-06 — une condamnation, une entrée | `Conviction::is_same_ruling_as` ; `DraftOutcome::PossibleDuplicate` | F1, F3 |
| RM-07 — exhaustivité et lacune affichée | `GetPersonConvictions` sans plafond ; `Convictions.tsx` ; `ConvictionMethodPage.tsx` | F4 |
| RM-08 — vérification hebdomadaire | `Conviction::verification_due` ; date affichée sur la fiche | F3, F4 |
| RM-09 — effacement | `erase_draft` ; `withdraw` ; `publish_correction` | F1, F2, F3 |
| RM-10 — rien de nominatif dans le dépôt | données fictives ; messages sans valeur saisie ; `/api/contact` | F1, F4 |
| RM-11 — administration réservée | routes `/api/admin/condamnations*` sous `require_admin_token` | F1, F2, F3 |
| RM-12 — motifs de retrait | `WithdrawalReason` ; `ReviewNeed.without_fiche` ; `published_for` | F2, F3, F4 |
| RM-13 — rappel de réhabilitation | `Conviction::draft` ; `Conviction::schedule_reminder` ; `Conviction::reminder_due` | F1, F3 |
| CU-01 — saisir | `DraftConviction`, `ReviseConvictionDraft`, `AbandonConvictionDraft` → `/api/admin/condamnations` | F1 |
| CU-02 — relire et publier | `PublishConviction`, `CorrectConviction` | F2, F3 |
| CU-03 — revérifier | `ListConvictions`, `VerifyConviction`, `ScheduleConvictionReminder` | F3 |
| CU-04 — retirer | `WithdrawConviction` | F2 |
| CU-05 — consulter | `GetPersonConvictions` → deux routes publiques → `Convictions.tsx` | F4 |
| CU-06 — lire la méthode | `ConvictionMethodPage.tsx`, `GET /api/contact` | F4 |
| T1 — survie aux réécritures des référentiels | ADR-015 — registre sans clé étrangère vers les fiches | F1 |
| T2 — effacement, sauvegardes et journaux | ADR-016 — effacement réel, trace sans lien | F2 |
| T3 — caches après retrait | Réponses du registre jamais mises en cache | F1, F4 |
| T4 — adresse de contact | Adresse lue dans `CONTACT_EMAIL`, servie par l'API | F4 |
| T5 — données fictives | Données de test fictives | F1 |

## 3. Conception DDD et architecture <!-- kit:ddd-design -->

| RM/CU | Owning aggregate | Invariant / code consequence | Consistency | Batch |
|-------|------------------|------------------------------|-------------|-------|
| RM-02 à RM-06, RM-13 / CU-01 | `Conviction` | un brouillon est toujours complet : aucun état partiel à traiter à la publication | synchrone, 1 agrégat | F1 |
| RM-01, RM-04, RM-12 / CU-02, CU-04 | `Conviction` | publier exige trois confirmations et la révision relue | synchrone, 1 agrégat et sa trace dans une transaction | F2 |
| RM-08, RM-09, RM-13 / CU-02, CU-03 | `Conviction` | la version publiée et la correction coexistent, la seconde ne modifie jamais la première avant publication | synchrone, 1 agrégat et sa trace dans une transaction | F3 |
| RM-07, RM-12 / CU-05 | `Conviction` (lecture) | seules les versions publiées d'une personne ayant une fiche sortent | lecture seule | F4 |

## 4. Éléments transverses <!-- kit:cross-cutting -->

- **Câblage** : un champ `conviction_repository` dans `AppState` (F1), donc `src/main.rs` et les huit tests de route existants | **Routes** : administration dans `write_routes`, lectures de F4 dans `read_routes` | **Bornes** (APP-05) : taille du corps, défaut d'Axum ; aucun plafond de lecture, l'exhaustivité (§2) l'interdit et le registre reste petit
- **Migration** : une seule, en F1, tables des quatre lots ; jouée au démarrage du binaire
- **Base de test** : les tests `conviction_read_back` demandent un Postgres jetable dans `DATABASE_URL`, jamais la production
