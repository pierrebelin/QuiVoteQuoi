#!/usr/bin/env node
// Carrousel Instagram du jour : 5 diapos sur le scrutin retenu, plus « comprendre le vote » (exposé de l'amendement, explications de vote, quand ils existent) et 0 à 2 diapos « votes du jour »
// (les autres textes votés ce jour-là, en format court), avant la diapo finale, au format post (4:5), la diapo titre au format story (9:16) pour annoncer le post,
// plus le texte d'accompagnement, à partir de l'API publique.
//
//   node reels/scripts/carrousel.mjs                     scrutin de la veille (heure de Paris) avec le plus de votants
//   node reels/scripts/carrousel.mjs --date 2026-12-03   même règle pour ce jour-là
//   node reels/scripts/carrousel.mjs --scrutin 10345     un scrutin donné (numéro ou uid)
//   options : --out <dossier>  --api <url>  --edge <chemin du navigateur> (ou EDGE_PATH)
//
// Règle du choix (README §2) : le plus de votants, égalité départagée par le plus petit numéro.
// Aucun chiffre n'est rédigé ici : tout vient de l'API. Le script ne publie rien : la chaîne
// du jour (`prepare.mjs`) dépose ses images dans Buffer.
// Écrit `post/1..N.png`, `story/1.png` (N de 5 à 8, repris dans `scrutin.json`), `legende.txt` et `scrutin.json` dans le dossier.
// Codes de sortie : 2 aucun scrutin ce jour-là, 3 texte qui déborde (images à vérifier).
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const ICI = path.dirname(fileURLToPath(import.meta.url))
const RACINE = path.resolve(ICI, '../..')
const arg = (nom) => {
  const i = process.argv.indexOf(`--${nom}`)
  return i > 0 ? process.argv[i + 1] : undefined
}
const API = (arg('api') ?? 'https://quivotequoi.org').replace(/\/$/, '')
const EDGE =
  arg('edge') ??
  process.env.EDGE_PATH ??
  [
    'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
    'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
    'C:/Program Files/Google/Chrome/Application/chrome.exe',
    '/usr/bin/google-chrome',
    '/usr/bin/google-chrome-stable',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ].find((p) => fs.existsSync(p))

const json = async (url) => {
  const r = await fetch(API + url)
  if (!r.ok) throw new Error(`${url} : HTTP ${r.status}`)
  return r.json()
}
/* Veille du jour à Paris, quel que soit le fuseau de la machine (le runner est en UTC). */
const veilleParis = () => {
  const jour = new Date(`${new Intl.DateTimeFormat('en-CA', { timeZone: 'Europe/Paris' }).format(new Date())}T12:00:00Z`)
  jour.setUTCDate(jour.getUTCDate() - 1)
  return jour.toISOString().slice(0, 10)
}

/* Parcourt la liste (du plus récent au plus ancien) tant que `garder` le demande. */
async function parcourir(continuer) {
  for (let offset = 0; ; offset += 100) {
    const page = await json(`/api/scrutins?limit=100&offset=${offset}`)
    for (const s of page.scrutins) if (!continuer(s)) return
    if (page.scrutins.length < 100) return
  }
}

/* ---------- 1. Choix du scrutin ---------- */
const votants = (s) => s.tally.votes_for + s.tally.votes_against + s.tally.abstentions
let entree
let duJour = []
const demande = arg('scrutin')
if (demande) {
  const num = demande.replace(/^VTANR5L\d+V/, '')
  await parcourir((s) => {
    if (s.number === num) entree = s
    return !entree && Number(s.number) > Number(num)
  })
  if (!entree) throw new Error(`Scrutin ${demande} introuvable dans la liste`)
} else {
  const jour = arg('date') ?? veilleParis()
  let dernier
  await parcourir((s) => {
    dernier ??= s.date
    if (s.date === jour) duJour.push(s)
    return s.date >= jour
  })
  if (!duJour.length) {
    console.error(`Aucun scrutin le ${jour}. Dernier jour de vote : ${dernier}. Relancer avec --date ou --scrutin.`)
    process.exit(2)
  }
  duJour.sort((a, b) => votants(b) - votants(a) || Number(a.number) - Number(b.number))
  entree = duJour[0]
  console.log(`${duJour.length} scrutins le ${jour} ; retenu n° ${entree.number} (${votants(entree)} votants)`)
}
const d = await json(`/api/scrutins/${entree.uid}`)
/* Avec --scrutin, les autres votes du même jour pour les diapos « votes du jour ». */
if (demande) await parcourir((s) => (s.date === d.date && duJour.push(s), s.date >= d.date))

/* ---------- 2. Données des diapos ---------- */
const plan = {}
for (const [, n, x, y] of fs
  .readFileSync(path.join(RACINE, 'frontend/src/components/planHemicycle.ts'), 'utf8')
  .matchAll(/^\s*(\d+): \[([\d.]+), ([\d.]+)\]/gm))
  plan[n] = [Number(x), Number(y)]

const position = new Map()
let offPlan = 0
for (const g of d.groups)
  for (const v of g.votes) {
    if (v.seat != null && plan[v.seat]) position.set(String(v.seat), v.position)
    else offPlan++
  }
const seats = Object.entries(plan)
  .map(([n, [x, y]]) => [x, y, position.get(n) ?? null])
  .sort((a, b) => a[0] - b[0])

const t = d.synthesis.tally
const tally = { for: t.votes_for, against: t.votes_against, abst: t.abstentions, nv: t.not_voting }
/* Logos des groupes, ceux du site (frontend/src/content/logos.ts, Wikimedia Commons) ; NI n'en a pas. */
const LOGOS = {
  RN: 'groupe-rn.svg', EPR: 'groupe-epr.png', 'LFI-NFP': 'lfi.svg', SOC: 'parti-socialiste.svg',
  DR: 'groupe-dr.png', ECOS: 'groupe-ecos.webp', DEM: 'modem.svg', HOR: 'horizons.svg',
  LIOT: 'groupe-liot.png', GDR: 'groupe-gdr.svg', UDR: 'udr.svg', UDDPLR: 'udr.svg',
}
/* Logos sous licence CC BY / BY-SA : crédit dû dans la légende (licence, auteur), comme sur le site. */
const CREDITS = {
  EPR: 'CC BY 4.0, Ensemble pour la République',
  DR: 'CC BY-SA 4.0, La Droite Républicaine',
  ECOS: 'CC BY 3.0, auteur inconnu',
  LIOT: 'CC BY-SA 3.0, groupe LIOT',
  GDR: 'CC BY-SA 4.0, groupe GDR',
}
const MIME = { '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp' }
function logo(abbrev) {
  const file = LOGOS[abbrev] && path.join(ICI, '..', '..', 'frontend', 'public', 'logos', LOGOS[abbrev])
  if (!file || !fs.existsSync(file)) return null
  return `data:${MIME[path.extname(file)]};base64,${fs.readFileSync(file).toString('base64')}`
}
const groups = d.groups.map((g) => ({
  abbrev: g.abbrev ?? g.label ?? 'Sans groupe',
  logo: logo(g.abbrev),
  color: g.color ?? null,
  for: g.tally.votes_for,
  against: g.tally.votes_against,
  abst: g.tally.abstentions,
  nv: g.tally.not_voting,
}))

const dateVote = new Date(`${d.date}T12:00:00`)
const jourMois = dateVote.toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er ')
const dossier = d.dossier_label ?? d.source_dossier_label
const pluriel = (n, s, p) => `${n} ${n > 1 ? p : s}`
const cap = (s) => s.charAt(0).toUpperCase() + s.slice(1)
/* « Proposition de loi visant à faciliter… » → étiquette « Proposition de loi », titre « Faciliter… » :
   simple découpe du libellé officiel, aucun mot ajouté. */
const titreDe = (dossier, subject) => {
  if (!dossier) return [null, cap(subject.replace(/\s*\([^)]*\)\.?$/, '').replace(/\.$/, ''))]
  const m = dossier.match(/^((?:Proposition|Projet) de loi(?: organique| constitutionnelle)?) (?:visant|tendant) à (.+)$/i)
  return m ? [m[1], cap(m[2])] : [null, dossier]
}
const [kindLabel, title] = titreDe(dossier, d.subject)

const court = entree.short_label ?? `Scrutin n° ${d.number}`
const am = court.match(/^(Amendement n° \S+?),?\s+(.+)$/)
const famille = d.families?.map((f) => f.label).join(', ')
const item = am ? am[1] : court
const itemSub = [am?.[2], famille].filter(Boolean).join(' · ') || null
const issue = (code, libelle) => {
  const e = /^(motion|proposition|résolution|déclaration)/i.test(libelle) ? 'e' : ''
  return code === 'adopté' ? `Adopté${e}` : code === 'rejeté' ? `Rejeté${e}` : cap(code)
}
const outcomeWord = issue(d.outcome_code, item)

/* Votes du jour : un texte (dossier) par ligne, le plus suivi d'abord ; 3 lignes par diapo, 2 diapos au plus. */
const PAR_DIAPO = 3
const MAX_LIGNES = 2 * PAR_DIAPO
const pillDe = (code, mot) => ({ word: mot, cls: code === 'adopté' ? 'ad' : code === 'rejeté' ? 'rj' : 'nt' })
const compte = (t) =>
  [`${t.votes_for} pour`, `${t.votes_against} contre`, t.abstentions ? `${t.abstentions} abst.` : null].filter(Boolean).join(' · ')
const textes = new Map()
for (const s of duJour) {
  const cle = s.dossier_uid ?? s.source_dossier_uid ?? `scrutin:${s.uid}`
  if (!textes.has(cle)) textes.set(cle, [])
  textes.get(cle).push(s)
}
let lignes = [...textes.values()]
  .sort((a, b) => Math.max(...b.map(votants)) - Math.max(...a.map(votants)))
  .flatMap((ss, texte) => {
    const s0 = ss[0]
    const titre = titreDe(s0.dossier_label ?? s0.source_dossier_label, s0.subject)[1]
    const ensemble = ss.find((s) => /^Vote sur l'ensemble/i.test(s.short_label ?? ''))
    if (ensemble)
      return {
        texte,
        title: titre,
        pill: pillDe(ensemble.outcome_code, `Texte ${issue(ensemble.outcome_code, 'texte').toLowerCase()}`),
        counts: compte(ensemble.tally),
        text: ss.length > 1 ? `Vote sur l'ensemble, après ${pluriel(ss.length - 1, 'autre scrutin', 'autres scrutins')}` : null,
        scrutins: ss.length,
      }
    /* Un ou deux scrutins sans vote d'ensemble : chacun sa ligne (deux motions de censure, par exemple). */
    if (ss.length <= 2)
      return ss.map((s) => {
        const libelle = cap(s.short_label ?? `Scrutin n° ${s.number}`)
        return { texte, title: titre, pill: pillDe(s.outcome_code, issue(s.outcome_code, libelle)), counts: compte(s.tally), text: libelle, scrutins: 1 }
      })
    const nb = (code) => ss.filter((s) => s.outcome_code === code).length
    const parts = [
      nb('adopté') && pluriel(nb('adopté'), 'adopté', 'adoptés'),
      nb('rejeté') && pluriel(nb('rejeté'), 'rejeté', 'rejetés'),
    ].filter(Boolean)
    return { texte, title: titre, pill: null, counts: null, text: `${pluriel(ss.length, 'scrutin', 'scrutins')} : ${parts.join(', ')}`, scrutins: ss.length }
  })
if (lignes.length > MAX_LIGNES) {
  const reste = lignes.slice(MAX_LIGNES - 1)
  const n = reste.reduce((t, l) => t + l.scrutins, 0)
  const autres = new Set(reste.map((l) => l.texte)).size
  lignes = [
    ...lignes.slice(0, MAX_LIGNES - 1),
    { title: `Et ${pluriel(autres, 'autre texte', 'autres textes')}`, pill: null, counts: null, text: `${pluriel(n, 'scrutin', 'scrutins')}, le détail sur quivotequoi.org` },
  ]
}
/* Un seul scrutin ce jour-là : rien à résumer de plus. */
/* ---------- Comprendre le vote : uniquement des textes publiés, cités et attribués ---------- */
const aplat = (t) => t.replace(/\s+/g, ' ').trim()
/* L'exposé sommaire de l'amendement voté, tel que son auteur l'a écrit. */
const amdt = d.cited?.find((c) => c.amendment?.summary || c.amendment?.summary_preview)?.amendment
const amendement = amdt
  ? {
      text: aplat(amdt.summary ?? amdt.summary_preview),
      target: amdt.target_title && !/^visant/i.test(amdt.target_title) ? cap(amdt.target_title.toLowerCase()) : null,
      author: [amdt.author_name, amdt.author_group_abbrev && `(${amdt.author_group_abbrev})`].filter(Boolean).join(' '),
      cosign: amdt.cosignatory_count ?? 0,
    }
  : null
/* Explications de vote en séance : un orateur par position (pour, contre, abstention), 3 au plus. */
const sigle = new Map([...d.groups, ...(d.explanations?.groups_without_speaker ?? [])].map((g) => [g.group_uid, g.abbrev]))
const orateurs = d.explanations?.state === 'explained' ? d.explanations.items.filter((i) => i.text || i.preview) : []
const explications = ['for', 'against', 'abstention']
  .map((p) => orateurs.find((i) => i.speaker_position === p))
  .filter(Boolean)
  .concat(orateurs)
  .filter((i, k, a) => a.indexOf(i) === k)
  .slice(0, 3)
  .map((i) => ({ position: i.speaker_position, name: i.speaker_name, group: sigle.get(i.group_uid) ?? null, text: aplat(i.text ?? i.preview) }))
/* Mentions de la diapo du résultat : la majorité requise d'une motion de censure, la suite du texte. */
const notes = [
  d.ballot_type_code === 'MOC' && d.synthesis.required ? `Il fallait ${d.synthesis.required} voix pour l'adopter` : null,
  d.law_progress?.answer?.sentence ? `Et le texte ? ${d.law_progress.answer.sentence}` : null,
].filter(Boolean)
const extras = (amendement ? 1 : 0) + (explications.length ? 1 : 0)
/* 8 diapos au plus : les « votes du jour » cèdent la place aux diapos « comprendre le vote ». */
const pages = (duJour.length > 1 ? Array.from({ length: Math.ceil(lignes.length / PAR_DIAPO) }, (_, k) => lignes.slice(k * PAR_DIAPO, (k + 1) * PAR_DIAPO)) : []).slice(0, 3 - extras)
const NB_DIAPOS = 5 + extras + pages.length

const DATA = {
  number: d.number,
  dateLabel: `Voté le ${jourMois}`,
  kindLabel,
  title,
  item,
  itemSub,
  outcome: d.outcome_code,
  outcomeWord,
  tally,
  voters: d.synthesis.voters,
  seats,
  offPlan,
  groups,
  amendement,
  explications,
  notes,
  day: {
    label: `Le ${jourMois} à l'Assemblée`,
    title: `${pluriel(duJour.length, 'scrutin', 'scrutins')}`,
    pages,
  },
}

/* ---------- 3. Texte d'accompagnement (gabarit, aucun chiffre rédigé) ---------- */
const parPosition = (cle) =>
  groups
    .filter((g) => g[cle] > 0)
    .sort((a, b) => b[cle] - a[cle])
    .map((g) => `${g.abbrev} ${g[cle]}`)
    .join(', ')
const lignesGroupes = [
  ['Pour', 'for'],
  ['Contre', 'against'],
  ['Abstention', 'abst'],
]
  .filter(([, c]) => tally[c] > 0)
  .map(([l, c]) => `${l} : ${parPosition(c)}`)
/* Libellé long : coupé après un mot entier. */
const court80 = (t) => (!t || t.length <= 80 ? t : t.slice(0, 80).replace(/\s+\S*$/, '') + '…')
/* Une puce par texte, ses scrutins à la suite quand il en a plusieurs lignes. */
const puces = []
for (const l of lignes) {
  const detail = [l.pill?.word, l.counts, l.pill && l.scrutins === 1 ? court80(l.text) : l.pill ? null : l.text].filter(Boolean).join(', ')
  const prec = puces.at(-1)
  if (prec && l.texte !== undefined && prec.texte === l.texte) prec.details.push(detail)
  else puces.push({ texte: l.texte, title: court80(l.title), details: [detail] })
}
const legende = [
  `${kindLabel ? kindLabel + ' : ' : ''}${title}`,
  '',
  `${court}. Vote du ${jourMois} ${dateVote.getFullYear()} : ${outcomeWord.toLowerCase()}, ${pluriel(tally.for, 'voix', 'voix')} pour, ${tally.against} contre${tally.abst ? `, ${pluriel(tally.abst, 'abstention', 'abstentions')}` : ''}. ${pluriel(d.synthesis.voters, 'député a pris', 'députés ont pris')} part au vote.`,
  '',
  'Par groupe',
  ...lignesGroupes,
  '',
  `Source : Assemblée nationale, scrutin n° ${d.number}`,
  d.official_url,
  ...notes.map((n) => n.replace(/^Il fallait (\d+) voix pour l'adopter$/, 'Il fallait $1 voix pour adopter la motion.')),
  ...(amendement ? ['', `L'amendement, selon son exposé sommaire : « ${court80(amendement.text)} »`] : []),
  '',
  ...(pages.length
    ? [
        `Aussi le ${jourMois} (${pluriel(duJour.length, 'scrutin', 'scrutins')})`,
        ...puces.map((p) => `• ${p.title} — ${p.details.join(' ; ')}`),
        '',
      ]
    : []),
  'Le vote de chaque député, nom par nom : quivotequoi.org (lien en bio)',
  ...(() => {
    const dus = groups.filter((g) => g.logo && CREDITS[g.abbrev] && g.for + g.against + g.abst > 0).map((g) => `${g.abbrev} (${CREDITS[g.abbrev]})`)
    return [, `Logos des groupes : Wikimedia Commons${dus.length ? ` ; ${dus.join(', ')}` : ''}`]
  })(),
].join('\n')

/* ---------- 4. Rendu ---------- */
const OUT = path.resolve(arg('out') ?? path.join(RACINE, 'instagram-du-jour', `${d.date}-scrutin-${d.number}`))
fs.mkdirSync(path.join(OUT, 'post'), { recursive: true })
fs.mkdirSync(path.join(OUT, 'story'), { recursive: true })
fs.writeFileSync(path.join(OUT, 'legende.txt'), legende + '\n')
fs.writeFileSync(path.join(OUT, 'scrutin.json'), JSON.stringify({ uid: entree.uid, number: d.number, date: d.date, slides: NB_DIAPOS }) + '\n')

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'qvq-carrousel-'))
const page = path.join(tmp, 'page.html')
fs.writeFileSync(
  page,
  fs.readFileSync(path.join(ICI, 'gabarit.html'), 'utf8').replace('/*DATA*/', () => JSON.stringify(DATA)),
)
if (!EDGE) throw new Error('Navigateur introuvable : passer --edge <chemin de msedge.exe ou chrome>')
const port = 9300 + Math.floor(Math.random() * 500)
const nav = spawn(
  EDGE,
  ['--headless=new', `--remote-debugging-port=${port}`, `--user-data-dir=${path.join(tmp, 'profil')}`,
    '--hide-scrollbars', '--no-first-run', '--window-size=1200,2100',
    // Runner GitHub (Ubuntu 24.04) : le bac à sable de Chrome y est refusé ; la page rendue est la nôtre.
    ...(process.env.CI ? ['--no-sandbox'] : []),
    'about:blank'],
  { stdio: 'ignore' },
)
try {
  let cible
  for (let k = 0; k < 60 && !cible; k++) {
    await new Promise((r) => setTimeout(r, 300))
    try {
      cible = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((x) => x.type === 'page')
    } catch {}
  }
  if (!cible) throw new Error('Le navigateur headless ne répond pas')
  const ws = new WebSocket(cible.webSocketDebuggerUrl)
  await new Promise((r) => ws.addEventListener('open', r, { once: true }))
  let id = 0
  const attentes = new Map()
  ws.addEventListener('message', (e) => {
    const m = JSON.parse(e.data)
    if (m.id && attentes.has(m.id)) {
      const { ok, ko } = attentes.get(m.id)
      attentes.delete(m.id)
      m.error ? ko(new Error(JSON.stringify(m.error))) : ok(m.result)
    }
  })
  const cdp = (method, params = {}) =>
    new Promise((ok, ko) => {
      const n = ++id
      attentes.set(n, { ok, ko })
      ws.send(JSON.stringify({ id: n, method, params }))
    })
  const js = async (expression) => {
    const r = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails).slice(0, 800))
    return r.result.value
  }
  await cdp('Page.enable')
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1080, height: 1920, deviceScaleFactor: 1, mobile: false })
  await cdp('Page.navigate', { url: pathToFileURL(page).href })
  for (let k = 0; k < 100 && !(await js('document.readyState==="complete" && !!window.ajuster').catch(() => false)); k++)
    await new Promise((r) => setTimeout(r, 200))
  const polices = await js(
    `document.fonts.ready.then(()=>Promise.all(["900 100px 'Inter Tight'","800 30px Inter","700 30px Inter"].map(f=>document.fonts.load(f)))).then(()=>document.fonts.check("900 100px 'Inter Tight'"))`,
  )
  if (!polices) console.warn('Attention : police Inter Tight non chargée (réseau ?)')
  const alertes = await js('window.ajuster()')
  const boites = await js(
    `[...document.querySelectorAll('#post .sl, #story .sl')].map(e=>{const b=e.getBoundingClientRect();return [b.left+scrollX,b.top+scrollY,b.width,b.height]})`,
  )
  for (const [i, [x, y, w, h]] of boites.entries()) {
    const { data } = await cdp('Page.captureScreenshot', {
      format: 'png',
      captureBeyondViewport: true,
      clip: { x, y, width: w, height: h, scale: 1 },
    })
    const f = i < NB_DIAPOS ? path.join(OUT, 'post', `${i + 1}.png`) : path.join(OUT, 'story', '1.png')
    fs.writeFileSync(f, Buffer.from(data, 'base64'))
  }
  ws.close()
  console.log(`Images et légende écrites dans ${OUT}`)
  if (alertes.length) {
    console.warn('À vérifier :\n- ' + alertes.join('\n- '))
    process.exitCode = 3
  }
} finally {
  nav.kill()
  // Le navigateur garde son profil verrouillé un instant après l'arrêt.
  await new Promise((r) => nav.once('exit', r).once('error', r) && setTimeout(r, 3000))
  try {
    fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 })
  } catch {}
}
