#!/usr/bin/env node
// Post Instagram du lundi : ce qui a changé la semaine passée, lu dans les commits arrivés sur `main`
// (LUNDI-PLAN-F1). Les changements des programmes d'abord (commits `feat` et `fix` de scope `candidats`) ;
// s'il n'y en a aucun, ceux du site (commits `feat` des scopes visibles par le visiteur). Chaque changement est
// le sujet du commit repris mot pour mot, sans son préfixe `type(scope):` ni son `(#n)` final : rien n'est
// rédigé ici (exception nommée au README §2). Diapo titre, diapos de liste (4 changements chacune), fin, au
// format post (4:5) ; la diapo titre au format story (9:16) ; plus le texte d'accompagnement.
//
//   node reels/scripts/changements.mjs                     semaine de la veille (heure de Paris)
//   node reels/scripts/changements.mjs --date 2026-12-13   semaine (du lundi au dimanche) qui contient ce jour
//   options : --out <dossier>  --ref <branche, origin/main par défaut>  --edge <chemin du navigateur> (ou EDGE_PATH)
//
// Un commit compte à son arrivée sur la branche : la semaine va du dernier commit de premier parent avant le
// lundi 0 h au dernier avant le lundi suivant 0 h, heure de Paris ; chaque commit est daté par la fusion qui l'a amené.
// Diapos de liste remplies à la mesure du texte, 10 diapos au plus : au-delà, la dernière finit par « Et N autres », tous en légende
// tant qu'elle tient dans la limite d'Instagram, sinon la légende finit elle aussi par « Et N autres ».
// Le script ne publie rien : `prepare.mjs` (SUJET=lundi) dépose ses images dans Buffer.
// Écrit `post/1..N.png`, `story/1.png`, `legende.txt` et `changements.json` (N repris dans `slides`) dans le dossier.
// Codes de sortie : 2 aucun changement retenu cette semaine, 3 texte qui déborde d'une diapo (à vérifier).
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { RACINE, arg, cap, pageDe, parisDate, parisTime, pluriel, rendre, shiftDay, veilleParis } from './commun.mjs'

/** Diapos de liste au plus (10 diapos avec le titre et la fin) ; le gabarit les remplit à la mesure du texte. */
const MAX_PAGES = 8
/** Légende Instagram : 2 200 caractères au plus. */
const MAX_LEGENDE = 2200
/** Scopes des programmes (`feat` et `fix`), puis du site (`feat` seulement) ; tout autre scope est exclu. */
const PROGRAMMES = ['candidats']
const SITE = ['dossiers', 'accueil', 'semaine', 'design', 'themes', 'deputes']
/** Sujet conventionnel : `type(scope1,scope2)!: texte`. Un sujet hors convention n'est jamais retenu. */
const CONVENTION = /^(feat|fix)(?:\(([^)]+)\))?!?: (.+)$/

/* ---------- 1. Commits de la semaine ---------- */
const demande = arg('date') ?? veilleParis()
const ref = arg('ref') ?? 'origin/main'
const lundi = shiftDay(demande, -((new Date(`${demande}T12:00:00Z`).getUTCDay() + 6) % 7))
const dimanche = shiftDay(lundi, 6)
const git = (...args) => execFileSync('git', args, { cwd: RACINE, encoding: 'utf8' }).trim()

/** Dernier commit de premier parent de `ref` avant `jour` 0 h à Paris ; '' s'il n'y en a pas. */
const borne = (jour) => git('rev-list', '-1', '--first-parent', `--before=${parisTime(jour, 0).toISOString()}`, ref)

/** Commits de `range` sans les fusions, du plus ancien au plus récent : `{ hash, subject, reverts }`. */
function journal(range, ...options) {
  return git('log', ...options, '--reverse', '--format=%H%x1f%P%x1f%cI%x1f%s%x1f%b%x1e', range)
    .split('\x1e')
    .map((bloc) => bloc.trim())
    .filter(Boolean)
    .map((bloc) => {
      const [hash, parents, quand, subject, body] = bloc.split('\x1f')
      /* `git revert`, en ligne de commande ou par le bouton de GitHub, écrit « This reverts commit <sha>. ». */
      const reverts = /This reverts commit ([0-9a-f]{7,40})/.exec(body ?? '')?.[1] ?? null
      return { hash, parents: parents.split(' ').filter(Boolean), quand, subject, reverts }
    })
}

/**
 * Commits sans merge arrivés sur `ref` du lundi au dimanche, dans l'ordre d'arrivée : `{ hash, via, date, subject,
 * reverts }`. Chaque commit est daté (heure de Paris) par le commit de premier parent qui l'a amené sur la branche,
 * `via` : la fusion de sa PR, pas le jour où il a été écrit sur sa branche.
 */
function commitsDeLaSemaine() {
  const debut = borne(lundi)
  const fin = borne(shiftDay(lundi, 7))
  if (!fin || fin === debut) return []
  return journal(debut ? `${debut}..${fin}` : fin, '--first-parent').flatMap((arrivee) => {
    const date = parisDate(new Date(arrivee.quand))
    const [premier, ...autres] = arrivee.parents
    if (!autres.length) return [{ ...arrivee, via: arrivee.hash, date }]
    return journal(`${premier}..${arrivee.hash}`, '--no-merges').map((c) => ({ ...c, via: arrivee.hash, date }))
  })
}

/** Sujet de commit → texte publié : préfixe et `(#n)` final retirés, majuscule initiale ; rien d'autre. */
const texteDe = (texte) => cap(texte.replace(/\s*\(#\d+\)$/, '').trim())

/**
 * Commits de la semaine moins ceux qu'un revert de la même semaine annule, désigné par son « This reverts commit
 * <sha> » : un commit, ou une fusion de PR (bouton « Revert » de GitHub), dont tous les commits sont alors retirés.
 */
function sansAnnules(commits) {
  const vise = (sha) => (c) => c.hash.startsWith(sha) || c.via.startsWith(sha)
  const annules = commits.map((c) => c.reverts).filter(Boolean)
  return commits.filter((c) => !annules.some((sha) => vise(sha)(c)))
}

/** Programmes s'il y en a, sinon site ; doublons (même texte) gardés une fois, à leur première date. */
function retenus(commits) {
  const lus = sansAnnules(commits)
    .map((c) => ({ ...c, m: CONVENTION.exec(c.subject) }))
    .filter((c) => c.m)
    .map((c) => ({ date: c.date, type: c.m[1], scopes: (c.m[2] ?? '').split(',').map((s) => s.trim()), text: texteDe(c.m[3]) }))
  const unique = (liste) => liste.filter((c, k) => liste.findIndex((x) => x.text === c.text) === k)
  const programmes = unique(lus.filter((c) => c.scopes.some((s) => PROGRAMMES.includes(s))))
  if (programmes.length) return { kind: 'programmes', items: programmes }
  return { kind: 'site', items: unique(lus.filter((c) => c.type === 'feat' && c.scopes.some((s) => SITE.includes(s)))) }
}

const { kind, items } = retenus(commitsDeLaSemaine())
if (!items.length) {
  console.error(`Aucun changement retenu la semaine du ${lundi} (${ref}).`)
  process.exit(2)
}

/* ---------- 2. Diapos ---------- */
const jourDe = (d) => new Date(`${d}T12:00:00`)
const jourMois = (d) => jourDe(d).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er ')
const periode = `Du ${jourDe(lundi).getMonth() === jourDe(dimanche).getMonth() ? String(jourDe(lundi).getDate()).replace(/^1$/, '1er') : jourMois(lundi)} au ${jourMois(dimanche)}`
const annee = jourDe(dimanche).getFullYear()
const sur = kind === 'programmes' ? 'sur les programmes' : 'sur le site'
const quand = (d) => cap(jourDe(d).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' }))

const lignesTout = items.map((c, k) => ({ i: k + 1, text: c.text, when: quand(c.date) }))

/* Le gabarit répartit les lignes sur les diapos à la mesure de leur hauteur, 8 diapos de liste au plus ; au-delà,
   la dernière finit par « Et N autres », liste complète en légende. */
const DATA = { periode, sur, count: items.length, countWord: items.length > 1 ? 'changements' : 'changement', rows: lignesTout, maxPages: MAX_PAGES }

/* ---------- 3. Texte d'accompagnement (gabarit ; chaque changement est le sujet d'un commit) ---------- */
function legende(montres) {
  const reste = lignesTout.length - montres
  return [
    `Ce qui a changé ${sur}, ${periode.charAt(0).toLowerCase() + periode.slice(1)} ${annee} : ${pluriel(items.length, 'changement', 'changements')}.`,
    '',
    ...lignesTout.slice(0, montres).map((l) => `${l.i}. ${l.text} (${l.when.toLowerCase()})`),
    ...(reste ? [`Et ${pluriel(reste, 'autre changement', 'autres changements')}.`] : []),
    '',
    'Chaque ligne reprend mot pour mot le journal des modifications du site.',
    kind === 'programmes'
      ? 'Les programmes des candidats, thème par thème : quivotequoi.org/candidats-2027'
      : 'Le vote de chaque député, nom par nom : quivotequoi.org (lien en bio)',
  ].join('\n')
}
/* Liste raccourcie par la fin tant que la légende dépasse la limite d'Instagram : un lundi n'est jamais sans post pour ça. */
let montres = lignesTout.length
let texte = legende(montres)
while (texte.length > MAX_LEGENDE && montres > 1) texte = legende(--montres)

/* ---------- 4. Rendu ---------- */
const OUT = path.resolve(arg('out') ?? path.join(RACINE, 'instagram-du-jour', `changements-${lundi}`))
fs.mkdirSync(path.join(OUT, 'post'), { recursive: true })
fs.mkdirSync(path.join(OUT, 'story'), { recursive: true })
fs.writeFileSync(path.join(OUT, 'legende.txt'), texte + '\n')

/* Nombre de diapos connu au rendu seulement : toutes les diapos post, puis la story. */
let NB_DIAPOS = 0
const fichiers = (n) => {
  NB_DIAPOS = n - 1
  return [...Array.from({ length: NB_DIAPOS }, (_, i) => path.join(OUT, 'post', `${i + 1}.png`)), path.join(OUT, 'story', '1.png')]
}
const alertes = await rendre(pageDe('gabarit-changements.html', DATA), fichiers)
fs.writeFileSync(
  path.join(OUT, 'changements.json'),
  JSON.stringify({ monday: lundi, sunday: dimanche, kind, count: items.length, slides: NB_DIAPOS }) + '\n',
)
console.log(`Semaine du ${lundi} : ${pluriel(items.length, 'changement', 'changements')} ${sur}, ${NB_DIAPOS} diapos`)
console.log(`Images et légende écrites dans ${OUT}`)
if (alertes.length) {
  console.warn('À vérifier :\n- ' + alertes.join('\n- '))
  process.exitCode = 3
}
