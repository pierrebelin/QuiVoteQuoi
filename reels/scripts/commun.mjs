// Outils communs aux carrousels Instagram : le quotidien (`carrousel.mjs`) et le récap de la semaine (`semaine.mjs`).
// Arguments, API publique, logos des groupes et leurs crédits, découpe des libellés officiels, assemblage d'un
// gabarit (styles et helpers de `gabarit-commun.css` et `gabarit-commun.js`) et rendu dans un navigateur sans écran.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

export const ICI = path.dirname(fileURLToPath(import.meta.url))
export const RACINE = path.resolve(ICI, '../..')

export const arg = (nom) => {
  const i = process.argv.indexOf(`--${nom}`)
  return i > 0 ? process.argv[i + 1] : undefined
}
export const API = (arg('api') ?? 'https://quivotequoi.org').replace(/\/$/, '')
export const EDGE =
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

export const json = async (url) => {
  const r = await fetch(API + url)
  if (!r.ok) throw new Error(`${url} : HTTP ${r.status}`)
  return r.json()
}

/* Veille du jour à Paris, quel que soit le fuseau de la machine (le runner est en UTC). */
export const veilleParis = () => {
  const jour = new Date(`${new Intl.DateTimeFormat('en-CA', { timeZone: 'Europe/Paris' }).format(new Date())}T12:00:00Z`)
  jour.setUTCDate(jour.getUTCDate() - 1)
  return jour.toISOString().slice(0, 10)
}

export const pluriel = (n, s, p) => `${n} ${n > 1 ? p : s}`
export const cap = (s) => s.charAt(0).toUpperCase() + s.slice(1)
/* Libellé long : coupé après un mot entier. */
export const tronque = (t, n = 80) => (!t || t.length <= n ? t : t.slice(0, n).replace(/\s+\S*$/, '') + '…')

/* « Proposition de loi visant à faciliter… » → étiquette « Proposition de loi », titre « Faciliter… » :
   simple découpe du libellé officiel, aucun mot ajouté. */
export const titreDe = (dossier, subject) => {
  if (!dossier) return [null, cap(subject.replace(/\s*\([^)]*\)\.?$/, '').replace(/\.$/, ''))]
  const m = dossier.match(/^((?:Proposition|Projet) de loi(?: organique| constitutionnelle)?) (?:visant|tendant) à (.+)$/i)
  return m ? [m[1], cap(m[2])] : [null, dossier]
}

/* Un même groupe porte deux sigles selon la route : UDDPLR dans /api/semaine, UDR dans /api/scrutins.
   Les images et la légende affichent le sigle des fiches de scrutin. */
const SIGLES = { UDDPLR: 'UDR' }
export const sigle = (abbrev) => SIGLES[abbrev] ?? abbrev

/* Logos des groupes, ceux du site (frontend/src/content/logos.ts, Wikimedia Commons) ; NI n'en a pas. */
const LOGOS = {
  RN: 'groupe-rn.svg', EPR: 'groupe-epr.png', 'LFI-NFP': 'lfi.svg', SOC: 'parti-socialiste.svg',
  DR: 'groupe-dr.png', ECOS: 'groupe-ecos.webp', DEM: 'modem.svg', HOR: 'horizons.svg',
  LIOT: 'groupe-liot.png', GDR: 'groupe-gdr.svg', UDR: 'udr.svg',
}
/* Logos sous licence CC BY / BY-SA : crédit dû dans la légende (licence, auteur), comme sur le site. */
export const CREDITS = {
  EPR: 'CC BY 4.0, Ensemble pour la République',
  DR: 'CC BY-SA 4.0, La Droite Républicaine',
  ECOS: 'CC BY 3.0, auteur inconnu',
  LIOT: 'CC BY-SA 3.0, groupe LIOT',
  GDR: 'CC BY-SA 4.0, groupe GDR',
}
const MIME = { '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp' }
export function logo(abbrev) {
  const nom = LOGOS[sigle(abbrev)]
  const file = nom && path.join(RACINE, 'frontend', 'public', 'logos', nom)
  if (!file || !fs.existsSync(file)) return null
  return `data:${MIME[path.extname(file)]};base64,${fs.readFileSync(file).toString('base64')}`
}
/* Ligne de crédit de la légende, pour les groupes dont le logo figure sur une image. */
export function creditLogos(sigles) {
  const dus = [...new Set(sigles.map(sigle))].filter((a) => logo(a) && CREDITS[a]).map((a) => `${a} (${CREDITS[a]})`)
  return `Logos des groupes : Wikimedia Commons${dus.length ? ` ; ${dus.join(', ')}` : ''}`
}

/* Page HTML du gabarit, styles et helpers communs inclus, données injectées. */
export function pageDe(gabarit, data) {
  return fs
    .readFileSync(path.join(ICI, gabarit), 'utf8')
    .replace('/*COMMUN_CSS*/', () => fs.readFileSync(path.join(ICI, 'gabarit-commun.css'), 'utf8'))
    .replace('/*COMMUN_JS*/', () => fs.readFileSync(path.join(ICI, 'gabarit-commun.js'), 'utf8'))
    // `<` échappé : un texte libre (sujet de commit) contenant `</script>` fermerait le script de la page.
    .replace('/*DATA*/', () => JSON.stringify(data).replace(/</g, '\\u003c'))
}

/**
 * Rend la page dans un navigateur sans écran (CDP, WebSocket natif de Node 22) : `window.ajuster()` d'abord,
 * puis une capture par diapo `.sl` de `#post` puis de `#story`, écrite dans `fichiers[i]`. Renvoie les alertes
 * de débordement de `ajuster()`. `fichiers` peut être une fonction du nombre de diapos rendues (post et story),
 * pour un gabarit qui découpe ses diapos dans `ajuster()`, à la mesure du texte.
 */
export async function rendre(html, fichiers) {
  if (!EDGE) throw new Error('Navigateur introuvable : passer --edge <chemin de msedge.exe ou chrome>')
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'qvq-carrousel-'))
  const page = path.join(tmp, 'page.html')
  fs.writeFileSync(page, html)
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
      `document.fonts.ready.then(()=>Promise.all(["900 100px 'Inter Tight'","800 34px 'Inter Tight'","800 30px Inter","700 30px Inter"].map(f=>document.fonts.load(f)))).then(()=>document.fonts.check("900 100px 'Inter Tight'"))`,
    )
    if (!polices) console.warn('Attention : police Inter Tight non chargée (réseau ?)')
    const alertes = await js('window.ajuster()')
    const boites = await js(
      `[...document.querySelectorAll('#post .sl, #story .sl')].map(e=>{const b=e.getBoundingClientRect();return [b.left+scrollX,b.top+scrollY,b.width,b.height]})`,
    )
    const chemins = typeof fichiers === 'function' ? fichiers(boites.length) : fichiers
    if (boites.length !== chemins.length) throw new Error(`${boites.length} diapos rendues, ${chemins.length} attendues`)
    for (const [i, [x, y, w, h]] of boites.entries()) {
      const { data } = await cdp('Page.captureScreenshot', {
        format: 'png',
        captureBeyondViewport: true,
        clip: { x, y, width: w, height: h, scale: 1 },
      })
      fs.writeFileSync(chemins[i], Buffer.from(data, 'base64'))
    }
    ws.close()
    return alertes
  } finally {
    nav.kill()
    // Le navigateur garde son profil verrouillé un instant après l'arrêt.
    await new Promise((r) => nav.once('exit', r).once('error', r) && setTimeout(r, 3000))
    try {
      fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 })
    } catch {}
  }
}

/* ---------- Heure de Paris, quel que soit le fuseau de la machine ---------- */
export const parisDate = (instant) => new Intl.DateTimeFormat('en-CA', { timeZone: 'Europe/Paris' }).format(instant)
export const parisHour = (instant) =>
  Number(new Intl.DateTimeFormat('en-GB', { timeZone: 'Europe/Paris', hour: '2-digit', hourCycle: 'h23' }).format(instant))

/** `hour` h `minute` à Paris le jour donné, en instant UTC. */
export function parisTime(date, hour, minute = 0) {
  const time = `${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}:00`
  for (const offset of ['+01:00', '+02:00']) {
    const instant = new Date(`${date}T${time}${offset}`)
    if (parisDate(instant) === date && parisHour(instant) === hour) return instant
  }
  throw new Error(`${hour} h ${minute} introuvable à Paris pour ${date}`)
}

/** Le jour `date` (AAAA-MM-JJ) décalé de `days` jours. */
export function shiftDay(date, days) {
  const day = new Date(`${date}T12:00:00Z`)
  day.setUTCDate(day.getUTCDate() + days)
  return day.toISOString().slice(0, 10)
}
