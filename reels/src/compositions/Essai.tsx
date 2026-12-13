import { useEffect, useState, type CSSProperties, type ReactNode } from 'react'
import { AbsoluteFill, continueRender, delayRender, Img, interpolate, interpolateColors, Sequence, spring, useCurrentFrame, useVideoConfig } from 'remotion'
import '@fontsource-variable/inter'
import '@fontsource-variable/inter-tight'
import { PLAN_SIEGES, PLAN_VUE } from '../../../frontend/src/components/planHemicycle'
import { Soundtrack } from '../components'
import { CARROUSEL, SAFE } from '../theme'
import type { ReelProps, ScrutinDetailDto } from '../types'
import { FAN, GROUP_LOGOS } from './essaiAssets'

/**
 * Réel d'essai (RM-06, D-03) : le déroulé de l'ancien réel « Votes » (accroche
 * en question, résultat, hémicycle, groupes, carte d'abonnement) dans la DA du
 * carrousel Instagram (`scripts/gabarit-commun.css`, `gabarit.html`) : aplats
 * bleu nuit, dôme crème, Inter Tight. Musique seule, sans voix. Tous les
 * nombres sont ceux de l'API (RM-11) ; les sièges sont placés depuis les votes
 * nominatifs publiés, comme dans le carrousel.
 */

const P = CARROUSEL
/** Couleurs des positions du carrousel (`gabarit-commun.js`), siège vide compris. */
const C = { for: '#14a37b', against: '#c8372c', abstention: '#d9931a', not_voting: '#8e98ad' } as const
const VIDE = '#e1d6c0'
/** Chiffres des groupes, en texte sur le crème. */
const NUM = { for: P.pour, against: '#c8372c', abstention: '#b97a0e' } as const

const TIGHT = '"Inter Tight Variable", "Inter Variable", sans-serif'
const INTER = '"Inter Variable", sans-serif'

/** Marges latérales et en-tête dans les zones sûres du Reel ; le dôme et la source occupent toute la hauteur, jusqu'au pied de l'image. */
const X = SAFE.left
const COL = 1080 - SAFE.left - SAFE.right
const HEADER_TOP = SAFE.top + 10
const TOP = 370
/** Source et site au pied de l'image, comme la story du carrousel (`.r .ft`). */
const FOOT_BOTTOM = 1920 - 80

/** Durées des scènes, en images à 30 i/s : accroche, résultat, hémicycle, groupes, fin. */
const LENGTHS = [120, 105, 120, 140, 105] as const
const STARTS = LENGTHS.map((_, i) => LENGTHS.slice(0, i).reduce((s, n) => s + n, 0))
export const ESSAI_FRAMES = LENGTHS.reduce((s, n) => s + n, 0)
/** Haut du dôme dans chaque scène. */
const DOME = [1270, 760, 730, 500, 1060] as const
/** Haut de la source : le contenu du dôme s'arrête au-dessus. */
const FOOT_TOP = FOOT_BOTTOM - 90
const OUT = 8

const CLAMP = { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' } as const
const nb = (n: number) => n.toLocaleString('fr-FR')
const pl = (n: number, one: string, many: string) => `${nb(n)} ${n > 1 ? many : one}`
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1)

/* ------------------------------------------------------------------ données */

/** « Proposition de loi visant à … » → étiquette et titre, simple découpe du libellé (`titreDe` du carrousel). */
function titleOf(detail: ScrutinDetailDto): [string | null, string] {
  const dossier = detail.dossier_label ?? detail.source_dossier_label
  if (!dossier) return [null, cap(detail.subject.replace(/\s*\([^)]*\)\.?$/, '').replace(/\.$/, ''))]
  const m = dossier.match(/^((?:Proposition|Projet) de loi(?: organique| constitutionnelle)?) (?:visant|tendant) à (.+)$/i)
  return m ? [m[1], cap(m[2])] : [null, dossier]
}

/** Sort publié en un mot, accordé comme dans le carrousel (motion, proposition, résolution : au féminin). */
function outcomeWord(detail: ScrutinDetailDto) {
  const code = detail.outcome_code
  const object = detail.subject.replace(/^(l'|l’|la |le |les )/i, '')
  const e = /^(motion|proposition|résolution|déclaration)/i.test(object) ? 'e' : ''
  return code === 'adopté' ? `Adopté${e}` : code === 'rejeté' ? `Rejeté${e}` : cap(code)
}

const dayMonth = (date: string) =>
  new Date(`${date}T12:00:00`).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er ')

type Pos = 'for' | 'against' | 'abstention'
const POS: Pos[] = ['for', 'against', 'abstention']
const SIGLES: Record<string, string> = { UDDPLR: 'UDR' }

/** Groupes ayant voté, par position majoritaire puis par votants (diapo « Par groupe » du carrousel). */
function groupsOf(detail: ScrutinDetailDto) {
  const all = detail.groups.map((g) => {
    const abbrev = SIGLES[g.abbrev ?? ''] ?? g.abbrev ?? g.label ?? 'Sans groupe'
    const n = { for: g.tally.votes_for, against: g.tally.votes_against, abstention: g.tally.abstentions }
    return { abbrev, color: g.color ?? '#8d949a', n, tot: n.for + n.against + n.abstention }
  })
  const voted = all
    .filter((g) => g.tot > 0)
    .map((g) => ({ ...g, maj: POS.reduce((m, p, k) => (g.n[p] > g.n[POS[m]] ? k : m), 0) }))
    .sort((a, b) => a.maj - b.maj || b.tot - a.tot)
  return { voted, absent: all.filter((g) => g.tot === 0).map((g) => g.abbrev) }
}

/* ------------------------------------------------------------------ polices, mesure */

/** Inter et Inter Tight chargées avant toute mesure ou image. */
function useFontsReady() {
  const [handle] = useState(() => delayRender('Polices du réel d’essai'))
  const [ready, setReady] = useState(false)
  useEffect(() => {
    Promise.all([document.fonts.load(`900 100px "Inter Tight Variable"`), document.fonts.load(`800 100px "Inter Variable"`)])
      .then(() => document.fonts.ready)
      .then(() => {
        setReady(true)
        continueRender(handle)
      })
  }, [handle])
  return ready
}

let canvas: CanvasRenderingContext2D | null = null
/** Lignes d'un texte coupé aux mots dans `width`, à la façon du navigateur. */
function linesOf(text: string, font: { family: string; weight: number; size: number; letter?: number; word?: number }, width: number) {
  canvas ??= document.createElement('canvas').getContext('2d')
  const ctx = canvas!
  ctx.font = `${font.weight} ${font.size}px ${font.family}`
  ctx.letterSpacing = `${(font.letter ?? 0) * font.size}px`
  const space = ctx.measureText(' ').width + (font.word ?? 0) * font.size
  let lines = 1
  let line = 0
  for (const word of text.split(/\s+/)) {
    const w = ctx.measureText(word).width
    if (w > width) return Infinity
    if (line > 0 && line + space + w > width) {
      lines++
      line = w
    } else line += (line > 0 ? space : 0) + w
  }
  return lines
}

/** Taille du titre qui tient dans la hauteur donnée (`data-fit` du carrousel). */
function fitTitle(text: string, max: number, height: number, lineHeight = 1, letter = -0.02, word = 0.12) {
  for (let size = max; size > 56; size -= 2) {
    if (linesOf(text, { family: TIGHT, weight: 900, size, letter, word }, COL * 0.98) * size * lineHeight <= height) return size
  }
  return 56
}

const QUESTION = 'Qui a voté pour ?'

/**
 * Mise en page de l'accroche selon le titre : le titre grandit jusqu'à remplir le bleu nuit,
 * le dôme se pose sous sa dernière ligne, la question grandit dans ce qui reste de crème.
 */
function hookLayout(detail: ScrutinDetailDto) {
  const [kind, text] = titleOf(detail)
  const lab = `Voté le ${dayMonth(detail.date)}${kind ? ` · ${kind}` : ''}`
  const labLines = linesOf(lab.toUpperCase(), { family: INTER, weight: 800, size: 40, letter: 0.06 }, COL)
  const titleTop = TOP + labLines * 46 + 26
  const size = fitTitle(text, 176, 1300 - 60 - titleTop)
  const bottom = titleTop + linesOf(text, { family: TIGHT, weight: 900, size, letter: -0.02, word: 0.12 }, COL * 0.98) * size
  const dome = Math.min(1300, Math.max(880, bottom + 90))
  const sub = [cap(detail.ballot_type_label), detail.reading].filter(Boolean).join(' · ')
  const subH = linesOf(sub, { family: INTER, weight: 700, size: 46 }, COL) * 46 * 1.25
  const room = FOOT_TOP - 50 - (dome + 130)
  const qSize = fitTitle(QUESTION, 150, room - subH - 24, 1.05, -0.015, 0)
  const used = linesOf(QUESTION, { family: TIGHT, weight: 900, size: qSize, letter: -0.015 }, COL * 0.98) * qSize * 1.05 + 24 + subH
  return { lab, text, titleTop, size, dome, sub, qSize, offset: 130 + Math.max(0, room - used) / 2 }
}

/* ------------------------------------------------------------------ briques du carrousel */

const title = (size: number): CSSProperties => ({ font: `900 ${size}px/1 ${TIGHT}`, letterSpacing: '-0.02em', wordSpacing: '0.12em' })
const label: CSSProperties = { font: `800 40px/1.15 ${INTER}`, letterSpacing: '0.06em', textTransform: 'uppercase' }

function Fan({ width, style }: { width: number; style?: CSSProperties }) {
  return <svg viewBox="0 0 200 116" width={width} height={(width * 116) / 200} style={style} dangerouslySetInnerHTML={{ __html: FAN }} />
}

function Header({ opacity }: { opacity: number }) {
  return (
    <div style={{ position: 'absolute', top: HEADER_TOP, left: X, display: 'flex', alignItems: 'center', gap: 18, opacity, zIndex: 5 }}>
      <span style={{ width: 74, height: 74, borderRadius: 18, background: P.cream, display: 'grid', placeItems: 'center' }}>
        <Fan width={58} />
      </span>
      <span style={{ font: `900 42px/1 ${TIGHT}`, letterSpacing: '-0.01em', color: '#fff' }}>QuiVoteQuoi</span>
    </div>
  )
}

/** Entrée retenue : glissement et fondu. */
function useIn(delay: number, distance = 40) {
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()
  const p = spring({ frame: frame - delay, fps, config: { damping: 200 }, durationInFrames: 16 })
  return { opacity: p, transform: `translateY(${(1 - p) * distance}px)` }
}

/** Sortie de scène : le contenu monte et s'efface sur ses dernières images. */
function Leave({ length, children }: { length: number; children: ReactNode }) {
  const frame = useCurrentFrame()
  const p = interpolate(frame, [length - OUT, length], [0, 1], CLAMP)
  return <AbsoluteFill style={{ opacity: 1 - p, transform: `translateY(${-30 * p}px)` }}>{children}</AbsoluteFill>
}

/** Bloc posé dans le dôme, à `offset` sous son bord. */
function InDome({ dome, offset, children, style }: { dome: number; offset: number; children: ReactNode; style?: CSSProperties }) {
  return <div style={{ position: 'absolute', left: X, width: COL, top: dome + offset, display: 'flex', flexDirection: 'column', color: P.navy, ...style }}>{children}</div>
}

/** Légende en pastilles (`.rest` du carrousel). */
function Rest({ items, style }: { items: { n: number; text: string; color: string }[]; style?: CSSProperties }) {
  return (
    <div style={{ display: 'flex', justifyContent: 'center', flexWrap: 'wrap', gap: '14px 32px', font: `800 52px/1.2 ${INTER}`, ...style }}>
      {items.map((x) => (
        <span key={x.text} style={{ display: 'inline-flex', alignItems: 'center', gap: 12 }}>
          <i style={{ width: 26, height: 26, borderRadius: 13, background: x.color }} />
          {x.text}
        </span>
      ))}
    </div>
  )
}

function restOf(detail: ScrutinDetailDto, withFor: boolean) {
  const t = detail.synthesis.tally
  return [
    withFor && t.votes_for ? { n: t.votes_for, text: `${nb(t.votes_for)} pour`, color: C.for } : null,
    t.votes_against ? { n: t.votes_against, text: `${nb(t.votes_against)} contre`, color: C.against } : null,
    t.abstentions ? { n: t.abstentions, text: pl(t.abstentions, 'abst.', 'abst.'), color: C.abstention } : null,
    t.not_voting ? { n: t.not_voting, text: pl(t.not_voting, 'non-votant', 'non-votants'), color: C.not_voting } : null,
  ].filter((x) => x !== null)
}

/* ------------------------------------------------------------------ scènes */

type SceneProps = { detail: ScrutinDetailDto; dome: (local: number) => number; length: number }

/** A. Accroche : date, texte voté, puis le dôme monte avec la question. */
function Hook({ detail, dome, length }: SceneProps) {
  const frame = useCurrentFrame()
  const { lab, text, titleTop, size, sub, qSize, offset } = hookLayout(detail)
  const q = useIn(30, 50)
  const s = useIn(38, 30)
  return (
    <Leave length={length}>
      <div style={{ position: 'absolute', left: X, width: COL, top: TOP, color: P.sand, ...label, ...useIn(4) }}>{lab}</div>
      <div style={{ position: 'absolute', left: X, width: COL, top: titleTop, color: '#fff', ...title(size), ...useIn(9, 60) }}>{text}</div>
      <InDome dome={dome(frame)} offset={offset} style={{ gap: 24 }}>
        <div style={{ font: `900 ${qSize}px/1.05 ${TIGHT}`, letterSpacing: '-0.015em', ...q }}>{QUESTION}</div>
        <div style={{ font: `700 46px/1.25 ${INTER}`, color: P.txt2, ...s }}>{sub}</div>
      </InDome>
    </Leave>
  )
}

const pt = (cx: number, cy: number, R: number, a: number) => `${(cx + R * Math.cos(a)).toFixed(1)} ${(cy - R * Math.sin(a)).toFixed(1)}`
const arc = (a: number, b: number) => {
  const [cx, cy, R, r] = [400, 396, 392, 250]
  return `M ${pt(cx, cy, R, a)} A ${R} ${R} 0 0 1 ${pt(cx, cy, R, b)} L ${pt(cx, cy, r, b)} A ${r} ${r} 0 0 0 ${pt(cx, cy, r, a)} Z`
}

/** B. Résultat : aplat de la couleur du sort, le mot, la jauge qui se remplit, le décompte. */
function Result({ detail, dome, length }: SceneProps) {
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()
  const t = detail.synthesis.tally
  const fill = spring({ frame: frame - 14, fps, config: { damping: 200 }, durationInFrames: 40 })
  const values: [number, string][] = [
    [t.votes_for, C.for],
    [t.votes_against, C.against],
    [t.abstentions, C.abstention],
    [t.not_voting, C.not_voting],
  ]
  const total = values.reduce((s, [n]) => s + n, 0) || 1
  let a = Math.PI
  const reach = Math.PI * (1 - fill)
  const segments = values.map(([n, color], i) => {
    if (!n) return null
    const b = a - (Math.PI * n) / total
    const g = Math.min(0.007, (a - b) / 4)
    const end = Math.max(b + g, reach)
    const path = a - g > end ? <path key={i} d={arc(a - g, end)} fill={color} /> : null
    a = b
    return path
  })
  const tone = detail.outcome_code === 'adopté' ? '#cdeee2' : detail.outcome_code === 'rejeté' ? '#f6d3cf' : P.sand
  return (
    <Leave length={length}>
      <div style={{ position: 'absolute', left: X, width: COL, top: TOP - 10, color: tone, ...label, ...useIn(2) }}>Résultat du vote</div>
      <div style={{ position: 'absolute', left: X, width: COL, top: TOP + 50, color: '#fff', font: `900 260px/0.9 ${TIGHT}`, letterSpacing: '-0.035em', ...useIn(5, 70) }}>
        {outcomeWord(detail)}
      </div>
      <InDome dome={dome(frame)} offset={250} style={{ alignItems: 'center', gap: 70 }}>
        <div style={{ position: 'relative', width: COL }}>
          <svg viewBox="0 0 800 400" style={{ display: 'block', width: '100%' }}>
            <path d={arc(Math.PI, 0)} fill={VIDE} />
            {segments}
          </svg>
          <div style={{ position: 'absolute', left: 0, right: 0, bottom: 0, textAlign: 'center', color: P.pour }}>
            <b style={{ display: 'block', font: `900 180px/0.9 ${TIGHT}`, letterSpacing: '-0.03em' }}>{nb(Math.round(t.votes_for * fill))}</b>
            <span style={{ font: `800 48px/1 ${INTER}` }}>pour</span>
          </div>
        </div>
        <Rest items={restOf(detail, false)} style={useIn(40, 20)} />
      </InDome>
    </Leave>
  )
}

type Seat = { x: number; y: number; delay: number; color: string | null }

/** Sièges du plan réel, à la couleur de la position publiée de leur occupant ; allumage de gauche à droite. */
function seatsOf(detail: ScrutinDetailDto): Seat[] {
  const votes = new Map<number, string>()
  for (const g of detail.groups) for (const v of g.votes) if (v.seat != null) votes.set(v.seat, C[v.position] ?? C.not_voting)
  const cx = PLAN_VUE.largeur / 2
  const cy = PLAN_VUE.hauteur
  return Object.entries(PLAN_SIEGES).map(([n, [x, y]]) => ({
    x,
    y,
    delay: (Math.PI - Math.atan2(cy - y, x - cx)) / Math.PI,
    color: votes.get(Number(n)) ?? null,
  }))
}

/** C. Hémicycle : « 544 députés ont voté », chaque siège s'allume à sa place. */
function Hemicycle({ detail, dome, length }: SceneProps) {
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()
  const voters = detail.synthesis.voters
  const sweep = interpolate(frame, [12, 62], [0, 1], CLAMP)
  const count = spring({ frame: frame - 12, fps, config: { damping: 200 }, durationInFrames: 50 })
  return (
    <Leave length={length}>
      <div style={{ position: 'absolute', left: X, width: COL, top: TOP - 30, color: '#fff', ...title(140), ...useIn(3, 60) }}>
        <span style={{ color: P.sand }}>{`${nb(Math.round(voters * count))} ${voters > 1 ? 'députés' : 'député'}`}</span>
        <br />
        {voters > 1 ? 'ont voté' : 'a voté'}
      </div>
      <InDome dome={dome(frame)} offset={200} style={{ gap: 64, left: X - 60, width: COL + 120 }}>
        <svg viewBox={`0 0 ${PLAN_VUE.largeur} ${PLAN_VUE.hauteur}`} style={{ display: 'block', width: '100%' }}>
          {seatsOf(detail).map((s, i) => {
            const on = s.color ? interpolate(sweep, [s.delay * 0.85, s.delay * 0.85 + 0.15], [0, 1], CLAMP) : 0
            return (
              <g key={i}>
                <circle cx={s.x} cy={s.y} r={2} fill={VIDE} />
                {on > 0 && <circle cx={s.x} cy={s.y} r={2 * (0.4 + 0.6 * on)} fill={s.color!} opacity={on} />}
              </g>
            )
          })}
        </svg>
        <Rest items={restOf(detail, true)} style={useIn(58, 20)} />
      </InDome>
    </Leave>
  )
}

/** D. Par groupe : une ligne par groupe, barre à la longueur de ses votants, coupée par position. */
function Groups({ detail, dome, length }: SceneProps) {
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()
  const { voted, absent } = groupsOf(detail)
  const big = Math.max(...voted.map((g) => g.tot))
  const seps = voted.filter((g, i) => i > 0 && g.maj !== voted[i - 1].maj).length
  const legend = 32 + 20
  const room = FOOT_BOTTOM - 150 - (DOME[3] + 140) - legend - seps * 16 - (absent.length ? 60 : 0)
  const h = Math.min(130, Math.floor(room / voted.length))
  /* Peu de groupes : lignes plus hautes, texte et barres agrandis d'autant. */
  const k = Math.min(1.4, Math.max(1, h / 84))
  const logoH = Math.min(h - 14, 78 * k)
  return (
    <Leave length={length}>
      <div style={{ position: 'absolute', left: X, width: COL, top: TOP - 30, color: '#fff', ...title(116), ...useIn(3, 60) }}>Par groupe</div>
      <InDome dome={dome(frame)} offset={140}>
        <div style={{ display: 'flex', gap: 30, font: `800 32px/1 ${INTER}`, color: P.txt2, marginBottom: 20, ...useIn(10, 20) }}>
          {(
            [
              ['Pour', C.for],
              ['Contre', C.against],
              ['Abstention', C.abstention],
            ] as const
          ).map(([l, c]) => (
            <span key={l} style={{ display: 'inline-flex', alignItems: 'center', gap: 10 }}>
              <i style={{ width: 28, height: 28, borderRadius: 8, background: c }} />
              {l}
            </span>
          ))}
        </div>
        {voted.map((g, i) => {
          const enter = spring({ frame: frame - 12 - i * 3, fps, config: { damping: 200 }, durationInFrames: 14 })
          const grow = spring({ frame: frame - 18 - i * 3, fps, config: { damping: 200 }, durationInFrames: 22 })
          const logo = GROUP_LOGOS[g.abbrev]
          return (
            <div
              key={g.abbrev}
              style={{
                display: 'grid',
                gridTemplateColumns: `${130 * k}px ${172 * k}px 1fr`,
                alignItems: 'center',
                gap: '0 20px',
                height: h,
                marginTop: i > 0 && g.maj !== voted[i - 1].maj ? 16 : 0,
                opacity: enter,
                transform: `translateX(${(1 - enter) * 40}px)`,
              }}
            >
              <span
                style={{
                  height: logoH,
                  borderRadius: 12,
                  background: logo ? '#fff' : g.color,
                  boxShadow: logo ? '0 0 0 2px rgba(23,35,63,.08)' : 'none',
                  padding: '6px 10px',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  color: '#fff',
                  font: `900 24px/1 ${TIGHT}`,
                }}
              >
                {logo ? <Img src={logo} style={{ width: '100%', height: '100%', objectFit: 'contain', display: 'block' }} /> : g.abbrev}
              </span>
              <span style={{ font: `800 ${40 * k}px/1 ${INTER}`, whiteSpace: 'nowrap' }}>{g.abbrev}</span>
              <span style={{ display: 'flex', alignItems: 'center', gap: 14, whiteSpace: 'nowrap' }}>
                <span style={{ display: 'flex', height: 36 * k, borderRadius: 8, overflow: 'hidden', flex: 'none', minWidth: 10, width: `calc((100% - ${200 * k}px) * ${((g.tot / big) * grow).toFixed(4)})` }}>
                  {POS.map((p) => (g.n[p] ? <i key={p} style={{ display: 'block', height: '100%', width: `${(100 * g.n[p]) / g.tot}%`, background: C[p] }} /> : null))}
                </span>
                {POS.filter((p) => g.n[p] > 0).map((p, j) => (
                  <span key={p} style={{ display: 'inline-flex', alignItems: 'center', gap: 14 }}>
                    {j > 0 && <span style={{ font: `900 ${40 * k}px/1 ${INTER}`, color: '#b9ad95', margin: '0 -4px' }}>·</span>}
                    <span style={{ font: `900 ${46 * k}px/1 ${TIGHT}`, color: NUM[p] }}>{nb(Math.round(g.n[p] * grow))}</span>
                  </span>
                ))}
              </span>
            </div>
          )
        })}
        {absent.length > 0 && <div style={{ marginTop: 22, font: `700 32px/1.3 ${INTER}`, color: P.txt2 }}>{`N'ont pas pris part au vote : ${absent.join(', ')}`}</div>}
      </InDome>
    </Leave>
  )
}

/** E. Fin : la promesse du compte, le site, l'éventail du logo et « Abonnez-vous ». */
function Outro({ site, dome }: { site: string; dome: (local: number) => number }) {
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()
  const top = dome(frame)
  const button = spring({ frame: frame - 34, fps, config: { damping: 14, stiffness: 160 } })
  return (
    <AbsoluteFill>
      <div style={{ position: 'absolute', left: X, width: COL, top: TOP - 10, display: 'flex', flexDirection: 'column', gap: 50 }}>
        <div style={{ color: '#fff', ...title(112), ...useIn(3, 60) }}>
          Tous les votes
          <br />
          de l’Assemblée,
          <br />
          <span style={{ color: P.sand }}>nom par nom</span>
        </div>
        <div style={{ alignSelf: 'flex-start', font: `900 78px/1 ${TIGHT}`, letterSpacing: '-0.01em', background: P.cream, color: P.navy, padding: '26px 38px', borderRadius: 24, ...useIn(12, 30) }}>{site}</div>
        <div style={{ font: `800 38px/1 ${INTER}`, color: P.sand, marginTop: -10, ...useIn(18, 20) }}>Lien en bio</div>
      </div>
      <div style={{ position: 'absolute', left: 0, right: 0, top: top + 110, display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 70 }}>
        <div style={{ position: 'relative', width: 580, height: 336, ...useIn(18, 30) }}>
          <Fan width={580} />
        </div>
        <div
          style={{
            font: `900 76px/1 ${TIGHT}`,
            letterSpacing: '-0.01em',
            background: P.navy,
            color: P.cream,
            padding: '26px 56px 30px',
            borderRadius: 999,
            transform: `scale(${button})`,
          }}
        >
          Abonnez-vous
        </div>
      </div>
    </AbsoluteFill>
  )
}

/* ------------------------------------------------------------------ composition */

/** Haut du dôme à l'image `frame` : il monte du bas à l'ouverture, puis glisse d'une scène à l'autre. */
function domeAt(frame: number, fps: number, domes: readonly number[]) {
  let top = interpolate(spring({ frame: frame - 14, fps, config: { damping: 200 }, durationInFrames: 20 }), [0, 1], [1920, domes[0]])
  for (let i = 1; i < domes.length; i++) {
    const p = spring({ frame: frame - STARTS[i] + 2, fps, config: { damping: 200 }, durationInFrames: 16 })
    top += (domes[i] - domes[i - 1]) * p
  }
  return top
}

function backgroundAt(frame: number, detail: ScrutinDetailDto) {
  const flat = detail.outcome_code === 'adopté' ? P.pour : detail.outcome_code === 'rejeté' ? P.rejet : P.navy
  const [b, c] = [STARTS[1], STARTS[2]]
  return interpolateColors(frame, [b - 3, b + 2, c - 3, c + 2], [P.navy, flat, flat, P.navy])
}

export const essaiDuration = () => ESSAI_FRAMES

export function Essai({ reel, details, site, audio }: ReelProps) {
  const ready = useFontsReady()
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()
  const mf = reel.most_followed
  const detail = mf ? (details[mf.uid] ?? null) : null
  if (!ready || !detail) return <AbsoluteFill style={{ background: P.navy }} />
  const domes = [hookLayout(detail).dome, ...DOME.slice(1)]
  const dome = domeAt(frame, fps, domes)
  const scenes = [Hook, Result, Hemicycle, Groups]
  return (
    <AbsoluteFill style={{ background: backgroundAt(frame, detail), fontFamily: INTER, overflow: 'hidden' }}>
      <Soundtrack audio={audio} />
      <div
        style={{
          position: 'absolute',
          left: -40,
          right: -40,
          top: dome,
          bottom: 0,
          background: P.cream,
          borderRadius: '50% 50% 0 0 / 220px 220px 0 0',
        }}
      />
      {scenes.map((Scene, i) => (
        <Sequence key={i} from={STARTS[i]} durationInFrames={LENGTHS[i]} layout="none">
          <AbsoluteFill>
            <Scene detail={detail} length={LENGTHS[i]} dome={(local) => domeAt(local + STARTS[i], fps, domes)} />
          </AbsoluteFill>
        </Sequence>
      ))}
      <Sequence from={STARTS[4]} layout="none">
        <AbsoluteFill>
          <Outro site={site} dome={(local) => domeAt(local + STARTS[4], fps, domes)} />
        </AbsoluteFill>
      </Sequence>
      <Header opacity={interpolate(frame, [0, 8], [0, 1], CLAMP)} />
      <div
        style={{
          position: 'absolute',
          left: X,
          width: COL,
          bottom: 1920 - FOOT_BOTTOM,
          display: 'flex',
          flexDirection: 'column',
          gap: 8,
          font: `700 31px/1.25 ${INTER}`,
          color: P.txt2,
          opacity: interpolate(frame, [30, 42, STARTS[4] - 6, STARTS[4]], [0, 1, 1, 0], CLAMP),
        }}
      >
        <span>{`Source : Assemblée nationale · scrutin n° ${detail.number}`}</span>
        <b style={{ color: P.navy, fontWeight: 800 }}>{site}</b>
      </div>
    </AbsoluteFill>
  )
}
