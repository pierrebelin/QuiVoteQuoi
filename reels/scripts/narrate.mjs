// Voix off du Reel de votes : un texte par scène, écrit par gabarit à partir des
// données de l'API, sans modèle de langage (README §8), puis lu par Piper en local.
// Aucun chiffre n'est calculé ici : nombres et décomptes sont ceux de l'API (RM-10).
//
// Environnement : PIPER_MODEL (chemin du modèle `.onnx` de la voix), PIPER_BIN
// (`piper` par défaut), PIPER_LENGTH_SCALE (débit, `LENGTH_SCALE` par défaut ; plus grand = plus lent).
//
// Usage seul, pour essayer une voix sur un exemple :
//   PIPER_MODEL=… node scripts/narrate.mjs samples/votes.json out/props-voix.json [préfixe]
//   npx remotion render src/index.ts Votes out/voix.mp4 --props=out/props-voix.json

import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const REELS = join(dirname(fileURLToPath(import.meta.url)), '..')
/** Fichiers de voix, sous `public/` pour `staticFile` ; non versionnés. */
const VOICE_DIR = 'voix'
/** Débit retenu le 02/12/2026 sur la voix Siwis : 10 % plus rapide que Piper par défaut, moins mécanique. */
const LENGTH_SCALE = '0.9'

const KICKER = {
  veille: 'Le vote du jour',
  semaine: 'Le vote de la semaine',
  lundi: 'Le vote de la période',
}

const plural = (count, one, many) => `${count} ${count > 1 ? many : one}`
const capitalize = (text) => text.charAt(0).toUpperCase() + text.slice(1)
/** Intitulé lisible à voix haute : sans point final ni parenthèses. */
const spoken = (text) => text.replace(/[()]/g, '').replace(/\.\s*$/, '').trim()
/** Adresse du site épelée : `exemple.fr` → « exemple point f r ». */
const spokenHost = (host) => host.split('.').map((part, index, parts) => (index === parts.length - 1 && part.length <= 3 ? part.split('').join(' ') : part)).join(' point ')

/**
 * Texte de chaque scène du Reel de votes, dans l'ordre de `timeline.ts` :
 * accroche, décompte et groupes du scrutin le plus suivi, période, fin.
 * Les cartes des votes sur l'ensemble restent sans voix (musique seule).
 */
export function narrationOf({ reel, details, site }) {
  const lines = {}
  const mf = reel.most_followed
  if (mf) {
    const label = details[mf.uid]?.dossier_label ?? mf.subject
    lines.hook = `${KICKER[reel.kind]} : ${spoken(label)}.`
    const { votes_for, votes_against, abstentions } = mf.tally
    lines.count = `${capitalize(mf.outcome_label)}, avec ${votes_for} voix pour, ${votes_against} contre, et ${plural(abstentions, 'abstention', 'abstentions')}.`
    lines.groups = 'Voici la position de chaque groupe.'
  }
  const totals = reel.totals
  if (totals && totals.votes > 0) {
    const counts = [plural(totals.adopted, 'adopté', 'adoptés'), plural(totals.rejected, 'rejeté', 'rejetés'), ...totals.others.map((other) => `${other.count} ${other.label}`)]
    lines.period = `${capitalize(reel.period.label)} : ${plural(totals.votes, 'vote', 'votes')}. ${counts.join(', ')}.`
  }
  lines.outro = `Chaque jour de séance, tous les votes de l'Assemblée, sur ${spokenHost(site)}.`
  return lines
}

/** Durée d'un WAV PCM, lue dans ses en-têtes : octets de données / octets par seconde. */
function wavSeconds(file) {
  const buffer = readFileSync(file)
  let byteRate = 0
  for (let offset = 12; offset + 8 <= buffer.length; ) {
    const id = buffer.toString('ascii', offset, offset + 4)
    const size = buffer.readUInt32LE(offset + 4)
    if (id === 'fmt ') byteRate = buffer.readUInt32LE(offset + 16)
    if (id === 'data') return Math.min(size, buffer.length - offset - 8) / byteRate
    offset += 8 + size + (size % 2)
  }
  throw new Error(`${file} : WAV sans données`)
}

/**
 * Lit chaque texte avec Piper dans `public/voix/` et rend `{ scène: { file, seconds, text } }`,
 * à poser dans `props.voice`. Sans `PIPER_MODEL`, rien : la vidéo reste sans voix.
 */
export function synthesize(props, stamp = 'essai') {
  const model = process.env.PIPER_MODEL
  if (!model) return undefined
  const dir = join(REELS, 'public', VOICE_DIR)
  mkdirSync(dir, { recursive: true })
  const voice = {}
  for (const [scene, text] of Object.entries(narrationOf(props))) {
    const file = `${VOICE_DIR}/${stamp}-${scene}.wav`
    const output = join(REELS, 'public', file)
    execFileSync(process.env.PIPER_BIN ?? 'piper', ['-m', model, '-f', output, '--length-scale', process.env.PIPER_LENGTH_SCALE ?? LENGTH_SCALE], {
      input: text,
      stdio: ['pipe', 'ignore', 'inherit'],
    })
    voice[scene] = { file, seconds: wavSeconds(output), text }
  }
  return voice
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [input, output, stamp = 'essai'] = process.argv.slice(2)
  if (!input || !output) throw new Error('Usage : node scripts/narrate.mjs <props.json> <sortie.json>')
  const props = JSON.parse(readFileSync(input, 'utf8'))
  for (const [scene, text] of Object.entries(narrationOf(props))) console.log(`${scene} : ${text}`)
  const voice = synthesize(props, stamp)
  if (!voice) throw new Error('PIPER_MODEL manquant')
  writeFileSync(output, JSON.stringify({ ...props, voice }))
  for (const [scene, clip] of Object.entries(voice)) console.log(`${scene} : ${clip.seconds.toFixed(2)} s`)
}
