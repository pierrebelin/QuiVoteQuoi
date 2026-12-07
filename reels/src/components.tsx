import { Audio, interpolate, Sequence, staticFile, useVideoConfig } from 'remotion'
import type { VoiceCue } from './timeline'
import type { ReelProps } from './types'

const CLAMP = { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' } as const
/** Musique de fond : en retrait même sans voix (jugée trop présente à 0,6 puis 0,25 le 7 décembre 2026). */
const MUSIC = 0.15
/** Musique sous la voix : assez basse pour qu'on comprenne chaque mot. */
const MUSIC_UNDER_VOICE = 0.05
const DUCK = 8

/** Piste libre de droits, absente : vidéo muette (T8). Elle baisse sous la voix off. */
export function Soundtrack({ audio, cues = [] }: Pick<ReelProps, 'audio'> & { cues?: VoiceCue[] }) {
  const { durationInFrames, fps } = useVideoConfig()
  if (!audio) return null
  return (
    <Audio
      src={staticFile('piste.mp3')}
      loop
      volume={(frame) => {
        const fade = interpolate(frame, [0, 15, durationInFrames - 30, durationInFrames], [0, 1, 1, 0], CLAMP)
        const duck = cues.reduce((level, { from, clip }) => {
          const end = from + Math.ceil(clip.seconds * fps)
          return Math.min(level, interpolate(frame, [from - DUCK, from, end, end + DUCK], [MUSIC, MUSIC_UNDER_VOICE, MUSIC_UNDER_VOICE, MUSIC], CLAMP))
        }, MUSIC)
        return fade * duck
      }}
    />
  )
}

/** Voix off, une par scène lue (`scripts/narrate.mjs`). */
export function Voiceover({ cues }: { cues: VoiceCue[] }) {
  const { fps } = useVideoConfig()
  return (
    <>
      {cues.map(({ from, clip }) => (
        <Sequence key={from} from={from} durationInFrames={Math.ceil(clip.seconds * fps) + 1}>
          <Audio src={staticFile(clip.file)} />
        </Sequence>
      ))}
    </>
  )
}
