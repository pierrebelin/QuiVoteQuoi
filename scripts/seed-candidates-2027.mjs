#!/usr/bin/env node

/**
 * Peuple le registre des candidatures presidentielles 2027 dont la
 * declaration est documentee par une source primaire.
 *
 * Programmes : seul le site officiel du candidat fait foi (README.md §8.2).
 * programUrl et la source de chaque extrait doivent etre sur ce site, ou dans
 * officialDocuments : un document heberge ailleurs mais lie directement depuis
 * le site. Le script echoue sinon. Candidat sans programme verifiable : rien
 * plutot qu'une source tierce.
 *
 * Les extraits sont reproduits tels quels. Leur presence mot pour mot dans leur
 * source n'est pas controlee ici mais par scripts/check-candidate-sources.mjs,
 * a relancer apres toute modification des extraits.
 * Aucun groupe parlementaire n'est ajoute ici : ce lien exige sa propre source
 * explicite (README.md §3.3 et §8.2).
 *
 * Usage :
 *   set -a; source .env; set +a
 *   node scripts/seed-candidates-2027.mjs
 *
 * Depuis le poste de developpement (sans client psql local) :
 *   node scripts/seed-candidates-2027.mjs --docker
 *
 * Pour examiner la transaction sans ecrire :
 *   node scripts/seed-candidates-2027.mjs --dry-run
 *
 * Pour lire le registre en JSON (utilise par le controle) :
 *   node scripts/seed-candidates-2027.mjs --json
 */
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const options = new Set(process.argv.slice(2))
if (![...options].every((option) => ['--dry-run', '--docker', '--json'].includes(option))) {
  throw new Error('Usage: node scripts/seed-candidates-2027.mjs [--dry-run] [--docker] [--json]')
}
const dryRun = options.has('--dry-run')
const useDocker = options.has('--docker')

const candidates = [
  {
    id: 'edouard-philippe',
    displayName: 'Édouard Philippe',
    declaredOn: '2024-09-03',
    declarationSourceUrl: 'https://www.lepoint.fr/politique/exclusif-edouard-philippe-je-serai-candidat-a-la-prochaine-election-presidentielle-03-09-2024-2569359_20.php',
    declarationSourceLabel: 'Le Point — « Je serai candidat à la prochaine élection présidentielle »',
    officialSiteUrl: 'https://www.edouardphilippe.fr/',
    programUrl: 'https://www.edouardphilippe.fr/programme',
    organization: {
      id: 'horizons',
      label: 'Horizons',
      officialUrl: 'https://horizonsleparti.fr/',
      sourceUrl: 'https://horizonsleparti.fr/donner/',
      sourceLabel: 'Horizons — « Soutenez Édouard Philippe en donnant à Horizons »',
    },
    proposals: [],
  },
  {
    id: 'jean-luc-melenchon',
    displayName: 'Jean-Luc Mélenchon',
    declaredOn: '2026-05-03',
    declarationSourceUrl: 'https://lafranceinsoumise.fr/2026/05/03/declaration-de-lintergroupe-de-la-france-insoumise-du-3-mai-2026/',
    declarationSourceLabel: 'La France insoumise — Déclaration de l’intergroupe du 3 mai 2026',
    officialSiteUrl: 'https://melenchon2027.fr/',
    programUrl: 'https://melenchon2027.fr/programme/livre/',
    organization: {
      id: 'la-france-insoumise',
      label: 'La France insoumise',
      officialUrl: 'https://lafranceinsoumise.fr/',
      sourceUrl: 'https://lafranceinsoumise.fr/2026/05/03/declaration-de-lintergroupe-de-la-france-insoumise-du-3-mai-2026/',
      sourceLabel: 'La France insoumise — Déclaration de l’intergroupe du 3 mai 2026',
    },
    proposals: [
      {
        familyCode: 'institutions-vie-politique',
        excerpt: 'Convoquer une Constituante pour passer à la 6e République.',
        sourceUrl: 'https://melenchon2027.fr/programme/livre/fonder-la-6e-republique/chapitre1',
        sourceLabel: 'L’Avenir en commun, « Le programme de la Nouvelle France » — Réunir une Assemblée constituante pour passer à la 6e République',
      },
      {
        familyCode: 'pouvoir-achat',
        excerpt: 'Rendre l’impôt sur le revenu plus progressif avec un barème à 14 tranches contre 5 aujourd’hui.',
        sourceUrl: 'https://melenchon2027.fr/programme/livre/une-economie-au-service-des-besoins/chapitre2',
        sourceLabel: 'L’Avenir en commun, « Le programme de la Nouvelle France » — Faire la révolution fiscale',
      },
      {
        familyCode: 'environnement-energie',
        excerpt: 'Inscrire dans la Constitution le principe de la « règle verte », selon laquelle on ne prélève pas davantage sur la nature que ce qu’elle est en état de reconstituer.',
        sourceUrl: 'https://melenchon2027.fr/programme/livre/pour-une-bifurcation-ecologique-et-sociale/chapitre1',
        sourceLabel: 'L’Avenir en commun, « Le programme de la Nouvelle France » — La bifurcation écologique pour une société de l’harmonie',
      },
      {
        familyCode: 'international-defense',
        excerpt: 'Se retirer immédiatement du commandement intégré de l’OTAN puis, par étapes, de l’organisation elle-même.',
        sourceUrl: 'https://melenchon2027.fr/programme/livre/un-monde-ordonne/chapitre2',
        sourceLabel: 'L’Avenir en commun, « Le programme de la Nouvelle France » — Assumer l’indépendance de la France dans le monde',
      },
    ],
  },
  {
    id: 'gabriel-attal',
    displayName: 'Gabriel Attal',
    declaredOn: '2026-05-22',
    declarationSourceUrl: 'https://attalpresident.fr/actualites/annonce-de-candidature',
    declarationSourceLabel: 'Attal Président — Annonce de candidature depuis l’Aveyron',
    officialSiteUrl: 'https://attalpresident.fr/',
    programUrl: 'https://attalpresident.fr/programme',
    deputyLink: {
      deputyUid: 'PA722190',
      sourceUrl: 'https://attalpresident.fr/gabriel-attal',
      sourceLabel: 'Attal Président — Biographie (député de la 10e circonscription des Hauts-de-Seine)',
    },
    organization: {
      id: 'renaissance',
      label: 'Renaissance',
      officialUrl: 'https://parti-renaissance.fr/',
      sourceUrl: 'https://attalpresident.fr/actualites/annonce-de-candidature',
      sourceLabel: 'Attal Président — Annonce de candidature depuis l’Aveyron',
    },
    proposals: [
      {
        familyCode: 'economie-finances-publiques',
        excerpt: 'Atteindre l\'équilibre des comptes publics en dix ans, en 2037.',
        sourceUrl: 'https://attalpresident.fr/programme/mesures/zero-deficit-2037',
        sourceLabel: 'Attal Président — Mesure annoncée : Zéro déficit public en 2037',
        sourcePublishedOn: '2026-07-03',
      },
      {
        familyCode: 'travail-emploi',
        excerpt: 'Une Constitution du travail de quelques pages, écrite par les partenaires sociaux, qui fixe les grands principes et renvoie le reste à la négociation.',
        sourceUrl: 'https://attalpresident.fr/programme/mesures/constitution-du-travail',
        sourceLabel: 'Attal Président — Mesure annoncée : Remplacer le Code du travail par une Constitution du travail',
        sourcePublishedOn: '2026-08-27',
      },
    ],
  },
  {
    id: 'marine-le-pen',
    displayName: 'Marine Le Pen',
    declaredOn: '2026-07-07',
    declarationSourceUrl: 'https://www.tf1info.fr/politique/marine-le-pen-sur-tf1-candidature-a-la-presidentielle-pourvoi-en-cassation-role-de-jordan-bardella-ce-qu-il-faut-retenir-2451897.html',
    declarationSourceLabel: 'TF1 — Déclaration au journal de 20 heures du 7 juillet 2026',
    officialSiteUrl: 'https://marinelepen.com/',
    programUrl: null,
    deputyLink: {
      deputyUid: 'PA720614',
      sourceUrl: 'https://marinelepen.com/biographie',
      sourceLabel: 'Marine Le Pen — Biographie (députée du Pas-de-Calais)',
    },
    organization: {
      id: 'rassemblement-national',
      label: 'Rassemblement National',
      officialUrl: 'https://rassemblementnational.fr/',
      sourceUrl: 'https://rassemblementnational.fr/instances/bureau-executif',
      sourceLabel: 'Rassemblement National — Bureau exécutif (Marine Le Pen, députée)',
    },
    proposals: [],
  },
  {
    id: 'bruno-retailleau',
    displayName: 'Bruno Retailleau',
    declaredOn: '2026-02-12',
    declarationSourceUrl: 'https://www.avecretailleau.fr/2026/02/12/jai-pris-la-decision-detre-candidat-a-lelection-presidentielle/',
    declarationSourceLabel: 'Avec Retailleau — Déclaration de candidature',
    officialSiteUrl: 'https://www.avecretailleau.fr/',
    programUrl: 'https://www.avecretailleau.fr/projet',
    organization: {
      id: 'les-republicains',
      label: 'Les Républicains',
      officialUrl: 'https://republicains.fr/',
      sourceUrl: 'https://republicains.fr/actualites/2026/04/20/bruno-retailleau-largement-designe-comme-candidat-des-republicains-pour-lelection-presidentielle/',
      sourceLabel: 'Les Républicains — Désignation du candidat pour l’élection présidentielle',
    },
    proposals: [],
  },
  {
    id: 'raphael-glucksmann',
    displayName: 'Raphaël Glucksmann',
    declaredOn: '2026-08-23',
    declarationSourceUrl: 'https://place-publique.eu/posts/2fgDdljEIy36rgxBjRyiQZ/raphael-glucksmann-sa-lettre-aux-francais',
    declarationSourceLabel: 'Place publique — Raphaël Glucksmann, sa lettre aux Français : « Je suis candidat à la Présidence de la République. »',
    officialSiteUrl: 'https://glucks2027.fr/',
    programUrl: 'https://glucks2027.fr/revolution-ecologique/',
    organization: {
      id: 'place-publique',
      label: 'Place publique',
      officialUrl: 'https://place-publique.eu/',
      sourceUrl: 'https://place-publique.eu/posts/2fgDdljEIy36rgxBjRyiQZ/raphael-glucksmann-sa-lettre-aux-francais',
      sourceLabel: 'Place publique — Raphaël Glucksmann, sa lettre aux Français (25 août 2026) (signée « Co-Président »)',
    },
    proposals: [],
  },
  {
    id: 'nicolas-dupont-aignan',
    displayName: 'Nicolas Dupont-Aignan',
    declaredOn: '2025-03-08',
    declarationSourceUrl: 'https://www.debout-la-france.fr/actualite/je-suis-candidat-pour/',
    declarationSourceLabel: 'Debout la France — « Je suis candidat pour rendre le pouvoir aux Français et rendre sa liberté à la France ! »',
    officialSiteUrl: 'https://www.dupontaignan.fr/',
    programUrl: null,
    organization: {
      id: 'debout-la-france',
      label: 'Debout la France',
      officialUrl: 'https://www.debout-la-france.fr/',
      sourceUrl: 'https://www.debout-la-france.fr/actualite/je-suis-candidat-pour/',
      sourceLabel: 'Debout la France — « Nicolas Dupont-Aignan, président de Debout la France, a officiellement annoncé, ce samedi 8 mars, sa candidature à l’élection présidentielle de 2027. »',
    },
    proposals: [],
  },
  {
    id: 'augustin-billetdoux',
    displayName: 'Augustin Billetdoux',
    declaredOn: '2025-09-25',
    declarationSourceUrl: 'https://billetdoux2027.fr/',
    declarationSourceLabel: 'billetdoux2027.fr — « Je suis candidat à l\'élection présidentielle. »',
    officialSiteUrl: 'https://billetdoux2027.fr/',
    programUrl: null,
    organization: null,
    proposals: [],
  },
  {
    id: 'delphine-batho',
    displayName: 'Delphine Batho',
    declaredOn: '2025-11-26',
    declarationSourceUrl: 'https://www.generationecologie.fr/2025/11/26/je-suis-candidate-a-lelection-presidentielle-pour-reconstruire-une-ecologie-capable-de-gouverner/',
    declarationSourceLabel: 'Génération Écologie — « Je suis candidate à l’élection présidentielle pour reconstruire une écologie capable de gouverner »',
    officialSiteUrl: 'https://www.delphinebatho.fr/',
    programUrl: 'https://www.delphinebatho.fr/priorites/',
    deputyLink: {
      deputyUid: 'PA335999',
      sourceUrl: 'https://www.delphinebatho.fr/mon-parcours/',
      sourceLabel: 'Delphine Batho — Mon parcours (députée de la 2e circonscription des Deux-Sèvres)',
    },
    organization: {
      id: 'generation-ecologie',
      label: 'Génération Écologie',
      officialUrl: 'https://www.generationecologie.fr/',
      sourceUrl: 'https://www.generationecologie.fr/publication/investiture-de-delphine-batho-a-lelection-presidentielle/',
      sourceLabel: 'Génération Écologie — « Investiture de Delphine Batho à l’élection présidentielle » (résolution de la 15e convention nationale, 6 juin 2026)',
    },
    proposals: [],
  },
  {
    id: 'nathalie-arthaud',
    displayName: 'Nathalie Arthaud',
    declaredOn: '2025-12-07',
    declarationSourceUrl: 'https://www.lutte-ouvriere.org/mensuel/article/55e-congres-lutte-ouvriere-189173.html',
    declarationSourceLabel: 'Lutte ouvrière — « Le 55e congrès de Lutte ouvrière »',
    officialSiteUrl: 'https://www.nathalie-arthaud.info',
    programUrl: null,
    organization: {
      id: 'lutte-ouvriere',
      label: 'Lutte ouvrière',
      officialUrl: 'https://www.lutte-ouvriere.org/',
      sourceUrl: 'https://www.lutte-ouvriere.org/mensuel/article/55e-congres-lutte-ouvriere-189173.html',
      sourceLabel: 'Lutte ouvrière — « Le 55e congrès de Lutte ouvrière » (Nathalie Arthaud se portera candidate au nom de Lutte ouvrière)',
    },
    proposals: [],
  },
  {
    id: 'juan-branco',
    displayName: 'Juan Branco',
    declaredOn: '2025-12-19',
    declarationSourceUrl: 'https://juan-branco.fr/',
    declarationSourceLabel: 'juan-branco.fr (site de Juan Branco) — « Juan Branco annonce le 19 décembre 2025 son intention de se présenter à l’élection présidentielle de 2027. »',
    // Site du mouvement qui porte la candidature, lié depuis juan-branco.fr : il publie le programme.
    officialSiteUrl: 'https://ruches.org/',
    programUrl: 'https://ruches.org/le-projet',
    organization: {
      id: 'les-ruches',
      label: 'Les Ruches',
      officialUrl: 'https://ruches.org/',
      sourceUrl: 'https://juan-branco.fr/',
      sourceLabel: 'juan-branco.fr — « Le mouvement citoyen des Ruches porte cette candidature déclarée »',
    },
    proposals: [],
  },
  {
    id: 'francois-asselineau',
    displayName: 'François Asselineau',
    declaredOn: '2026-03-21',
    declarationSourceUrl: 'https://upr.fr/militantisme/19-ans-de-lupr-francois-asselineau-lance-sa-campagne-presidentielle-2027-et-nomme-marc-parigot-directeur-de-campagne',
    declarationSourceLabel: 'UPR — « 19 ans de l\'UPR : François Asselineau lance sa campagne présidentielle 2027 » (communiqué du 22 mars 2026 sur le discours du 21 mars)',
    officialSiteUrl: 'https://upr.fr/francois-asselineau',
    programUrl: null,
    organization: {
      id: 'upr',
      label: 'Union populaire républicaine (UPR)',
      officialUrl: 'https://upr.fr/',
      sourceUrl: 'https://upr.fr/universites/discours-de-rentree-2026-de-francois-asselineau-la-liberation-nationale',
      sourceLabel: 'UPR — « François Asselineau, président de l’Union Populaire Républicaine (UPR), a officiellement lancé sa campagne pour l’élection présidentielle de 2027. »',
    },
    proposals: [],
  },
  {
    id: 'benoit-mathieu',
    displayName: 'Benoît Mathieu',
    declaredOn: '2026-03-30',
    declarationSourceUrl: 'https://benoitmathieu2027.fr/',
    declarationSourceLabel: 'Cap 500 signatures — « Je parcours la France à vélo, à la rencontre des maires, pour réunir les 500 parrainages nécessaires à ma candidature. »',
    officialSiteUrl: 'https://benoitmathieu2027.fr/',
    programUrl: 'https://benoitmathieu2027.fr/programme',
    organization: null,
    proposals: [
      {
        familyCode: 'institutions-vie-politique',
        excerpt: 'Confier à 500 citoyens tirés au sort la rédaction de la nouvelle Constitution.',
        sourceUrl: 'https://benoitmathieu2027.fr/programme',
        sourceLabel: 'Cap 500 signatures — Programme 2027',
      },
    ],
  },
  {
    id: 'david-lisnard',
    displayName: 'David Lisnard',
    declaredOn: '2026-03-31',
    declarationSourceUrl: 'https://lcp.fr/actualites/je-suis-candidat-david-lisnard-quitte-lr-et-relance-le-debat-sur-une-primaire-a-droite',
    declarationSourceLabel: 'LCP — « “Je suis candidat” : David Lisnard quitte LR et relance le débat sur une primaire à droite » (citation du 20 h de France 2, 31 mars 2026)',
    officialSiteUrl: 'https://www.unenouvelleenergie.fr/david-lisnard/',
    programUrl: 'https://www.unenouvelleenergie.fr/notre-programme/',
    organization: {
      id: 'nouvelle-energie',
      label: 'Nouvelle Énergie',
      officialUrl: 'https://www.unenouvelleenergie.fr/',
      sourceUrl: 'https://www.unenouvelleenergie.fr/questions/david-lisnard-est-il-candidat-a-la-presidentielle-2027/',
      sourceLabel: 'Nouvelle Énergie — « Oui. David Lisnard est candidat à l’élection présidentielle de 2027, avec le mouvement Nouvelle Énergie qu’il a fondé. »',
    },
    proposals: [
      {
        familyCode: 'economie-finances-publiques',
        excerpt: 'Là où l’encadrement par les normes européennes du Pacte de stabilité européen n’a pas suffi, la France doit désormais s’astreindre à une règle institutionnelle de limitation des déficits publics. A la fois signal positif pour ses créanciers et garde-fou contre les errements politiques, cette « règle d’or » s’appliquerait aux dépenses de fonctionnement mais pas à l’investissement.',
        sourceUrl: 'https://www.unenouvelleenergie.fr/notre-programme/etre-maitre-de-notre-destin/',
        sourceLabel: 'Nouvelle Énergie — Programme : Être maître de notre destin',
      },
      {
        familyCode: 'travail-emploi',
        excerpt: 'Une mesure essentielle sera l’instauration d’un contrat de travail unique pour les nouveaux emplois, fusionnant CDI et CDD avec des indemnités de licenciement qui seraient progressives.',
        sourceUrl: 'https://www.unenouvelleenergie.fr/notre-programme/reussir-une-nouvelle-ambition-francaise/',
        sourceLabel: 'Nouvelle Énergie — Programme : Réussir une nouvelle ambition française',
      },
      {
        familyCode: 'protection-sociale-retraites',
        excerpt: 'La réforme des retraites : la priorité de l’augmentation de l’âge de la retraite avant la réforme d’ensemble combinant la répartition et la capitalisation.',
        sourceUrl: 'https://www.unenouvelleenergie.fr/notre-programme/reussir-une-nouvelle-ambition-francaise/',
        sourceLabel: 'Nouvelle Énergie — Programme : Réussir une nouvelle ambition française',
      },
      {
        familyCode: 'justice-securite',
        excerpt: 'La première priorité pour la sécurité est celle d’un plan massif de remise à niveau de la police nationale, victime du « rationnement budgétaire » au profit de l’Etat-Providence et au détriment de l’Etat régalien. Pour garantir son effectivité et son efficacité ce plan doit être déployé sur 10 ans.',
        sourceUrl: 'https://www.unenouvelleenergie.fr/notre-programme/reussir-une-nouvelle-ambition-francaise/',
        sourceLabel: 'Nouvelle Énergie — Programme : Réussir une nouvelle ambition française',
      },
    ],
  },
  {
    id: 'clara-egger',
    displayName: 'Clara Egger',
    declaredOn: '2026-04-19',
    declarationSourceUrl: 'https://solutiondemocratique.fr/presidentielle2027-annonce-candidature-clara-egger/',
    declarationSourceLabel: 'Solution démocratique (communiqué) — « Présidentielle 2027 : Clara Egger annonce sa candidature à l’élection »',
    officialSiteUrl: 'https://solutiondemocratique.fr/',
    programUrl: 'https://solutiondemocratique.fr/programme-presidentielle/',
    organization: {
      id: 'solution-democratique',
      label: 'Solution démocratique',
      officialUrl: 'https://solutiondemocratique.fr/',
      sourceUrl: 'https://solutiondemocratique.fr/clara-egger/',
      sourceLabel: 'Solution démocratique — « Clara Egger est candidate à l’élection présidentielle de 2027 sous les couleurs de Solution Démocratique »',
    },
    proposals: [],
  },
  {
    id: 'florian-philippot',
    displayName: 'Florian Philippot',
    declaredOn: '2026-05-09',
    declarationSourceUrl: 'https://www.sudradio.fr/politique/je-suis-candidat-florian-philippot-se-lance-pour-la-presidentielle-de-2027',
    declarationSourceLabel: 'Sud Radio — « Je suis candidat » : Florian Philippot se lance pour la présidentielle de 2027 (citation de son entretien sur France 2)',
    officialSiteUrl: 'https://les-patriotes.fr/',
    programUrl: 'https://les-patriotes.fr/projetpourlafrance/',
    organization: {
      id: 'les-patriotes',
      label: 'Les Patriotes',
      officialUrl: 'https://les-patriotes.fr/',
      sourceUrl: 'https://les-patriotes.fr/comite-executif/',
      sourceLabel: 'Les Patriotes — Comité Exécutif (« Florian PHILIPPOT » en tête de liste)',
    },
    proposals: [
      {
        familyCode: 'institutions-vie-politique',
        excerpt: 'La France doit retrouver sa souveraineté nationale en quittant toutes les instances supranationales : UE, Euro, Schengen, CEDH, OTAN, OMS. Le peuple français pourra alors reprendre en main son destin.',
        sourceUrl: 'https://les-patriotes.fr/wp-content/uploads/2026/09/Projet-pour-la-France-2026-v2.pdf#page=2',
        sourceLabel: 'Les Patriotes — Grandes orientations pour un projet patriote, édition 2026-2027 : Démocratie, institutions, corruption',
      },
      {
        familyCode: 'environnement-energie',
        excerpt: 'Quitter le marché européen de l’électricité. Les règles du marché européen de l’électricité ont été pensées pour nuire à la France afin que celle-ci ne profite pas de l’avantage compétitif que lui procure le nucléaire. C’est ce qui fait que le prix de l’électricité est indexé sur les prix du gaz et non sur le coût réel de production.',
        sourceUrl: 'https://les-patriotes.fr/wp-content/uploads/2026/09/Projet-pour-la-France-2026-v2.pdf#page=3',
        sourceLabel: 'Les Patriotes — Grandes orientations pour un projet patriote, édition 2026-2027 : Énergie',
      },
      {
        familyCode: 'economie-finances-publiques',
        excerpt: 'Réindustrialiser l’économie française. Face à nos concurrents directs, la France doit recomposer son tissu industriel, car c’est lui qui génère le plus d’emplois induits dans les autres secteurs et qui crée la valeur ajoutée.',
        sourceUrl: 'https://les-patriotes.fr/wp-content/uploads/2026/09/Projet-pour-la-France-2026-v2.pdf#page=3',
        sourceLabel: 'Les Patriotes — Grandes orientations pour un projet patriote, édition 2026-2027 : Industrie, commerce et emploi',
      },
      {
        familyCode: 'agriculture-alimentation',
        excerpt: 'Mettre fin aux accords de libre-échange, qui ruinent nos agriculteurs en les exposant à une concurrence déloyale avec le reste du monde.',
        sourceUrl: 'https://les-patriotes.fr/wp-content/uploads/2026/09/Projet-pour-la-France-2026-v2.pdf#page=4',
        sourceLabel: 'Les Patriotes — Grandes orientations pour un projet patriote, édition 2026-2027 : Agriculture',
      },
    ],
  },
  {
    id: 'jean-francois-legendre',
    displayName: 'Jean-François Legendre',
    declaredOn: '2026-05-23',
    declarationSourceUrl: 'https://www.anousmaintenant.fr/',
    declarationSourceLabel: 'À nous maintenant — « Jean-François Legendre propose sa candidature au nom du mouvement « À nous maintenant ». »',
    officialSiteUrl: 'https://www.anousmaintenant.fr/',
    programUrl: 'https://docs.google.com/document/d/1G4dUZaI20umZghEgSgRGCQeiWDJ2fiwhLZvtUK7hofc/edit?usp=sharing',
    officialDocuments: [
      { url: 'https://docs.google.com/document/d/1G4dUZaI20umZghEgSgRGCQeiWDJ2fiwhLZvtUK7hofc/edit?usp=sharing', linkedFrom: 'https://www.anousmaintenant.fr/' },
    ],
    organization: {
      id: 'a-nous-maintenant',
      label: 'À nous maintenant',
      officialUrl: 'https://www.anousmaintenant.fr/',
      sourceUrl: 'https://www.anousmaintenant.fr/',
      sourceLabel: 'À nous maintenant — « Jean-François Legendre propose sa candidature au nom du mouvement « À nous maintenant ». »',
    },
    proposals: [],
  },
  {
    id: 'anasse-kazib',
    displayName: 'Anasse Kazib',
    declaredOn: '2026-06-01',
    declarationSourceUrl: 'https://www.revolutionpermanente.fr/Anasse-Kazib-2027-une-candidature-ouvriere-communiste-et-revolutionnaire-a-la-presidentielle',
    declarationSourceLabel: 'Révolution permanente — « Anasse Kazib 2027 : une candidature ouvrière, communiste et révolutionnaire à la présidentielle »',
    officialSiteUrl: 'https://anasse2027.fr/',
    programUrl: 'https://anasse2027.fr/programme',
    organization: {
      id: 'revolution-permanente',
      label: 'Révolution permanente',
      officialUrl: 'https://www.revolutionpermanente.fr/',
      sourceUrl: 'https://www.revolutionpermanente.fr/Anasse-Kazib-2027-une-candidature-ouvriere-communiste-et-revolutionnaire-a-la-presidentielle',
      sourceLabel: 'Révolution permanente — « Avec Révolution Permanente, Anasse Kazib est candidat à la présidentielle »',
    },
    proposals: [
      {
        familyCode: 'pouvoir-achat',
        excerpt: 'SMIC à 2000 € net, revalorisation de toutes les allocations, augmentation des salaires de 500 €, indexation sur l\'inflation.',
        sourceUrl: 'https://anasse2027.fr/programme',
        sourceLabel: 'Anasse Kazib 2027 — Programme (« Nos propositions », premières mesures)',
      },
      {
        familyCode: 'economie-finances-publiques',
        excerpt: 'Suppression des aides publiques aux grandes entreprises.',
        sourceUrl: 'https://anasse2027.fr/programme',
        sourceLabel: 'Anasse Kazib 2027 — Programme (« Nos propositions », premières mesures)',
      },
      {
        familyCode: 'travail-emploi',
        excerpt: 'Fin de la sous-traitance et CDI pour tous·tes. Même travail, même salaire.',
        sourceUrl: 'https://anasse2027.fr/programme',
        sourceLabel: 'Anasse Kazib 2027 — Programme (« Nos propositions », premières mesures)',
      },
      {
        familyCode: 'societe-libertes',
        excerpt: 'Abrogation de toutes les lois sécuritaires, racistes et islamophobes, à commencer par la loi de 2004.',
        sourceUrl: 'https://anasse2027.fr/programme',
        sourceLabel: 'Anasse Kazib 2027 — Programme (« Nos propositions », premières mesures)',
      },
    ],
  },
  {
    id: 'selma-labib',
    displayName: 'Selma Labib',
    declaredOn: '2026-06-17',
    declarationSourceUrl: 'https://npa-revolutionnaires.org/articles/communique-presidentielle-2027-selma-labib-une-candidature-ouvriere-et-revolutionnaire-soutenue-par-gael-quirante',
    declarationSourceLabel: 'NPA-Révolutionnaires — « Communiqué – Présidentielle 2027 : Selma Labib, une candidature ouvrière et révolutionnaire, soutenue par Gaël Quirante »',
    officialSiteUrl: 'https://npa-revolutionnaires.org/campagnes-presidentielles',
    programUrl: null,
    organization: {
      id: 'npa-revolutionnaires',
      label: 'NPA-Révolutionnaires',
      officialUrl: 'https://npa-revolutionnaires.org/',
      sourceUrl: 'https://npa-revolutionnaires.org/articles/communique-presidentielle-2027-selma-labib-une-candidature-ouvriere-et-revolutionnaire-soutenue-par-gael-quirante',
      sourceLabel: 'NPA-Révolutionnaires — communiqué du 17 juin 2026 (le comité politique national a décidé de présenter Selma Labib ; elle fera campagne au nom du NPA-Révolutionnaires)',
    },
    proposals: [],
  },
  {
    id: 'antoine-mikolajczak',
    displayName: 'Antoine Mikolajczak',
    declaredOn: '2026-06-27',
    declarationSourceUrl: 'https://parti-equinoxe.fr/retour-sur-le-lancement-de-campagne-dequinoxe/',
    declarationSourceLabel: 'Équinoxe — « Retour sur le lancement de campagne d’Équinoxe » : « notre campagne présidentielle lancée le samedi 27 juin dernier à Saint-Père-Sur-Loire, dans le Loiret. Portée par notre candidat, Antoine Mikolajczak »',
    officialSiteUrl: 'https://parti-equinoxe.fr/programme-2027/',
    programUrl: 'https://parti-equinoxe.fr/programme-2027/',
    organization: {
      id: 'equinoxe',
      label: 'Équinoxe',
      officialUrl: 'https://parti-equinoxe.fr/',
      sourceUrl: 'https://parti-equinoxe.fr/programme-2027/',
      sourceLabel: 'Équinoxe — Programme 2027 : « Découvrez Antoine Mikolajczak, candidat Équinoxe à l’élection présidentielle de 2027. »',
    },
    proposals: [
      {
        familyCode: 'institutions-vie-politique',
        excerpt: 'Rénover la démocratie pour que les citoyens et citoyennes en soient vraiment les acteurs, et simplifier les règles pour que chacun puisse les comprendre et les respecter.',
        sourceUrl: 'https://parti-equinoxe.fr/programme-2027/',
        sourceLabel: 'Équinoxe — Programme 2027 — priorité « Décider collectivement »',
      },
      {
        familyCode: 'economie-finances-publiques',
        excerpt: 'Relocaliser les productions agricoles et industrielles, pour reprendre la main et choisir ce que l’on produit, dans le respect des limites planétaires.',
        sourceUrl: 'https://parti-equinoxe.fr/programme-2027/',
        sourceLabel: 'Équinoxe — Programme 2027 — priorité « Produire en France »',
      },
      {
        familyCode: 'sante',
        excerpt: 'Garantir à toutes et tous un accès à des soins adaptés : installations de médecins liées aux besoins prioritaires, consultations flexibles dans les zones sous-dotées, temps médical libéré.',
        sourceUrl: 'https://parti-equinoxe.fr/programme-2027/',
        sourceLabel: 'Équinoxe — Programme 2027 — priorité « Vivre en bonne santé »',
      },
    ],
  },
  {
    id: 'francis-lalanne',
    displayName: 'Francis Lalanne',
    declaredOn: '2026-08-16',
    declarationSourceUrl: 'https://dieudolalanne2027.com/conference-de-presse-au-theatre-galabru-le-22-aout-20h/',
    declarationSourceLabel: 'Dieudo Lalanne 2027 (site officiel de campagne) — « Francis Lalanne, candidat aux élections présidentielles 2027, informe la presse qu’il fera un meeting au Théâtre Galabru »',
    officialSiteUrl: 'https://dieudolalanne2027.com/',
    programUrl: 'https://dieudolalanne2027.com/programme',
    organization: {
      id: 'france-libre',
      label: 'France Libre',
      officialUrl: 'https://france-libre.fr/',
      sourceUrl: 'https://france-libre.fr/a-propos/',
      sourceLabel: 'France Libre — « À Propos de Nous : La Résistance » (Président : Francis LALANNE)',
    },
    proposals: [
      {
        familyCode: 'international-defense',
        excerpt: 'Frexit organisé : Sortie de l\'Union Européenne pour retrouver la maîtrise de nos lois et de nos frontières.',
        sourceUrl: 'https://dieudolalanne2027.com/programme',
        sourceLabel: 'Dieudo Lalanne 2027 (site de campagne) — Le Projet 2027 (1. Souveraineté !)',
      },
      {
        familyCode: 'societe-libertes',
        excerpt: 'Liberté d\'expression totale : Abrogation des lois liberticides qui musèlent le débat public.',
        sourceUrl: 'https://dieudolalanne2027.com/programme',
        sourceLabel: 'Dieudo Lalanne 2027 (site de campagne) — Le Projet 2027 (3. Liberté !)',
      },
      {
        familyCode: 'institutions-vie-politique',
        excerpt: 'RIC (Référendum d\'Initiative Citoyenne) : Inscription du RIC en toutes matières dans la Constitution. Création d’une assemblée constituante.',
        sourceUrl: 'https://dieudolalanne2027.com/programme',
        sourceLabel: 'Dieudo Lalanne 2027 (site de campagne) — Le Projet 2027 (4. Démocratie !)',
      },
      {
        familyCode: 'economie-finances-publiques',
        excerpt: 'Baisse radicale des impôts et surtout des taxes sur les carburants.',
        sourceUrl: 'https://dieudolalanne2027.com/programme',
        sourceLabel: 'Dieudo Lalanne 2027 (site de campagne) — Le Projet 2027 (5. Stop Impôts !)',
      },
    ],
  },
  {
    id: 'sylvain-pierre-durif',
    displayName: 'Sylvain-Pierre Durif',
    declaredOn: '2026-08-23',
    declarationSourceUrl: 'https://elvita2027.com/#campagne',
    declarationSourceLabel: 'elvita2027.com (site de campagne) — « La candidature de Sylvain-Pierre Durif a été annoncée le 23 août 2026 »',
    officialSiteUrl: 'https://elvita2027.com/',
    programUrl: 'https://elvita2027.com/#programme',
    organization: {
      id: 'elvita',
      label: 'ELVITA',
      officialUrl: 'https://elvita2027.com/',
      sourceUrl: 'https://elvita2027.com/',
      sourceLabel: 'elvita2027.com — « Une candidature au service d’un message de paix, portée sous la bannière du mouvement ELVITA »',
    },
    proposals: [],
  },
  {
    id: 'erwan-rohou',
    displayName: 'Erwan Rohou',
    declaredOn: '2026-09-04',
    declarationSourceUrl: 'https://les-ecologistes-mei.org/erwan-rohou-candidat-du-mei-aux-elections-presidentielles/',
    declarationSourceLabel: 'Mouvement écologiste indépendant — « Erwan ROHOU, candidat du MEI aux élections présidentielles. » (« Ce candidat sera Erwan Rohou. »)',
    officialSiteUrl: 'https://www.les-ecologistes-mei.org/',
    programUrl: 'https://les-ecologistes-mei.org/le-livre-blanc-du-mouvement-ecologiste-independant-1/',
    organization: {
      id: 'mouvement-ecologiste-independant',
      label: 'Mouvement écologiste indépendant',
      officialUrl: 'https://www.les-ecologistes-mei.org/',
      sourceUrl: 'https://les-ecologistes-mei.org/erwan-rohou-candidat-du-mei-aux-elections-presidentielles/',
      sourceLabel: 'MEI — « Erwan ROHOU, candidat du MEI aux élections présidentielles. » (membre du bureau national du MEI)',
    },
    proposals: [
      {
        familyCode: 'justice-securite',
        excerpt: 'Le Livre Blanc du Mouvement Ecologiste Indépendant propose une réforme juridique structurante : créer un Pacte juridique pour la Nature, fondé sur cinq constats et trois niveaux de transformation.',
        sourceUrl: 'https://les-ecologistes-mei.org/le-livre-blanc-du-mouvement-ecologiste-independant-1/',
        sourceLabel: 'MEI — Livre Blanc pour la Protection de l’environnement, Éléments de Programmatique Présidentielle 2027 (Le Pacte juridique pour la Nature)',
      },
      {
        familyCode: 'institutions-vie-politique',
        excerpt: 'Le Livre Blanc du Mouvement Ecologiste Indépendant propose de réarmer l’État pour qu’il redevienne un garant impartial de la protection du vivant.',
        sourceUrl: 'https://les-ecologistes-mei.org/le-livre-blanc-du-mouvement-ecologiste-independant-1/',
        sourceLabel: 'MEI — Livre Blanc pour la Protection de l’environnement, Éléments de Programmatique Présidentielle 2027 (Restaurer la confiance : une gouvernance indépendante et transparente)',
      },
      {
        familyCode: 'environnement-energie',
        excerpt: 'Le Livre Blanc du Mouvement Ecologiste Indépendant propose un programme national de restauration écologique, structuré autour de dix axes opérationnels.',
        sourceUrl: 'https://les-ecologistes-mei.org/le-livre-blanc-du-mouvement-ecologiste-independant-1/',
        sourceLabel: 'MEI — Livre Blanc pour la Protection de l’environnement, Éléments de Programmatique Présidentielle 2027 (Réparer la Nature : un programme national de restauration écologique)',
      },
    ],
  },
  {
    id: 'fabien-roussel',
    displayName: 'Fabien Roussel',
    declaredOn: '2026-09-06',
    declarationSourceUrl: 'https://www.pcf.fr/presidentielle2027_fabien_roussel_designe_candidat',
    declarationSourceLabel: 'PCF — « Élection présidentielle : Fabien Roussel désigné candidat à 72% par les communistes »',
    officialSiteUrl: 'https://www.fabienroussel2027.fr/',
    programUrl: 'https://www.fabienroussel2027.fr/pages/1rwsiNi7SAI0XvTGq0MO4N/nos-propositions',
    organization: {
      id: 'parti-communiste-francais',
      label: 'Parti communiste français',
      officialUrl: 'https://www.pcf.fr/',
      sourceUrl: 'https://www.pcf.fr/presidentielle2027_fabien_roussel_designe_candidat',
      sourceLabel: 'PCF — « Élection présidentielle : Fabien Roussel désigné candidat à 72% par les communistes »',
    },
    proposals: [],
  },
  {
    id: 'eric-zemmour',
    displayName: 'Éric Zemmour',
    declaredOn: '2026-09-17',
    declarationSourceUrl: 'https://lcp.fr/actualites/presidentielle-2027-eric-zemmour-officialise-sa-candidature-441871',
    declarationSourceLabel: 'LCP — « Présidentielle 2027: Éric Zemmour officialise sa candidature » (entretien BFMTV du 17 septembre 2026)',
    officialSiteUrl: 'https://www.ericzemmour.fr/',
    programUrl: 'https://www.ericzemmour.fr/priorites',
    organization: {
      id: 'reconquete',
      label: 'Reconquête',
      officialUrl: 'https://www.parti-reconquete.fr/',
      sourceUrl: 'https://www.parti-reconquete.fr/',
      sourceLabel: 'Reconquête — Accueil, « L’action de reconquête »',
    },
    proposals: [],
  },
  {
    id: 'olivier-becht',
    displayName: 'Olivier Becht',
    declaredOn: '2026-09-24',
    declarationSourceUrl: 'https://www.sudradio.fr/politique/olivier-becht-je-suis-candidat-a-lelection-presidentielle-et-jirai-jusquau-bout',
    declarationSourceLabel: 'Sud Radio (entretien du 11 octobre 2026) — « Je suis candidat à l’élection présidentielle et j’irai jusqu’au bout ! »',
    officialSiteUrl: 'https://becht2027.fr/',
    programUrl: 'https://becht2027.fr/projet-france/le-livre/',
    deputyLink: {
      deputyUid: 'PA642935',
      sourceUrl: 'https://becht2027.fr/olivier-becht/son-parcours/',
      sourceLabel: 'becht2027.fr — Son parcours (député de la 5e circonscription du Haut-Rhin)',
    },
    organization: {
      id: 'le-projet-france',
      label: 'Le Projet France',
      officialUrl: 'https://becht2027.fr/',
      sourceUrl: 'https://becht2027.fr/mentions-legales/',
      sourceLabel: 'becht2027.fr — Mentions légales : site édité par « le Projet France, association loi de 1901 », directeur de la publication Olivier Becht',
    },
    proposals: [],
  },
  {
    id: 'mira-markovic',
    displayName: 'Mira Markovic',
    declaredOn: '2026-10-02',
    declarationSourceUrl: 'https://parti-animaliste.fr/news/communique-de-presse/mira-markovic-representera-le-parti-animaliste-a-la-presidentielle',
    declarationSourceLabel: 'Parti animaliste (communiqué de presse du 2 octobre 2026) — « Mira Markovic représentera le Parti animaliste à la présidentielle »',
    officialSiteUrl: 'https://parti-animaliste.fr/mira-markovic-2027',
    programUrl: null,
    organization: {
      id: 'parti-animaliste',
      label: 'Parti animaliste',
      officialUrl: 'https://parti-animaliste.fr/',
      sourceUrl: 'https://parti-animaliste.fr/news/communique-de-presse/mira-markovic-representera-le-parti-animaliste-a-la-presidentielle',
      sourceLabel: 'Parti animaliste — « Mira Markovic représentera le Parti animaliste à la présidentielle » (cofondatrice, membre du Bureau national)',
    },
    proposals: [],
  },
  {
    id: 'gilles-platret',
    displayName: 'Gilles Platret',
    declaredOn: '2026-10-08',
    declarationSourceUrl: 'https://www.ici.fr/emissions/l-invite-d-ici-matin-ici-bourgogne/modeste-mais-determine-le-maire-de-chalon-sur-saone-gilles-platret-se-declare-candidat-a-la-presidentielle-6724488',
    declarationSourceLabel: 'ICI Bourgogne (entretien du 9 octobre 2026, au lendemain de sa réunion publique « Parlons de la France ») — « Êtes-vous candidat ? » « Oui »',
    officialSiteUrl: null,
    programUrl: null,
    organization: null,
    proposals: [],
  },
  {
    id: 'natacha-polony',
    displayName: 'Natacha Polony',
    declaredOn: '2026-10-14',
    declarationSourceUrl: 'https://www.npolony.fr/videos?v=tQ45aZtNEHk',
    declarationSourceLabel: 'npolony.fr (site de campagne) — « Natacha Polony - Ma déclaration de candidature à l’élection présidentielle de 2027 »',
    officialSiteUrl: 'https://natachapolony2027.fr/',
    programUrl: 'https://natachapolony2027.fr/natacha-polony/ma-vision',
    organization: {
      id: 'nous-sommes-la-france',
      label: 'Nous sommes la France',
      officialUrl: 'https://natachapolony2027.fr/',
      sourceUrl: 'https://natachapolony2027.fr/',
      sourceLabel: 'natachapolony2027.fr — « Natacha Polony 2027 | Nous sommes la France »',
    },
    proposals: [],
  },
  {
    id: 'teddy-riner',
    displayName: 'Teddy Riner',
    declaredOn: '2026-11-09',
    declarationSourceUrl: 'https://www.leparisien.fr/elections/presidentielle/presidentielle-2027-je-suis-candidat-pour-dire-quon-peut-relever-la-france-teddy-riner-se-lance-dans-la-competition-09-11-2026-36MFSFMWDFGATLM2YGR3MDF4QI.php',
    declarationSourceLabel: 'Le Parisien (entretien du 9 novembre 2026) — « Je suis candidat pour dire qu’on peut relever la France »',
    officialSiteUrl: null,
    programUrl: null,
    organization: null,
    proposals: [],
  },
]

// Extraits relevés programme par programme. Présence mot pour mot : scripts/check-candidate-sources.mjs.
const extractedProposals = JSON.parse(readFileSync(new URL('./candidates-2027-proposals.json', import.meta.url), 'utf8'))
const candidatesById = new Map(candidates.map((candidate) => [candidate.id, candidate]))
for (const { candidateId, ...proposal } of extractedProposals) {
  const candidate = candidatesById.get(candidateId)
  if (!candidate) throw new Error(`Extrait rattaché à une candidature inconnue : ${candidateId}`)
  candidate.proposals.push(proposal)
}

const SOCIAL_NETWORK = /(^|\.)(youtube\.com|youtu\.be|facebook\.com|instagram\.com|x\.com|twitter\.com|tiktok\.com|linkedin\.com|bsky\.app|linktr\.ee)$/
const hostOf = (url) => new URL(url).hostname.replace(/^www\./, '')

function isOnOfficialSite(candidate, url) {
  if (!candidate.officialSiteUrl) return false
  const site = hostOf(candidate.officialSiteUrl)
  const host = hostOf(url)
  return host === site || host.endsWith(`.${site}`)
}

// Une ancre « #page=N » désigne le même document.
const isLinkedDocument = (candidate, url) => (candidate.officialDocuments ?? []).some((document) => document.url === url.split('#')[0])

// Une source hors du site officiel fait échouer le script, y compris en --dry-run.
const violations = candidates.flatMap((candidate) => {
  const found = []
  const check = (label, url) => {
    if (!isOnOfficialSite(candidate, url) && !isLinkedDocument(candidate, url)) found.push(`${candidate.id} : ${label} hors du site officiel : ${url}`)
  }
  if (candidate.officialSiteUrl && SOCIAL_NETWORK.test(hostOf(candidate.officialSiteUrl))) {
    found.push(`${candidate.id} : un réseau social n'est pas un site officiel : ${candidate.officialSiteUrl}`)
  }
  if (candidate.programUrl) check('programUrl', candidate.programUrl)
  for (const proposal of candidate.proposals) check('extrait', proposal.sourceUrl)
  for (const document of candidate.officialDocuments ?? []) {
    if (!isOnOfficialSite(candidate, document.linkedFrom)) found.push(`${candidate.id} : document lié depuis une page hors du site officiel : ${document.linkedFrom}`)
  }
  if (candidate.deputyLink != null) {
    const link = candidate.deputyLink
    if (typeof link.deputyUid !== 'string' || link.deputyUid.trim() === '') found.push(`${candidate.id} : deputyLink.deputyUid manquant`)
    if (typeof link.sourceUrl !== 'string' || !link.sourceUrl.startsWith('https://')) found.push(`${candidate.id} : deputyLink.sourceUrl doit commencer par https://`)
    if (typeof link.sourceLabel !== 'string' || link.sourceLabel.trim() === '') found.push(`${candidate.id} : deputyLink.sourceLabel manquant`)
  }
  return found
})
if (violations.length > 0) throw new Error(`Sources refusées (README.md §8.2) :\n${violations.join('\n')}`)

// Attendre l'écriture : process.exit() tronquerait la sortie sur un pipe.
const writeAndExit = async (text) => {
  await new Promise((resolve) => process.stdout.write(text, resolve))
  process.exit(0)
}

if (options.has('--json')) await writeAndExit(`${JSON.stringify(candidates)}\n`)

const sqlText = (value) => {
  if (value == null) return 'NULL'
  const base64 = Buffer.from(String(value)).toString('base64')
  return `convert_from(decode('${base64}', 'base64'), 'UTF8')`
}

const sqlDate = (value) => (value == null ? 'NULL' : `${sqlText(value)}::date`)
const values = (row) => row.join(', ')

function insertCandidate(candidate) {
  const deputyLink = candidate.deputyLink ?? {}
  return `INSERT INTO presidential_candidates (
    id, display_name, declared_on, declaration_source_url, declaration_source_label, official_site_url, program_url,
    deputy_uid, deputy_source_url, deputy_source_label
  ) VALUES (${values([
    sqlText(candidate.id),
    sqlText(candidate.displayName),
    sqlDate(candidate.declaredOn),
    sqlText(candidate.declarationSourceUrl),
    sqlText(candidate.declarationSourceLabel),
    sqlText(candidate.officialSiteUrl),
    sqlText(candidate.programUrl),
    sqlText(deputyLink.deputyUid),
    sqlText(deputyLink.sourceUrl),
    sqlText(deputyLink.sourceLabel),
  ])})
  ON CONFLICT (id) DO UPDATE SET
    display_name = EXCLUDED.display_name,
    declared_on = EXCLUDED.declared_on,
    declaration_source_url = EXCLUDED.declaration_source_url,
    declaration_source_label = EXCLUDED.declaration_source_label,
    official_site_url = EXCLUDED.official_site_url,
    program_url = EXCLUDED.program_url,
    deputy_uid = EXCLUDED.deputy_uid,
    deputy_source_url = EXCLUDED.deputy_source_url,
    deputy_source_label = EXCLUDED.deputy_source_label,
    updated_at = NOW();`
}

function insertOrganization(candidate) {
  const organization = candidate.organization
  if (!organization) return null
  return [
    `INSERT INTO political_organizations (id, label, official_url)
     VALUES (${values([sqlText(organization.id), sqlText(organization.label), sqlText(organization.officialUrl)])})
     ON CONFLICT (id) DO UPDATE SET label = EXCLUDED.label, official_url = EXCLUDED.official_url;`,
    `INSERT INTO candidate_political_organizations (candidate_id, organization_id, source_url, source_label)
     VALUES (${values([sqlText(candidate.id), sqlText(organization.id), sqlText(organization.sourceUrl), sqlText(organization.sourceLabel)])})
     ON CONFLICT (candidate_id, organization_id) DO UPDATE SET
       source_url = EXCLUDED.source_url,
       source_label = EXCLUDED.source_label;`,
  ].join('\n')
}

function insertProposal(candidate, proposal) {
  return `INSERT INTO candidate_program_proposals (
    candidate_id, family_code, excerpt, source_url, source_label, source_published_on
  ) VALUES (${values([
    sqlText(candidate.id),
    sqlText(proposal.familyCode),
    sqlText(proposal.excerpt),
    sqlText(proposal.sourceUrl),
    sqlText(proposal.sourceLabel),
    sqlDate(proposal.sourcePublishedOn),
  ])})
  ON CONFLICT (candidate_id, family_code, excerpt, source_url) DO UPDATE SET
    source_label = EXCLUDED.source_label,
    source_published_on = EXCLUDED.source_published_on;`
}

const sql = [
  'BEGIN;',
  // Une candidature retirée est enlevée du registre : ses extraits, organisations et groupes
  // suivent par cascade. Ses extraits ne sont pas journalisés comme retirés de son programme.
  `DELETE FROM presidential_candidates WHERE id NOT IN (${values(candidates.map((candidate) => sqlText(candidate.id)))});`,
  ...candidates.map(insertCandidate),
  ...candidates.map(insertOrganization).filter(Boolean),
  // Photographie des extraits avant remplacement : la différence nette, sans source_url,
  // est enregistrée par record_candidate_proposal_changes() une fois les extraits réinsérés.
  `CREATE TEMP TABLE candidate_proposals_before ON COMMIT DROP AS SELECT candidate_id, family_code, excerpt FROM candidate_program_proposals WHERE candidate_id IN (${values(candidates.map((candidate) => sqlText(candidate.id)))});`,
  // Le script fait référence : un extrait corrigé ou retiré ne doit pas survivre en base.
  `DELETE FROM candidate_program_proposals WHERE candidate_id IN (${values(candidates.map((candidate) => sqlText(candidate.id)))});`,
  ...candidates.flatMap((candidate) => candidate.proposals.map((proposal) => insertProposal(candidate, proposal))),
  'SELECT record_candidate_proposal_changes();',
  'COMMIT;',
].join('\n\n')

if (dryRun) await writeAndExit(`${sql}\n`)

if (!useDocker && !process.env.DATABASE_URL) {
  throw new Error('DATABASE_URL est requis ; chargez .env avant d’exécuter le script.')
}

function run(command, args, input) {
  const result = spawnSync(command, args, { input, encoding: 'utf8', env: process.env })
  if (result.error) {
    throw new Error(`Impossible d’exécuter ${command} : ${result.error.message}`)
  }
  if (result.status !== 0) {
    throw new Error(result.stderr || result.stdout || `${command} a échoué`)
  }
}

// `docker compose exec -T` tronque une entrée standard de cette taille : le SQL
// passe par un fichier copié dans le conteneur.
function runInDevContainer(script) {
  const compose = ['compose', '-f', 'compose.dev.yml']
  const localDir = mkdtempSync(join(tmpdir(), 'seed-candidates-'))
  const localFile = join(localDir, 'seed.sql')
  const containerFile = '/tmp/seed-candidates-2027.sql'
  writeFileSync(localFile, script)
  try {
    run('docker', [...compose, 'cp', localFile, `postgres:${containerFile}`])
    run('docker', [...compose, 'exec', '-T', 'postgres', 'psql', '-X', '-v', 'ON_ERROR_STOP=1', '-U', 'hemicycle', '-d', 'hemicycle_dev', '-f', containerFile])
  } finally {
    rmSync(localDir, { recursive: true, force: true })
    spawnSync('docker', [...compose, 'exec', '-T', 'postgres', 'rm', '-f', containerFile])
  }
}

if (useDocker) {
  runInDevContainer(sql)
} else {
  run('psql', ['-X', '-v', 'ON_ERROR_STOP=1', process.env.DATABASE_URL], sql)
}

process.stdout.write(`Registre 2027 alimenté : ${candidates.length} candidatures et ${candidates.reduce((count, candidate) => count + candidate.proposals.length, 0)} extraits sourcés.\n`)
