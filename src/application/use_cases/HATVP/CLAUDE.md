# HATVP

Reprend les déclarations d'intérêts publiées par la Haute Autorité pour la transparence de la vie publique, telles que la personne les a déclarées.

## Règles métier <!-- kit:rules -->

<!-- kit:cols id,rule,outcome -->
| ID | Règle | Exception / Résultat |
|----|-------|----------------------|
| RM-01 | Seules les déclarations d'intérêts sont reprises : ni la liste ni la lecture d'un document n'admettent un patrimoine | Ligne écartée (`DeclarationKind::parse`) ; document d'un autre type, XML illisible ou liste sans une colonne attendue : `SourceError::Parse`, sans extrait du document |
| RM-02 | Les membres des gouvernements de la législature sont déclarants comme les députés, depuis leur première nomination, pour les seules déclarations d'intérêts ; un député devenu ministre porte les deux qualités | `RefreshInterestDeclarations` : députés et `ActorRepository::load_government_history` ; patrimoine d'un membre (`dsp`, `dspm`) jamais demandé, sa section renvoie vers la HATVP (`wealthPointer`) ; les deux qualités : un choix, ouvert sur celle de la fiche (`capacityChoices`, `openingCapacity`) ; acteur non publié au référentiel : aucune ligne |
| RM-03 | La déclaration d'un député est rattachée par l'identifiant de l'Assemblée publié avec elle, jamais par le nom | Dépôt antérieur au 8 juillet 2024 écarté (`DeclarationPlan::from_listing`) ; député sans dépôt rattaché et homonyme d'une déclaration non rattachée : `NotCarried` |
| RM-04 | La déclaration d'un membre du Gouvernement est rattachée à la seule personne qui porte ce nom complet (casse, accents et traits d'union ignorés) et nommée à la date du dépôt ; toute déclaration non rattachée est listée dans le compte rendu d'ingestion avec son motif | `InterestDeclarationsSummary::unattached` : `NoIdentifier`, `UnknownPerson`, `SharedName`, `BeforeAppointment` ; dépôt antérieur à toute entrée en fonction dans la qualité : écarté ; membre sans dépôt rattaché dont le nom est celui d'une déclaration non rattachée : `NotCarried` |
| RM-05 | Un déclarant porte, par qualité (député, membre du Gouvernement), au plus une déclaration, celle du dépôt publié le plus récent, la modificative à date égale : le contenu nouvellement lu, à défaut le précédent tant que la liste publie toujours son document | `DeclarationState::Published` ; document publié sans contenu lisible, ou ligne publiée sans fichier accepté : `NotCarried` ; aucun document publié : `NothingPublished` avec le dépôt en attente, ou `NotCarried` si le rattachement est douteux |
| RM-06 | Une déclaration que la HATVP ne publie plus disparaît à l'ingestion suivante, contenu compris : l'instantané conservé est remplacé en entier. Une ingestion lit le dépôt le plus récent d'un déclarant s'il est nouveau ou lu depuis plus de vingt heures | Contenu récent conservé sans lecture ; document illisible : nom rendu dans `InterestDeclarationsSummary::unreadable` ; `InterestDeclarationRepository::replace_all`, une transaction ; liste indisponible ou échec d'écriture : l'instantané précédent reste ; liste portant moins de la moitié des députés conservés : `ListingShrunk`, sauf `accept_shrink` (confirmation du mainteneur, `?accepter_chute=true` sur `POST /api/declarations/refresh`) ; personne inconnue : aucune ligne ; dans `RefreshAll`, l'échec n'arrête rien : `interest_declarations_anomaly` et échec inscrit au journal |
| RM-07 | Le nom d'un collaborateur n'est pas conservé : le nom entier, dans un ordre ou l'autre, sans égard à la casse ni aux accents, est masqué partout ; une partie du nom l'est dans la seule ligne qui le porte, particules exceptées ; la rubrique des collaborateurs d'un membre du Gouvernement est omise | `[nom non repris]` (`InterestDeclaration::from_raw`) ; `Debug` de `RawDeclaration` sans les noms ; API : `notice` sur les rubriques collaborateurs (noms non repris) et conjoint (nom non publié par la HATVP) |
| RM-08 | Chaque déclaration rendue porte sa nature, sa date de dépôt, sa date de publication et le lien vers la page HATVP de la personne ; un dépôt en attente de publication est daté | `DeclarationDto::source_url`, `pending_since` |
| RM-09 | Textes, montants et dates sont repris tels que déclarés ; une rubrique déclarée néant se distingue d'une rubrique laissée vide | `SectionContent::DeclaredNothing`, `LeftBlank`, `Entries` ; mention `[Données non publiées]` de la source conservée ; API : `declared_nothing`, `left_blank`, `entries` |
| RM-10 | La réponse sur une personne ne porte ni compte, ni total, ni rang | `DeclarationsResponse` : ensemble de clés fermé |

## Flux <!-- kit:flow -->

`RefreshInterestDeclarations` : liste → députés et membres des gouvernements → plan → contrôle de chute (députés seuls) → lecture → `settle` → `replace_all` → journal

Coût d'une ingestion : 3 lectures + 1 écriture en base, quel que soit le nombre de déclarants.

`POST /api/declarations/refresh` (jeton du jour) → `RefreshInterestDeclarations` seul ; `accepter_chute` ni `true` ni `false` : 400

`RefreshAll` : référentiel → `RefreshInterestDeclarations` (sans `accept_shrink`) → dossiers → …
`DeclarationPlan::from_listing` → `DeclarantPlan` ; `RawDeclaration` → `InterestDeclaration::from_raw` (masquage) → `DeclarantRecord::settle`

`GET /api/acteurs/{uid}/declarations` → `GetActorDeclarations` : identifiant (blanc : rien) → `load_for` → `DeclarationsResponse` (`published`, `nothing_published`, `not_carried`)

Coût d'une consultation : 1 lecture par identifiant.

## Événements émis <!-- kit:events -->

Aucun — instantané d'état, sans événement de domaine.
