// Publication Instagram : le carrousel du scrutin de la veille et une story qui l'annonce (SUJET=jour, défaut),
// ou le récap de la semaine et sa story, le samedi (SUJET=semaine, voir plus bas).
// Porte horaire → posts Buffer du jour → retrait des brouillons périmés → images de la
// Release `reel-<date>` réutilisées, ou rendues (`scripts/carrousel.mjs`) puis ajoutées →
// posts manquants, programmés pour 18 h : Buffer les publie seul, l'éditeur peut les
// corriger ou les retenir d'ici là.
//
// Sujet : le scrutin de la veille (heure de Paris) qui a réuni le plus de votants,
// égalité départagée par le plus petit numéro (README §2). Un carrousel de 5 à 8 images 4:5
// (5 sur le scrutin, puis les autres votes du jour en format court) à 18 h, puis une seule story,
// la diapo titre en 9:16 qui annonce le post, quelques minutes après. Jour sans scrutin la veille : rien n'est publié, sans alerte.
// Depuis le 09/12/2026 la chaîne ne produit plus de Reel vidéo ordinaire ; la Release garde son nom
// `reel-<date>` pour l'idempotence des posts déjà déposés.
//
// Réel d'essai (SUJET=jour, REEL-ESSAI-PLAN-F2), les lundis, mercredis et vendredis : après le carrousel et la
// story, et même quand ils sont déjà déposés, le scrutin que choisit `GET /api/reels/essai/<date>` (meilleur score
// d'intérêt depuis le jour de réel précédent) est rendu en vidéo (Remotion, composition `VotesEssai`, sans voix,
// musique `piste.mp3`), ajouté à la Release du jour et déposé en réel d'essai jamais partagé aux abonnés à 18 h 30,
// étiquette `reel-essai`.
// Ses erreurs sont captées à part : le carrousel n'en dépend jamais, l'alerte reste ouverte tant qu'il est en échec.
// Toute erreur, dont un texte qui déborde d'une diapo, ouvre ou commente l'issue `reels`.
//
// SUJET=semaine : le récap de la semaine de la veille (`scripts/semaine.mjs`), 3 à 10 images programmées
// pour 10 h et sa story à 10 h 05, dans la Release `semaine-<date>`, étiquettes `post-semaine` et
// `story-semaine` ; même chaîne pour le reste (idempotence, plafond, alerte, remplacer). Semaine sans
// scrutin public : rien n'est publié, sans alerte.
//
// SUJET=lundi (LUNDI-PLAN-F1) : le post des changements, le lundi seulement (un autre jour, sortie sans rien
// faire ni alerter) : les changements arrivés sur `main` la semaine de la veille (`scripts/changements.mjs`),
// programmes d'abord, sinon site, chacun le sujet d'un commit repris mot pour mot ; programmé pour 18 h comme
// le post du jour, story 5 minutes après, Release `lundi-<date>`, étiquettes `post-changements` et
// `story-changements`. Semaine sans changement retenu : rien n'est publié, sans alerte. Ne ferme jamais l'alerte.
//
// Environnement : PUBLIC_BASE_URL, BUFFER_API_KEY, BUFFER_INSTAGRAM_CHANNEL_ID, GH_TOKEN,
// GITHUB_REPOSITORY ; REEL_DATE (jour de publication AAAA-MM-JJ, aujourd'hui à Paris par
// défaut), SUJET (jour, semaine ou lundi), DRY_RUN=true, MANUAL=true (workflow_dispatch), REPLACE=true (remplacer les posts du jour pas encore partis) ; EDGE_PATH, navigateur du rendu.
// En exécution à blanc sans BUFFER_API_KEY (essai local), Buffer n'est pas lu : tout est à déposer.

import { execFileSync } from 'node:child_process'
import { appendFileSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { bufferClient } from './buffer.mjs'
import { parisDate, parisHour, parisTime, shiftDay } from './commun.mjs'

const SCRIPTS = dirname(fileURLToPath(import.meta.url))
const OUT = join(SCRIPTS, '..', 'out')

/** Statuts Buffer d'un post du jour déjà pris en charge : rien à redéposer. */
const HANDLED_STATUSES = ['draft', 'scheduled', 'sending', 'sent', 'error']
/** Plafond de posts programmés par canal (Plafond de Buffer). */
const SCHEDULED_CAP = 10
const ALERT_LABEL = 'reels'
/** Étiquette Buffer du carrousel. */
const POST_TAG = 'post'
/** Étiquette Buffer de la story. */
const STORY_TAG = 'story'
/** La story part quelques minutes après le carrousel qu'elle annonce. */
const STORY_DELAY_MINUTES = 5
/** Étiquette des anciens Reels : seulement pour retirer leurs brouillons périmés. */
const LEGACY_REEL_TAG = 'reel'
/** Étiquette Buffer du réel d'essai : unicité du jour (RM-10). */
const TRIAL_TAG = 'reel-essai'
/** Réel d'essai programmé à 18 h 30 à Paris ; aucun passé cette heure (RM-08, RM-14). */
const TRIAL_HOUR = 18
const TRIAL_MINUTE = 30
/** Jours de réel d'essai : lundi, mercredi, vendredi (`getUTCDay`, RM-04). */
const TRIAL_WEEKDAYS = [1, 3, 5]
/** Marque, dans l'issue d'alerte, d'un dépôt en essai refusé : plus aucun essai ce jour-là (RM-09). */
const trialRefusedMark = (date) => `<!-- reel-essai-refuse ${date} -->`
/**
 * Marque, dans l'issue d'alerte, d'un post des changements en échec ce jour-là : le post du jour, qui tourne juste
 * après dans le même passage, ne ferme pas l'alerte tant qu'elle porte cette marque.
 */
const mondayFailedMark = (date) => `<!-- lundi-echec ${date} -->`
const REELS = join(SCRIPTS, '..')

const env = process.env

/**
 * Les deux sujets. `gate` : heure de Paris avant laquelle un passage programmé ne fait rien ; `due` : heure de
 * publication ; `minSlides` : images d'un rendu complet ; `kind` : étiquettes Buffer `post-<kind>` et
 * `story-<kind>` ; `lookup` : étiquettes qui retrouvent les posts déjà déposés (le quotidien garde `post` et
 * `story`, que portent aussi ses posts d'avant le 09/12/2026) ; `release` : préfixe de la Release du jour.
 */
const SUBJECTS = {
  jour: {
    // Carrousel : 5 diapos sur le scrutin, plus 0 à 3 (comprendre le vote, votes du jour), 8 au plus.
    // Premier passage programmé utile à 12 h 17 à Paris : la passe d'ingestion de minuit couvre déjà la veille,
    // et les passages suivants, jusqu'à 16 h 17 l'hiver, rattrapent un cron que GitHub retarde ou saute avant 18 h.
    generator: 'carrousel.mjs', meta: 'scrutin.json', out: 'carrousel', release: 'reel', kind: 'scrutin',
    gate: 12, due: 18, minSlides: 5, lookup: { post: POST_TAG, story: STORY_TAG }, label: 'carrousel du jour',
    intro: (voteDate) => `scrutin du ${voteDate}`,
    nothing: (voteDate) => `aucun scrutin le ${voteDate}`,
    what: (meta) => `scrutin n° ${meta.number} du ${meta.date}`,
    releaseTitle: (date) => `Carrousel du ${date}`,
    releaseNotes: (meta) => `Scrutin n° ${meta.number} du ${meta.date}`,
    alertSuffix: '',
    closesAlert: true,
  },
  semaine: {
    // Récap : titre, jour par jour et fin, plus les textes votés sur l'ensemble et leur grille, 10 diapos au plus.
    // Préparé à partir de 8 h 30, après la passe d'ingestion de 8 h 07 qui couvre la séance du vendredi.
    generator: 'semaine.mjs', meta: 'semaine.json', out: 'semaine', release: 'semaine', kind: 'semaine',
    gate: 8, due: 10, minSlides: 3, lookup: { post: `${POST_TAG}-semaine`, story: `${STORY_TAG}-semaine` }, label: 'récap de la semaine',
    intro: (voteDate) => `récap de la semaine qui contient le ${voteDate}`,
    nothing: (voteDate) => `aucun scrutin la semaine qui contient le ${voteDate}`,
    what: (meta) => `semaine du ${meta.monday}, ${meta.slides} images`,
    releaseTitle: (date) => `Récap de la semaine du ${date}`,
    releaseNotes: (meta) => `Semaine du ${meta.monday}`,
    alertSuffix: ' (récap de la semaine)',
    closesAlert: true,
  },
  lundi: {
    // Post du lundi (LUNDI-PLAN-F1) : les changements arrivés sur `main` la semaine de la veille, programmes
    // d'abord, sinon site ; titre, 1 à 8 diapos de liste, fin. Même heure que le post du jour. Ne ferme jamais
    // l'alerte `reels`, partagée avec le post du jour et le réel d'essai du même lundi : le prochain post du jour la ferme.
    generator: 'changements.mjs', meta: 'changements.json', out: 'changements', release: 'lundi', kind: 'changements',
    gate: 12, due: 18, minSlides: 3, lookup: { post: `${POST_TAG}-changements`, story: `${STORY_TAG}-changements` }, label: 'post des changements',
    intro: (voteDate) => `changements de la semaine qui contient le ${voteDate}`,
    nothing: (voteDate) => `aucun changement retenu la semaine qui contient le ${voteDate}`,
    what: (meta) => `${meta.count} changement(s) ${meta.kind === 'programmes' ? 'sur les programmes' : 'sur le site'}, ${meta.slides} images`,
    releaseTitle: (date) => `Changements, post du ${date}`,
    releaseNotes: (meta) => `Changements de la semaine du ${meta.monday} (${meta.kind})`,
    alertSuffix: ' (post des changements)',
    closesAlert: false,
  },
}
const subjectName = env.SUJET || 'jour'
const subject = SUBJECTS[subjectName]
const dryRun = env.DRY_RUN === 'true'
const manual = env.MANUAL === 'true'
/** REPLACE=true (à la main) : retire le carrousel et les stories du jour pas encore partis, puis rend et dépose à neuf. */
const replace = env.REPLACE === 'true'
const base = (env.PUBLIC_BASE_URL ?? '').replace(/\/$/, '')

const log = (message) => console.log(message)
let step = 'démarrage'

/* ------------------------------------------------------------ heure de Paris */

// parisDate, parisHour, parisTime, shiftDay : dans `commun.mjs`, partagés avec `changements.mjs`.

/* ------------------------------------------------------------------ GitHub */

function gh(args, options = {}) {
  return execFileSync('gh', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], ...options })
}

function openAlert() {
  const found = gh(['issue', 'list', '--label', ALERT_LABEL, '--state', 'open', '--json', 'number', '--jq', '.[0].number // empty'])
  return found.trim() || null
}

/** Ouvre ou commente l'issue `reels`, comme `freshness.yml`. */
function alert(body) {
  log(`ALERTE : ${body}`)
  if (dryRun) return
  gh(['label', 'create', ALERT_LABEL, '--force', '--description', 'Publication Instagram du jour non déposée'])
  const existing = openAlert()
  if (existing) gh(['issue', 'comment', existing, '--body', body])
  else gh(['issue', 'create', '--label', ALERT_LABEL, '--title', 'Publication Instagram du jour non déposée', '--body', body])
}

function closeAlert(date) {
  if (dryRun) return
  const existing = openAlert()
  if (!existing) return
  gh(['issue', 'comment', existing, '--body', `Publication du ${date} préparée : retour à la normale.`])
  gh(['issue', 'close', existing])
}

/** L'issue d'alerte ouverte porte `mark`, dans son texte ou un commentaire. */
function alertMentions(mark) {
  const existing = openAlert()
  if (dryRun || !existing) return false
  return gh(['issue', 'view', existing, '--json', 'body,comments', '--jq', '[.body, .comments[].body] | join("\\n")']).includes(mark)
}

const releaseTag = (date) => `${subject.release}-${date}`

/**
 * Post préparé pour `date` : un de ses médias vient de la Release du jour. La date de
 * publication ne suffit pas : un post de la veille reporté au jour (26/11/2026) passait
 * pour celui du jour.
 */
const preparedFor = (date) => (post) =>
  (post.assets ?? []).some((asset) => asset.source?.includes(`/releases/download/${releaseTag(date)}/`))

/** Posts du jour réellement préparés pour `date` ; les autres sont signalés et ignorés. */
function keepPreparedFor(date, posts, kind) {
  const kept = posts.filter(preparedFor(date))
  for (const post of posts.filter((post) => !kept.includes(post))) {
    log(`${kind} ${post.id} programmé ce jour mais hors de la Release ${releaseTag(date)} : ignoré.`)
  }
  return kept
}

/**
 * Marque de rendu, heure UTC `HHMMSS` du passage, dans le nom de chaque fichier
 * rendu : un nouveau rendu du même jour obtient une adresse neuve. Buffer met en
 * cache vignettes et médias par adresse : un fichier remplacé sous le même nom
 * resterait affiché, voire publié, dans sa version précédente.
 */
const renderStamp = new Date().toISOString().slice(11, 19).replaceAll(':', '')
const POST_IMAGE_NAME = /^post-(\d{4}-\d{2}-\d{2})(?:-(\d{6}))?-(\d{2})\.png$/
const STORY_IMAGE_NAME = /^story-(\d{4}-\d{2}-\d{2})(?:-(\d{6}))?-(\d{2})\.png$/
const CAPTION_NAME = /^legende-(\d{4}-\d{2}-\d{2})(?:-(\d{6}))?()\.txt$/
const slideName = (prefix, date, index) => `${prefix}-${date}-${renderStamp}-${String(index).padStart(2, '0')}.png`
const captionName = (date) => `legende-${date}-${renderStamp}.txt`
const assetUrl = (date, name) => `https://github.com/${env.GITHUB_REPOSITORY}/releases/download/${releaseTag(date)}/${name}`

/** Fichiers de la Release du jour ; `null` si elle n'existe pas. */
function releaseAssets(date) {
  try {
    return gh(['release', 'view', releaseTag(date), '--json', 'assets', '--jq', '.assets[].name']).split('\n').filter(Boolean)
  } catch {
    return null
  }
}

/** Fichiers du jour d'un même rendu, par marque : `Map<stamp, [{ name, index }]>`. */
function rendersOf(assets, date, pattern) {
  const byStamp = new Map()
  for (const name of assets) {
    const match = pattern.exec(name)
    if (match?.[1] !== date) continue
    const files = byStamp.get(match[2] ?? '') ?? []
    files.push({ name, index: match[3] })
    byStamp.set(match[2] ?? '', files)
  }
  for (const files of byStamp.values()) files.sort((a, b) => a.index.localeCompare(b.index))
  return byStamp
}

/** Ajoute des fichiers à la Release du jour, créée au besoin. */
function uploadToRelease(date, files, notes) {
  if (releaseAssets(date) === null) {
    const title = subject.releaseTitle(date)
    gh(['release', 'create', releaseTag(date), ...files, '--title', title, '--notes', notes, '--latest=false'])
  } else {
    gh(['release', 'upload', releaseTag(date), ...files, '--clobber'])
  }
}

/* ------------------------------------------------------------------ images */

/**
 * Rendu complet le plus récent de la Release : N diapos post, la diapo story n° 1 et la
 * légende de la même marque. La légende est relue de la Release : un nouveau passage
 * reprend exactement le carrousel déjà rendu.
 */
function reusableRender(date) {
  const assets = releaseAssets(date) ?? []
  const posts = rendersOf(assets, date, POST_IMAGE_NAME)
  const stories = rendersOf(assets, date, STORY_IMAGE_NAME)
  const captions = rendersOf(assets, date, CAPTION_NAME)
  const stamp = [...posts.keys()]
    .filter((key) => posts.get(key).length >= subject.minSlides && stories.get(key)?.[0]?.index === '01' && captions.has(key))
    .sort()
    .at(-1)
  if (stamp === undefined) return null
  const caption = gh(['release', 'download', releaseTag(date), '--pattern', captions.get(stamp)[0].name, '--output', '-'])
  return {
    postUrls: posts.get(stamp).map((file) => assetUrl(date, file.name)),
    storyUrl: assetUrl(date, stories.get(stamp)[0].name),
    caption: caption.trim(),
    scrutin: null,
  }
}

/**
 * Rend le carrousel du scrutin de la veille (`scripts/carrousel.mjs`) ou le récap de la semaine de la veille
 * (`scripts/semaine.mjs`) ; `null` si aucun scrutin ce jour-là ou cette semaine. Un texte qui déborde arrête la chaîne : rien ne part
 * sans que l'éditeur ait vu l'image.
 */
function renderCarousel(date, voteDate) {
  const dir = join(OUT, `${subject.out}-${date}`)
  rmSync(dir, { recursive: true, force: true })
  try {
    execFileSync(process.execPath, [join(SCRIPTS, subject.generator), '--date', voteDate, '--out', dir, '--api', base], { stdio: 'inherit' })
  } catch (error) {
    if (error.status === 2) return null
    if (error.status === 3) throw new Error(`texte trop long pour une diapo, images à vérifier dans l'artefact du run`)
    throw error
  }
  const scrutin = JSON.parse(readFileSync(join(dir, subject.meta), 'utf8'))
  const slides = scrutin.slides ?? subject.minSlides
  const files = []
  const slide = (folder, index) => {
    const named = join(dir, folder, slideName(folder, date, index))
    renameSync(join(dir, folder, `${index}.png`), named)
    files.push(named)
  }
  for (let index = 1; index <= slides; index++) slide('post', index)
  slide('story', 1)
  const captionFile = join(dir, captionName(date))
  renameSync(join(dir, 'legende.txt'), captionFile)
  files.push(captionFile)
  const caption = readFileSync(captionFile, 'utf8').trim()
  if (dryRun) log(`Images : Release sautée (exécution à blanc), images en artefact du run.`)
  else uploadToRelease(date, files, subject.releaseNotes(scrutin))
  const urls = (prefix) => Array.from({ length: slides }, (_, i) => assetUrl(date, slideName(prefix, date, i + 1)))
  return { postUrls: urls('post'), storyUrl: assetUrl(date, slideName('story', date, 1)), caption, scrutin }
}

function journal(line) {
  log(line)
  if (env.GITHUB_STEP_SUMMARY) appendFileSync(env.GITHUB_STEP_SUMMARY, `${line}\n`)
}

/* ------------------------------------------------------------ réel d'essai */

async function api(path) {
  const response = await fetch(`${base}${path}`)
  if (!response.ok) throw new Error(`${path} : le site a répondu ${response.status}`)
  return response.json()
}

const TRIAL_VIDEO_NAME = /^reel-essai-(\d{4}-\d{2}-\d{2})-(\d{6})\.mp4$/
const trialVideoName = (date) => `reel-essai-${date}-${renderStamp}.mp4`

/** Vidéo d'essai du jour déjà dans la Release (rendu d'un passage précédent), la plus récente ; `null` sinon. */
function reusableTrialVideo(date) {
  const names = (releaseAssets(date) ?? []).filter((name) => TRIAL_VIDEO_NAME.exec(name)?.[1] === date).sort()
  return names.length ? assetUrl(date, names.at(-1)) : null
}

const capitalize = (text) => text.charAt(0).toUpperCase() + text.slice(1)
const lowerFirst = (text) => text.charAt(0).toLowerCase() + text.slice(1)

/** Intitulé du jour du vote, « Mardi 9 décembre », comme l'accroche du carrousel. */
const voteDayLabel = (voteDate) =>
  capitalize(new Intl.DateTimeFormat('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', timeZone: 'UTC' }).format(new Date(`${voteDate}T12:00:00Z`)))

/**
 * Propriétés de `VotesEssai` : le détail publié du scrutin retenu, mis au format du Reel de votes
 * (scrutin le plus suivi, sans période ni votes sur l'ensemble). Aucun chiffre n'est recalculé (RM-11).
 */
function trialProps(detail, voteDate) {
  const tally = detail.synthesis.tally
  const nulls = { last_success_at: null, reason: null, empty_week_note: null, reconstructed_note: null, totals: null }
  return {
    reel: {
      status: 'ready',
      kind: 'veille',
      ...nulls,
      period: { from: voteDate, to: voteDate, label: voteDayLabel(voteDate) },
      due_at: '',
      days: [],
      final_votes: [],
      most_followed: {
        uid: detail.uid,
        number: detail.number,
        date: detail.date,
        subject: detail.subject,
        outcome_label: detail.outcome_label,
        tally: { votes_for: tally.votes_for, votes_against: tally.votes_against, abstentions: tally.abstentions },
      },
      programmes: [],
      site_news: null,
      theme: null,
      caption: null,
      link_path: null,
      tags: [],
    },
    details: { [detail.uid]: detail },
    themeLabels: {},
    site: new URL(base).host,
    capture: null,
    audio: existsSync(join(REELS, 'public', 'piste.mp3')),
    trial: true,
  }
}

/** Légende du réel : le texte voté, le résultat tel que publié, « Assemblée nationale » (CU-01 étape 5). */
function trialCaption(detail, voteDate) {
  const tally = detail.synthesis.tally
  const named = capitalize(detail.dossier_label ?? detail.subject)
  // Une motion de censure porte le nom du texte visé : la légende dit d'abord que c'est une motion.
  const text = detail.ballot_type_code === 'MOC' ? `Motion de censure : ${lowerFirst(named)}` : named
  const counts = `${tally.votes_for} pour, ${tally.votes_against} contre${tally.abstentions ? `, ${tally.abstentions} abstention${tally.abstentions > 1 ? 's' : ''}` : ''}`
  return [
    text,
    '',
    // L'annonce publiée nomme déjà l'Assemblée (« L'Assemblée nationale n'a pas adopté »).
    `${voteDayLabel(voteDate)} : ${lowerFirst(detail.synthesis.announcement || detail.outcome_label)}, ${counts}.${
      detail.ballot_type_code === 'MOC' && detail.synthesis.required ? ` Il fallait ${detail.synthesis.required} voix pour adopter la motion.` : ''
    }`,
    '',
    `Source : Assemblée nationale, scrutin n° ${detail.number}`,
    detail.official_url,
  ].join('\n')
}

/** Rend la vidéo du scrutin ; son chemin local. */
function renderTrialVideo(date, detail, voteDate) {
  mkdirSync(OUT, { recursive: true })
  const propsFile = join(OUT, `props-essai-${date}.json`)
  writeFileSync(propsFile, JSON.stringify(trialProps(detail, voteDate)))
  const output = join(OUT, trialVideoName(date))
  log(`Rendu VotesEssai → ${output}`)
  execFileSync('npx', ['remotion', 'render', 'src/index.ts', 'VotesEssai', output, `--props=${propsFile}`], {
    cwd: REELS,
    stdio: 'inherit',
    shell: process.platform === 'win32',
  })
  return output
}

/**
 * Réel d'essai du jour (CU-01), après le carrousel et la story. Rend `true` s'il est en échec (rendu, dépôt
 * refusé, plafond) : l'alerte reste alors ouverte (RM-15). Aucun réel à faire n'est pas un échec.
 */
async function trialReel({ buffer, organizationId, knownTags, channelId, date, offline, todayTagged }) {
  const fail = (message, mark = '') => {
    alert(`Réel d'essai du ${date} non déposé, étape « ${step} » : ${message}. Le carrousel et la story n'en dépendent pas.${mark ? `\n\n${mark}` : ''}`)
    return true
  }
  if (!TRIAL_WEEKDAYS.includes(new Date(`${date}T12:00:00Z`).getUTCDay())) {
    log(`Pas de réel d'essai ce jour : seulement les lundis, mercredis et vendredis (RM-04).`)
    return false
  }
  const due = parisTime(date, TRIAL_HOUR, TRIAL_MINUTE)
  const late = due.getTime() <= Date.now()

  step = "réel d'essai déjà déposé"
  const todays = offline ? [] : await todayTagged(TRIAL_TAG, "Réel d'essai")
  if (todays.length && !replace) {
    log(`Réel d'essai du jour déjà déposé (${todays.map((post) => `${post.id}, ${post.status}`).join(' ; ')}).`)
    return false
  }
  if (alertMentions(trialRefusedMark(date))) {
    log(`Réel d'essai refusé plus tôt ce jour : aucun nouvel essai (RM-09).`)
    return true
  }
  if (late) {
    log(`Passé ${TRIAL_HOUR} h ${TRIAL_MINUTE} à Paris : aucun réel d'essai aujourd'hui (RM-14).`)
    return false
  }
  if (todays.length) {
    step = "remplacement du réel d'essai"
    const gone = todays.filter((post) => !['draft', 'scheduled'].includes(post.status))
    if (gone.length) {
      log(`Remplacement du réel d'essai refusé : déjà parti ou en cours (${gone.map((p) => p.status).join(', ')}).`)
      return false
    }
    for (const post of todays) {
      if (dryRun) log(`Remplacement : réel d'essai ${post.id} serait retiré (exécution à blanc)`)
      else {
        await buffer.deletePost(post.id)
        log(`Remplacement : réel d'essai ${post.id} retiré`)
      }
    }
  }

  step = "choix du scrutin du réel d'essai"
  const pick = await api(`/api/reels/essai/${date}`)
  if (!pick.chosen) {
    journal(`Réel d'essai du ${date} : aucun scrutin du ${pick.from} au ${pick.to}, aucun réel.`)
    return false
  }
  const chosen = pick.chosen
  journal(`Réel d'essai du ${date} : scrutin n° ${chosen.number} parmi ${pick.candidates.length} du ${pick.from} au ${pick.to}, score ${chosen.score} (${chosen.criteria.filter((c) => c.points > 0).map((c) => `${c.criterion} ${c.points}`).join(', ') || 'aucun critère'})`)

  step = "plafond de Buffer pour le réel d'essai"
  const scheduled = offline ? [] : await buffer.posts(organizationId, { channelIds: [channelId], status: ['scheduled'] }, SCHEDULED_CAP)
  if (scheduled.length + 1 > SCHEDULED_CAP) {
    return fail(`plafond de ${SCHEDULED_CAP} posts programmés atteint sur Instagram (${scheduled.length}), le carrousel et la story sont passés d'abord (RM-13)`)
  }

  step = "vidéo du réel d'essai"
  const detail = await api(`/api/scrutins/${encodeURIComponent(chosen.uid)}`)
  // Jour du scrutin retenu : la veille, ou plus tôt dans la période (le vendredi pour un lundi).
  const voteDate = detail.date.slice(0, 10)
  const caption = trialCaption(detail, voteDate)
  let videoUrl = dryRun || replace ? null : reusableTrialVideo(date)
  if (videoUrl) log(`Vidéo d'essai déjà dans la Release ${releaseTag(date)} : réutilisée.`)
  else {
    let file
    try {
      file = renderTrialVideo(date, detail, voteDate)
    } catch (error) {
      // Le passage suivant du jour retente tant que 18 h 30 n'est pas passé (RM-12).
      return fail(`rendu de la vidéo raté (${error instanceof Error ? error.message : error}), nouvel essai au prochain passage`)
    }
    if (dryRun) log(`Vidéo : Release sautée (exécution à blanc), ${file}`)
    else uploadToRelease(date, [file], `Scrutin n° ${detail.number} du ${detail.date}`)
    videoUrl = assetUrl(date, trialVideoName(date))
  }

  step = "dépôt du réel d'essai"
  if (dryRun) {
    log(`Réel d'essai pour ${due.toISOString()} : sauté (exécution à blanc), étiquette ${TRIAL_TAG}\n--- légende ---\n${caption}\n---`)
    return false
  }
  try {
    const id = await buffer.schedulePost({
      channelId,
      service: 'instagram',
      text: caption,
      videoUrl,
      dueAt: due.toISOString(),
      tagIds: await buffer.ensureTags(organizationId, [TRIAL_TAG], knownTags),
      // Reel ordinaire hors grille : le réel d'essai est refusé par Instagram sous son seuil d'abonnés.
      hideFromGrid: true,
    })
    log(`Programmé : réel d'essai pour ${due.toISOString()}, ${id}`)
    return false
  } catch (error) {
    // Aucun nouvel essai ce jour-là (RM-09).
    return fail(`dépôt en réel d'essai refusé (${error instanceof Error ? error.message : error}), aucun nouvel essai aujourd'hui`, trialRefusedMark(date))
  }
}

/* --------------------------------------------------------------------- run */

async function run() {
  const now = new Date()
  const date = env.REEL_DATE || parisDate(now)
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) throw new Error(`Date invalide : ${date}`)
  if (!base) throw new Error('PUBLIC_BASE_URL absent')
  if (!subject) throw new Error(`Sujet inconnu : ${subjectName} (jour, semaine ou lundi)`)
  const offline = dryRun && !env.BUFFER_API_KEY
  const channelId = env.BUFFER_INSTAGRAM_CHANNEL_ID
  if (!channelId && !offline) throw new Error('Canal Buffer Instagram absent')
  const voteDate = shiftDay(date, -1)
  log(`Publication du ${date}, ${subject.intro(voteDate)}${dryRun ? ' (exécution à blanc)' : ''}${manual ? ', lancée à la main' : ''}`)

  if (subjectName === 'lundi' && new Date(`${date}T12:00:00Z`).getUTCDay() !== 1) {
    // Étape enchaînée chaque jour derrière le post du jour : sortie silencieuse, jamais d'alerte (LUNDI-PLAN-F1).
    log(`Le ${date} n'est pas un lundi : pas de post des changements.`)
    return
  }

  step = 'porte horaire'
  if (!manual && parisHour(now) < subject.gate) {
    log(`Il est ${parisHour(now)} h à Paris, avant ${subject.gate} h : rien à faire.`)
    return
  }

  step = 'lecture des posts Buffer du jour'
  if (offline) log('Exécution à blanc sans BUFFER_API_KEY : Buffer non lu, tout est à déposer.')
  const buffer = offline ? null : bufferClient(env.BUFFER_API_KEY)
  const organizationId = offline ? null : await buffer.organizationId()
  const knownTags = offline ? new Map() : await buffer.tags(organizationId)
  const dayStart = parisTime(date, 0)
  const dayEnd = new Date(parisTime(shiftDay(date, 1), 0).getTime() - 1)
  const todayTagged = async (name, kind) => {
    const tagId = knownTags.get(name)
    if (!tagId) return []
    const posts = await buffer.posts(organizationId, {
      channelIds: [channelId],
      status: HANDLED_STATUSES,
      tagIds: [tagId],
      dueAt: { start: dayStart.toISOString(), end: dayEnd.toISOString() },
    })
    return keepPreparedFor(date, posts, kind)
  }
  const depositedPosts = await todayTagged(subject.lookup.post, 'Post')
  const depositedStories = await todayTagged(subject.lookup.story, 'Story')
  if (replace) {
    step = 'remplacement des posts du jour'
    const deposited = [...depositedPosts, ...depositedStories]
    const gone = deposited.filter((post) => !['draft', 'scheduled'].includes(post.status))
    if (gone.length) throw new Error(`remplacement refusé : ${gone.length} post(s) du jour déjà partis ou en cours (${gone.map((p) => p.status).join(', ')})`)
    for (const post of deposited) {
      if (dryRun) log(`Remplacement : ${post.id} (${post.status}, ${post.dueAt}) serait retiré (exécution à blanc)`)
      else {
        await buffer.deletePost(post.id)
        log(`Remplacement : ${post.id} (${post.status}, ${post.dueAt}) retiré`)
      }
    }
  }
  const postMissing = replace || depositedPosts.length === 0
  const storyMissing = replace || depositedStories.length === 0
  /**
   * Fin d'un passage où le carrousel et la story sont en place : le réel d'essai (sujet `jour`), ses erreurs
   * captées à part (RM-01), puis l'alerte fermée seulement s'il n'est pas en échec (RM-15).
   */
  const finish = async ({ close = true } = {}) => {
    let trialFailed = false
    if (subjectName === 'jour') {
      try {
        trialFailed = await trialReel({ buffer, organizationId, knownTags, channelId, date, offline, todayTagged })
      } catch (error) {
        const message = error instanceof Error ? error.message : String(error)
        alert(`Réel d'essai du ${date} non déposé, étape « ${step} » : ${message}. Le carrousel et la story n'en dépendent pas.`)
        console.error(error)
        trialFailed = true
      }
    }
    if (close && subject.closesAlert && !trialFailed && !alertMentions(mondayFailedMark(date))) closeAlert(date)
  }

  if (!postMissing && !storyMissing) {
    log(`Le ${subject.label} et sa story sont déjà déposés.`)
    await finish()
    return
  }

  step = 'retrait des brouillons périmés'
  const staleTags = [LEGACY_REEL_TAG, POST_TAG, STORY_TAG].map((name) => knownTags.get(name)).filter(Boolean)
  const stale =
    staleTags.length > 0
      ? await buffer.posts(organizationId, {
          channelIds: [channelId],
          status: ['draft'],
          tagIds: staleTags,
          dueAt: { end: new Date(dayStart.getTime() - 1).toISOString() },
        })
      : []
  for (const post of stale) {
    if (dryRun) log(`Brouillon périmé ${post.id} (${post.dueAt}) : retrait sauté (exécution à blanc)`)
    else {
      await buffer.deletePost(post.id)
      log(`Brouillon périmé ${post.id} (${post.dueAt}) retiré`)
    }
  }

  step = `images du ${subject.label}`
  mkdirSync(OUT, { recursive: true })
  const reused = dryRun || replace ? null : reusableRender(date)
  if (reused) log(`Images et légende déjà dans la Release ${releaseTag(date)} : réutilisées.`)
  const carousel = reused ?? renderCarousel(date, voteDate)
  if (!carousel) {
    journal(`Publication du ${date} : ${subject.nothing(voteDate)}, rien à publier.`)
    // Le réel d'essai couvre plusieurs jours (le lundi : vendredi à dimanche) : il peut partir sans carrousel.
    await finish({ close: false })
    return
  }
  const what = carousel.scrutin ? subject.what(carousel.scrutin) : 'rendu de la Release'
  journal(
    `Publication du ${date} : ${what}, carrousel ${postMissing ? 'à déposer' : 'déjà déposé'}, story ${storyMissing ? 'à déposer' : 'déjà déposée'}`,
  )

  if (carousel.scrutin?.pending?.length) {
    journal(`Attention : jours pas encore publiés par l'Assemblée, montrés comme tels : ${carousel.scrutin.pending.join(', ')}`)
  }

  step = 'plafond de Buffer'
  const needed = (postMissing ? 1 : 0) + (storyMissing ? 1 : 0)
  const scheduled = offline ? [] : await buffer.posts(organizationId, { channelIds: [channelId], status: ['scheduled'] }, SCHEDULED_CAP)
  if (scheduled.length + needed > SCHEDULED_CAP) {
    throw new Error(`plafond de ${SCHEDULED_CAP} posts programmés atteint sur Instagram (${scheduled.length} + ${needed}), aucun post déposé`)
  }

  // Heure de publication (18 h, 10 h pour la semaine) déjà passée (lancement à la main en soirée) : un post programmé
  // partirait aussitôt sans relecture ; il reste un brouillon que l'éditeur publie.
  const due = parisTime(date, subject.due)
  const draft = due.getTime() <= Date.now()
  const deposited = draft ? 'Brouillon' : 'Programmé'

  step = 'dépôt du carrousel'
  if (postMissing) {
    const tags = [POST_TAG, `${POST_TAG}-${subject.kind}`]
    if (dryRun) log(`Carrousel Instagram pour ${due.toISOString()} : sauté (exécution à blanc), ${carousel.postUrls.length} images, étiquettes ${tags.join(', ')}`)
    else {
      const id = await buffer.schedulePost({
        channelId,
        service: 'instagram',
        text: carousel.caption,
        imageUrls: carousel.postUrls,
        dueAt: due.toISOString(),
        tagIds: await buffer.ensureTags(organizationId, tags, knownTags),
        draft,
      })
      log(`${deposited} : carrousel Instagram pour ${due.toISOString()}, ${id} (${carousel.postUrls.length} images)`)
    }
  }

  step = 'dépôt de la story'
  if (storyMissing) {
    const storyTags = [STORY_TAG, `${STORY_TAG}-${subject.kind}`]
    const storyDue = new Date(due.getTime() + STORY_DELAY_MINUTES * 60_000).toISOString()
    if (dryRun) log(`Story pour ${storyDue} : sautée (exécution à blanc), étiquettes ${storyTags.join(', ')}`)
    else {
      const id = await buffer.schedulePost({
        channelId,
        service: 'instagram',
        text: 'Nouveau post',
        imageUrls: [carousel.storyUrl],
        dueAt: storyDue,
        tagIds: await buffer.ensureTags(organizationId, storyTags, knownTags),
        draft,
        story: true,
      })
      log(`${deposited} : story pour ${storyDue}, ${id}`)
    }
  }
  await finish()
}

try {
  await run()
} catch (error) {
  const message = error instanceof Error ? error.message : String(error)
  const date = env.REEL_DATE || parisDate(new Date())
  try {
    alert(`Publication Instagram du ${date}${subject?.alertSuffix ?? ''} non déposée, étape « ${step} » : ${message}.${subjectName === 'lundi' ? `\n\n${mondayFailedMark(date)}` : ''}`)
  } catch (alertError) {
    console.error(`Alerte impossible : ${alertError instanceof Error ? alertError.message : alertError}`)
  }
  console.error(error)
  process.exit(1)
}
