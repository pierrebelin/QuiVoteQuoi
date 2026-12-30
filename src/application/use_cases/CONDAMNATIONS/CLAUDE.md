# CONDAMNATIONS

Registre des condamnations pénales définitives. Une condamnation n'existe que complète, sourcée et rattachée à une personne désignée par son identifiant, jamais par son seul nom.

## Règles métier <!-- kit:rules -->

<!-- kit:cols id,rule,outcome -->
| ID | Règle | Exception / Résultat |
|----|-------|----------------------|
| RM-01 | Seul un brouillon relu devient une version publiée : il la remplace ou la crée, vérifiée le jour de la relecture, date de première publication conservée ; un refus laisse le brouillon tel quel (`Conviction::publish`) | `NoDraft`, `ConvictionEntryError::NotFound` pour une entrée absente |
| RM-02 | Une condamnation porte au moins une source officielle : Conseil constitutionnel, Journal officiel, communiqué de juridiction ou de parquet (`SourceKind`), avec un lien `https://` suivi d'un hôte. La publication exige trois confirmations séparées (définitive, sources nommant la personne, bonne personne), sur la révision relue, par un relecteur nommé (`Review`) | `ConvictionError::MissingSources`, `ConvictionError::InvalidSource` ; à la publication `Unconfirmed` sur le champ du point, `StaleReview`, `MissingReviewer` |
| RM-03 | La juridiction, les infractions et la peine sont gardées mot pour mot, blancs de bord retirés (`ConvictionRecord`) | Relecture en base par `ConvictionRecord::restore` |
| RM-04 | La personne désigne au moins une fiche (acteur ou candidature) et un identifiant Wikidata `Q` suivi d'un entier sans zéro de tête ; la candidature reçoit le député qu'une source lui lie (`linked_deputy`), jamais celui d'une autre entrée ; deux personnes sont la même par Wikidata ou par une fiche commune ; chaque fiche désignée existe, sauf celles que la version publiée désigne déjà lors d'une correction ; à la publication, une fiche au moins existe encore | `MissingFiche`, `InvalidFiche` (identifiant mal formé), `InvalidWikidataId`, `ConflictingActor` (la candidature est liée à un autre acteur), `DraftConvictionError::UnknownPerson` |
| RM-05 | Juridiction, date de la décision, infractions (aucune blanche), peine et sources sont exigées ; la date n'est pas future | `MissingCourt`, `MissingDecisionDate`, `FutureDecisionDate`, `MissingOffences`, `MissingSentence`, `MissingSources` |
| RM-06 | Une saisie de même personne, même juridiction (à la casse et aux espaces près) et même date de décision qu'une entrée en brouillon ou publiée attend une confirmation (`Conviction::is_same_ruling_as`) ; confirmée, elle devient une entrée distincte | `DraftOutcome::PossibleDuplicate` avec les entrées en cause, rien n'est enregistré ; `DraftOutcome::Saved` sinon |
| RM-07 | La fiche d'une personne (acteur ou candidature, `FicheRef`) lit toutes ses condamnations publiées, la version publiée seule même si une correction attend, décision la plus récente d'abord puis identifiant décroissant (`GetPersonConvictions`) ; servie par `/api/acteurs/{uid}/condamnations` et `/api/candidats-2027/{id}/condamnations` avec infractions, juridiction, date de décision, peine, sources et date de vérification seulement, en `Cache-Control: no-store`. La liste et la page de méthode (`/condamnations/methode`) donnent l'adresse de signalement réglée par `CONTACT_EMAIL` (`GET /api/contact`) ; absente ou mal formée, `email` vaut `null` et le signalement est dit indisponible | Aucune entrée ou identifiant mal formé : liste vide ; registre illisible : `RepositoryError`, rendu 500 au message générique |
| RM-08 | Le contrôle d'une entrée publiée la date du jour (`Conviction::verify`) sans laisser de trace ; seule la date de vérification est écrite, version publiée et correction en attente restent telles quelles. La liste signale à revérifier une entrée publiée contrôlée il y a plus de sept jours (`Conviction::verification_due`) et rend les brouillons jamais publiés en tête, puis les entrées à revérifier, les autres entrées signalées (rappel atteint, sans fiche) et le reste, chaque groupe de la vérification la plus ancienne à la plus récente | `NotPublished` pour un brouillon jamais publié, `ConvictionEntryError::NotFound` pour une entrée absente |
| RM-09 | Un brouillon jamais publié se modifie, avec les contrôles de la saisie et une révision de plus, ou s'abandonne sans laisser de trace ; la modification n'est pas le doublon d'elle-même ; une révision ne s'enregistre qu'une fois. Une entrée publiée se corrige à part : la version publiée reste telle quelle jusqu'à la publication de la correction, qui la remplace et ne laisse qu'une trace datée (`ConvictionTrace::Corrected`), dans la même transaction ; une correction abandonnée ne change rien à la version publiée et sa révision n'est pas réemployée ; enregistrer ou abandonner une correction n'écrit que la correction et sa révision, jamais la version publiée ni ses dates, et l'abandon d'une correction remplacée entre-temps est refusé. La correction passe les contrôles de la saisie, doublons compris, garde la personne (même Wikidata, fiches déjà désignées conservées, ajout permis), n'exige l'existence que des fiches ajoutées et ne porte pas de rappel ; la personne est comparée de nouveau à la version publiée lors de la publication | `AlreadyPublished` pour la modification d'une entrée publiée, l'abandon sans correction en attente ou celui d'un brouillon publié entre-temps, `NotPublished` pour la correction d'un brouillon jamais publié, `DifferentPerson`, `ReminderInCorrection` sur `reminder_on`, `DraftConvictionError::NotFound` pour une entrée absente |
| RM-12 | Seule une entrée publiée se retire, pour réhabilitation, amnistie, annulation, erreur, source indisponible ou sortie du champ (`WithdrawalReason`) ; la sortie du champ exige qu'aucune fiche ne reste ; l'entrée est effacée, correction en attente comprise, et seule reste une trace anonyme : date et motif (`ConvictionTrace`), écrite dans la transaction de l'effacement, jamais pour une entrée déjà disparue. La liste signale sans fiche une entrée publiée dont la personne publiée n'a plus de fiche, quoi qu'ajoute une correction en attente (`Conviction::lacks_a_fiche`). Une entrée publiée se lit de chaque fiche existante que sa version publiée désigne, du député ou de la candidature qu'une source y lie, et des fiches de toute autre entrée publiée de même identifiant Wikidata ; une fiche disparue n'en montre aucune, et une fiche ajoutée par une correction en attente non plus (`ConvictionRepository::published_for`) | `NotPublished`, `StillHasAFiche` sur le champ `reason`, `WithdrawConvictionError::NotFound` pour une entrée absente ou retirée entre-temps ; fiche inexistante lue : liste vide |
| RM-10 | Un refus nomme le champ en cause sans reprendre la valeur saisie ; l'auteur de la saisie est exigé | `ConvictionError::field`, message `<champ>: <raison>` ; `MissingAuthor` |
| RM-11 | Les brouillons ne sont lus et écrits que par le mainteneur authentifié ; sa liste rend chaque entrée avec ses fiches, son brouillon et sa version publiée | Saisie illisible : date hors format `AAAA-MM-JJ` refusée par `ConvictionError::InvalidDate` sur son champ, date blanche tenue pour absente ; routes `/api/admin/condamnations` derrière le jeton du jour, publication (`{id}/publication`) et retrait (`{id}/retrait`) compris, réponses du handler en `Cache-Control: no-store` ; publication, retrait et abandon 204 ; refus du domaine, personne inconnue et motif de retrait non admis (`reason: not admitted`) 400, entrée absente 404 |
| RM-13 | La date de rappel est facultative ; elle vaut au plus tôt le jour où elle est posée. Sur une entrée publiée elle se change ou se retire sans trace (`Conviction::schedule_reminder`), seule la date de rappel étant écrite. La liste signale à contrôler pour réhabilitation une entrée publiée dont la date de rappel est atteinte, jour compris (`Conviction::reminder_due`) | `PastReminder`, `NotPublished` pour un brouillon jamais publié, `ConvictionEntryError::NotFound` pour une entrée absente |

## Flux <!-- kit:flow -->

`DraftConviction::execute` : personne et contenu validés → `fiches_of` → `linked_deputy` → `completed_with` → `decided_on`, sauf doublon confirmé → `next_id` → `Conviction::draft` → `add`

3 lectures au plus + 1 numéro + 1 écriture, quel que soit le nombre d'entrées du registre.

`ReviseConvictionDraft::execute` : `load` → personne et contenu validés → `fiches_of` → `linked_deputy` → `completed_with` → `Conviction::revise_draft` → `decided_on`, sauf doublon confirmé → `save`

4 lectures au plus + 1 écriture.

`AbandonConvictionDraft::execute` : `load` → entrée publiée : `Conviction::drop_correction` → `erase_correction` ; sinon `erase_draft`, et seconde lecture si rien n'a été effacé

1 lecture + 1 écriture ; 2 lectures si une autre requête a publié ou effacé le brouillon entre-temps.

`CorrectConviction::execute` : refus d'un rappel → `load` → personne et contenu validés → `fiches_of` → `linked_deputy` → `completed_with` → `decided_on`, sauf doublon confirmé → `Conviction::propose_correction` → `save`

4 lectures au plus + 1 écriture.

`PublishConviction::execute` : `load` → `fiches_of` du brouillon → `Conviction::publish` → `publish_correction` si une version est remplacée, sinon `save`

2 lectures + 1 écriture.

`WithdrawConviction::execute` : `load` → `fiches_of` de la version publiée → `Conviction::withdraw` → `ConvictionRepository::withdraw`

2 lectures + 1 transaction.

`VerifyConviction::execute` : `load` → `Conviction::verify` → `record_verification`

`ScheduleConvictionReminder::execute` : `load` → `Conviction::schedule_reminder` → `record_reminder`

1 lecture + 1 écriture chacun.

`ListConvictions::execute` : `list` → `Conviction::verification_due` / `reminder_due` / `lacks_a_fiche` → tri par signalement puis date de vérification → `AdminConvictionsResponse`

1 lecture, quel que soit le nombre d'entrées du registre ; signalements calculés en mémoire.

`GetPersonConvictions::execute` : `published_for` → versions publiées triées

1 lecture par fiche, quel que soit le nombre d'entrées de la personne.

`WikidataId::parse` → `ConvictedPerson::new` → `ConvictedPerson::is_known_beyond` / `completed_with` ; `SourceKind::parse` → `OfficialSource::new` → `ConvictionRecord::new`

## Événements émis <!-- kit:events -->

Aucun.
