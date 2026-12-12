#!/usr/bin/env node
// Récap Instagram de la semaine : titre et chiffres de la semaine, jour par jour, les textes votés sur
// l'ensemble (3 par diapo, numérotés), la grille « Qui a voté quoi » (position majoritaire publiée par
// l'Assemblée, par groupe et par texte), puis la diapo de fin, au format post (4:5) ; la diapo titre au
// format story (9:16) pour annoncer le post ; plus le texte d'accompagnement. Données : /api/semaine/{date}.
//
//   node reels/scripts/semaine.mjs                     semaine de la veille (heure de Paris)
//   node reels/scripts/semaine.mjs --date 2026-12-04   semaine (du lundi au dimanche) qui contient ce jour
//   options : --out <dossier>  --api <url>  --edge <chemin du navigateur> (ou EDGE_PATH)
//
// 10 diapos au plus. Jusqu'à 9 textes, une diapo de grille ; de 10 à 15, la grille tient sur deux diapos ;
// au-delà, les 14 premiers textes (ordre chronologique) et une ligne « Et N autres », tous listés en légende.
// Semaine sans vote sur l'ensemble : titre, jour par jour et fin seulement.
// Aucun chiffre n'est rédigé ici : tout vient de l'API. Le script ne publie rien : `prepare.mjs` (SUJET=semaine)
// dépose ses images dans Buffer.
// Écrit `post/1..N.png`, `story/1.png`, `legende.txt` et `semaine.json` (N repris dans `slides`) dans le dossier.
// Codes de sortie : 2 aucun scrutin public cette semaine, 3 texte qui déborde ou légende trop longue (à vérifier).
import fs from 'node:fs'
import path from 'node:path'
import { RACINE, arg, cap, creditLogos, json, logo, pageDe, pluriel, rendre, sigle, titreDe, tronque, veilleParis } from './commun.mjs'

/** Diapos hors textes : titre, jour par jour, fin. */
const FIXES = 3
const MAX_DIAPOS = 10
const PAR_DIAPO = 3
/** Textes par diapo de grille : au-delà, les colonnes deviennent trop étroites. */
const PAR_GRILLE = 9
/** Légende Instagram : 2 200 caractères au plus. */
const MAX_LEGENDE = 2200
/** Ordre des groupes dans la grille, de la gauche à la droite de l'hémicycle ; les autres à la suite. */
const ORDRE = ['GDR', 'LFI-NFP', 'ECOS', 'SOC', 'LIOT', 'DEM', 'EPR', 'HOR', 'DR', 'UDR', 'RN', 'NI']
/* Mentions des jours sans vote, celles de la page semaine du site (frontend/src/components/week/dayLabels.ts). */
const SANS_VOTE = { no_public_vote: 'aucun vote public', not_yet_published: 'pas encore publié' }

const demande = arg('date') ?? veilleParis()
const W = await json(`/api/semaine/${demande}`)
if (!W.totals.votes) {
  console.error(`Aucun scrutin public la semaine du ${W.monday}.`)
  process.exit(2)
}

/* ---------- 1. Données ---------- */
const jourDe = (d) => new Date(`${d}T12:00:00`)
const jourMois = (d) => jourDe(d).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er ')
const votes = W.days.filter((d) => d.state === 'voted')
const premier = votes[0].date
const dernier = votes.at(-1).date
const periode =
  premier === dernier
    ? `Le ${jourMois(premier)}`
    : `Du ${jourDe(premier).getMonth() === jourDe(dernier).getMonth() ? String(jourDe(premier).getDate()).replace(/^1$/, '1er') : jourMois(premier)} au ${jourMois(dernier)}`
const annee = jourDe(dernier).getFullYear()

/* Jours : ceux de l'API, sauf les jours à venir sans vote. */
const days = W.days
  .filter((d) => d.votes || d.state !== 'upcoming')
  .map((d) => ({
    label: `${jourDe(d.date).toLocaleDateString('fr-FR', { weekday: 'short' }).replace('.', '')} ${jourDe(d.date).getDate()}`,
    votes: d.votes,
    caption: SANS_VOTE[d.state] ?? d.state,
  }))
const enAttente = W.days.filter((d) => d.state === 'not_yet_published').map((d) => d.date)

const issue = (code) => (code === 'adopté' ? 'Adopté' : code === 'rejeté' ? 'Rejeté' : cap(code))
const decompte = (t) => [`${t.votes_for} pour`, `${t.votes_against} contre`, t.abstentions ? `${t.abstentions} abst.` : null].filter(Boolean).join(' · ')
const textes = W.final_votes.map((f, k) => ({
  i: k + 1,
  number: f.number,
  date: f.date,
  title: titreDe(f.dossier_label ?? f.text_label, f.text_label)[1],
  outcome: f.outcome_code,
  outcomeWord: issue(f.outcome_code),
  counts: decompte(f.synthesis),
  text: [cap(jourDe(f.date).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric' })), ...f.families.map((x) => x.label)].join(' · '),
  /* Position majoritaire publiée par la source (RM-02), jamais recalculée ; aucune quand nul n'a voté. */
  positions: Object.fromEntries(f.stances.filter((s) => s.share?.voters && s.majority).map((s) => [sigle(s.abbrev), s.majority])),
}))

/* Plafond de 10 diapos : jusqu'à 15 textes, tous en diapos ; au-delà, 14 et une ligne « Et N autres ». */
const max = (MAX_DIAPOS - FIXES - 2) * PAR_DIAPO
const montres = textes.length > max ? textes.slice(0, max - 1) : textes
const lignes = textes.length > max
  ? [...montres, { plus: true, title: `Et ${pluriel(textes.length - montres.length, 'autre texte voté', 'autres textes votés')} sur l'ensemble`, text: 'Liste complète en légende' }]
  : montres
const pages = Array.from({ length: Math.ceil(lignes.length / PAR_DIAPO) }, (_, k) => lignes.slice(k * PAR_DIAPO, (k + 1) * PAR_DIAPO))
const nGrilles = montres.length > PAR_GRILLE ? 2 : montres.length ? 1 : 0
const parGrille = Math.ceil(montres.length / Math.max(nGrilles, 1))
const grilles = Array.from({ length: nGrilles }, (_, k) => montres.slice(k * parGrille, (k + 1) * parGrille))
const NB_DIAPOS = FIXES + pages.length + grilles.length
if (NB_DIAPOS > MAX_DIAPOS) throw new Error(`${NB_DIAPOS} diapos, ${MAX_DIAPOS} au plus`)

/* Groupes de la grille : ceux qui ont au moins un votant sur un des textes montrés. */
const sigles = new Set(montres.flatMap((t) => Object.keys(t.positions)))
const groupes = W.groups
  .map((g) => ({ abbrev: sigle(g.abbrev), color: g.color }))
  .filter((g) => sigles.has(g.abbrev))
  .sort((a, b) => (ORDRE.indexOf(a.abbrev) + 1 || 99) - (ORDRE.indexOf(b.abbrev) + 1 || 99))
  .map((g) => ({ ...g, logo: logo(g.abbrev) }))

const t = W.totals
const pills = [
  t.adopted ? { word: pluriel(t.adopted, 'adopté', 'adoptés'), cls: 'ad' } : null,
  t.rejected ? { word: pluriel(t.rejected, 'rejeté', 'rejetés'), cls: 'rj' } : null,
  ...t.others.map((o) => ({ word: `${o.count} ${o.label}`, cls: 'nt' })),
].filter(Boolean)
const examines = pluriel(W.texts_count, 'texte examiné', 'textes examinés')
const sousTitre = textes.length
  ? `${examines}, dont ${textes.length} ${textes.length > 1 ? 'votés' : 'voté'} sur l'ensemble`
  : `${examines}, aucun vote sur l'ensemble`

const DATA = {
  periode,
  totals: { votes: t.votes, pills },
  sousTitre,
  days,
  maxDay: Math.max(...days.map((d) => d.votes)),
  pages,
  grilles,
  groups: groupes,
}

/* ---------- 2. Texte d'accompagnement (gabarit, aucun chiffre rédigé) ---------- */
function legende(longueurTitre) {
  return [
    `La semaine à l'Assemblée, ${periode.charAt(0).toLowerCase() + periode.slice(1)} ${annee} : ${pluriel(t.votes, 'scrutin public', 'scrutins publics')}${pills.length ? `, ${pills.map((p) => p.word).join(', ')}` : ''}.`,
    `${sousTitre}.`,
    '',
    ...(textes.length
      ? [
          `Votes sur l'ensemble`,
          /* Par jour : la date une fois, puis ses textes, numérotés comme sur les images. */
          ...textes.flatMap((x, k) => [
            ...(k && textes[k - 1].date === x.date ? [] : [cap(jourDe(x.date).toLocaleDateString('fr-FR', { weekday: 'long' })) + ' ' + jourMois(x.date)]),
            `${x.i}. ${tronque(x.title, longueurTitre)} — ${x.outcomeWord.toLowerCase()}, ${x.counts.replaceAll(' · ', ', ')}`,
          ]),
          '',
          `Qui a voté quoi : position majoritaire de chaque groupe, publiée par l'Assemblée nationale.`,
        ]
      : []),
    `Source : Assemblée nationale. ${W.coverage_note}`,
    `Toute la semaine : quivotequoi.org/semaine/${W.monday}`,
    'Le vote de chaque député, nom par nom : quivotequoi.org (lien en bio)',
    ...(groupes.some((g) => g.logo) ? ['', creditLogos(groupes.map((g) => g.abbrev))] : []),
  ].join('\n')
}
/* Titres raccourcis à des mots entiers tant que la légende dépasse la limite d'Instagram. */
let texte = legende(80)
for (const n of [60, 45, 30]) if (texte.length > MAX_LEGENDE) texte = legende(n)

/* ---------- 3. Rendu ---------- */
const OUT = path.resolve(arg('out') ?? path.join(RACINE, 'instagram-du-jour', `semaine-${W.monday}`))
fs.mkdirSync(path.join(OUT, 'post'), { recursive: true })
fs.mkdirSync(path.join(OUT, 'story'), { recursive: true })
fs.writeFileSync(path.join(OUT, 'legende.txt'), texte + '\n')
fs.writeFileSync(
  path.join(OUT, 'semaine.json'),
  JSON.stringify({ monday: W.monday, sunday: W.sunday, votes: t.votes, finals: textes.length, slides: NB_DIAPOS, pending: enAttente }) + '\n',
)
console.log(`Semaine du ${W.monday} : ${pluriel(t.votes, 'scrutin', 'scrutins')}, ${pluriel(textes.length, "vote sur l'ensemble", "votes sur l'ensemble")}, ${NB_DIAPOS} diapos`)
if (enAttente.length) console.warn(`Jours pas encore publiés par l'Assemblée : ${enAttente.join(', ')}`)

const fichiers = [
  ...Array.from({ length: NB_DIAPOS }, (_, i) => path.join(OUT, 'post', `${i + 1}.png`)),
  path.join(OUT, 'story', '1.png'),
]
const alertes = await rendre(pageDe('gabarit-semaine.html', DATA), fichiers)
if (texte.length > MAX_LEGENDE) alertes.push(`légende de ${texte.length} caractères, ${MAX_LEGENDE} au plus`)
console.log(`Images et légende écrites dans ${OUT}`)
if (alertes.length) {
  console.warn('À vérifier :\n- ' + alertes.join('\n- '))
  process.exitCode = 3
}
