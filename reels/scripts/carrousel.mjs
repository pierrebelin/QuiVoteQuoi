#!/usr/bin/env node
// Carrousel Instagram du jour : 5 diapos au format post (4:5) et au format story (9:16),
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
// Écrit `post/1..5.png`, `story/1..5.png`, `legende.txt` et `scrutin.json` dans le dossier.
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
let entree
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
  const duJour = []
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
  const votants = (s) => s.tally.votes_for + s.tally.votes_against + s.tally.abstentions
  duJour.sort((a, b) => votants(b) - votants(a) || Number(a.number) - Number(b.number))
  entree = duJour[0]
  console.log(`${duJour.length} scrutins le ${jour} ; retenu n° ${entree.number} (${votants(entree)} votants)`)
}
const d = await json(`/api/scrutins/${entree.uid}`)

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
const groups = d.groups.map((g) => ({
  abbrev: g.abbrev ?? g.label ?? 'Sans groupe',
  for: g.tally.votes_for,
  against: g.tally.votes_against,
  abst: g.tally.abstentions,
  nv: g.tally.not_voting,
}))

const dateVote = new Date(`${d.date}T12:00:00`)
const jourMois = dateVote.toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er ')
const dossier = d.dossier_label ?? d.source_dossier_label
const cap = (s) => s.charAt(0).toUpperCase() + s.slice(1)
let kindLabel = null
let title
if (dossier) {
  // « Proposition de loi visant à faciliter… » → étiquette « Proposition de loi », titre « Faciliter… » :
  // simple découpe du libellé officiel, aucun mot ajouté.
  const m = dossier.match(/^((?:Proposition|Projet) de loi(?: organique| constitutionnelle)?) (?:visant|tendant) à (.+)$/i)
  if (m) [kindLabel, title] = [m[1], cap(m[2])]
  else title = dossier
} else title = cap(d.subject.replace(/\s*\([^)]*\)\.?$/, '').replace(/\.$/, ''))

const court = entree.short_label ?? `Scrutin n° ${d.number}`
const am = court.match(/^(Amendement n° \S+?),?\s+(.+)$/)
const famille = d.families?.map((f) => f.label).join(', ')
const item = am ? am[1] : court
const itemSub = [am?.[2], famille].filter(Boolean).join(' · ') || null
const feminin = /^(motion|proposition|résolution|déclaration)/i.test(item)
const outcomeWord =
  d.outcome_code === 'adopté' ? `Adopté${feminin ? 'e' : ''}` : d.outcome_code === 'rejeté' ? `Rejeté${feminin ? 'e' : ''}` : cap(d.outcome_code)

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
}

/* ---------- 3. Texte d'accompagnement (gabarit, aucun chiffre rédigé) ---------- */
const parPosition = (cle) =>
  groups
    .filter((g) => g[cle] > 0)
    .sort((a, b) => b[cle] - a[cle])
    .map((g) => `${g.abbrev} ${g[cle]}`)
    .join(', ')
const pluriel = (n, s, p) => `${n} ${n > 1 ? p : s}`
const lignesGroupes = [
  ['Pour', 'for'],
  ['Contre', 'against'],
  ['Abstention', 'abst'],
]
  .filter(([, c]) => tally[c] > 0)
  .map(([l, c]) => `${l} : ${parPosition(c)}`)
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
  '',
  'Le vote de chaque député, nom par nom : quivotequoi.org (lien en bio)',
].join('\n')

/* ---------- 4. Rendu ---------- */
const OUT = path.resolve(arg('out') ?? path.join(RACINE, 'instagram-du-jour', `${d.date}-scrutin-${d.number}`))
fs.mkdirSync(path.join(OUT, 'post'), { recursive: true })
fs.mkdirSync(path.join(OUT, 'story'), { recursive: true })
fs.writeFileSync(path.join(OUT, 'legende.txt'), legende + '\n')
fs.writeFileSync(path.join(OUT, 'scrutin.json'), JSON.stringify({ uid: entree.uid, number: d.number, date: d.date }) + '\n')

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
    const f = path.join(OUT, i < 5 ? 'post' : 'story', `${(i % 5) + 1}.png`)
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
