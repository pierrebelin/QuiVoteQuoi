import { Img, spring, staticFile, useCurrentFrame, useVideoConfig, interpolate, Easing } from 'remotion'
import { Soundtrack } from '../components'
import { BrandOutro, PushedReel, Safe, TitleHook, useEnter, useFonts } from '../motion'
import { FONT_DISPLAY, HEIGHT, NIGHT } from '../theme'
import { TITLE_HOOK, NEWS_PHONE, PUSH, VOTES_OUTRO } from '../timeline'
import type { ReelProps } from '../types'

/** Largeur et hauteur de l'écran du téléphone, en pixels de la vidéo. */
const SCREEN = { width: 600, height: 1060 }
/** Hauteur de l'écran dans le post en 4:5. */
const POST_SCREEN_HEIGHT = 900

/** La page de la nouveauté, capturée en production, défile dans un téléphone (RM-08). */
function Phone({ file, site, path }: { file: string | null; site: string; path: string }) {
  const frame = useCurrentFrame()
  const { fps, height } = useVideoConfig()
  // Post en 4:5 : écran moins haut, et le haut de la page, image fixe sans défilement.
  const post = height < HEIGHT
  const screenHeight = post ? POST_SCREEN_HEIGHT : SCREEN.height
  const rise = spring({ frame, fps, config: { damping: 18, stiffness: 90 } })
  const scroll = post ? 0 : interpolate(frame, [30, NEWS_PHONE - 20], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
    easing: Easing.inOut(Easing.cubic),
  })
  const label = useEnter(14, 30)
  return (
    <Safe>
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', gap: 44 }}>
        <div
          style={{
            transform: `translateY(${(1 - rise) * 500}px) rotate(${(1 - rise) * 6}deg)`,
            padding: 18,
            borderRadius: 86,
            background: NIGHT.backgroundDeep,
            border: `3px solid ${NIGHT.line}`,
            boxShadow: '0 40px 90px rgba(0, 0, 0, 0.45)',
          }}
        >
          <div style={{ width: SCREEN.width, height: screenHeight, borderRadius: 68, overflow: 'hidden', background: '#ffffff' }}>
            {file ? (
              <Img
                src={staticFile(file)}
                style={{ width: '100%', display: 'block', transform: `translateY(calc(${-scroll} * (100% - ${screenHeight}px)))` }}
              />
            ) : (
              // Studio sans capture (exemples de `samples/`) : l'adresse de la page à la place de l'écran.
              <div style={{ height: '100%', display: 'flex', alignItems: 'center', justifyContent: 'center', padding: 40, textAlign: 'center', fontSize: 40, fontWeight: 700, color: NIGHT.backgroundDeep }}>
                Capture de {path}
              </div>
            )}
          </div>
        </div>
        <div style={{ ...label, fontFamily: FONT_DISPLAY, fontSize: 40, fontWeight: 800, color: NIGHT.accent }}>
          {site}<span style={{ color: NIGHT.ink }}>{path}</span>
        </div>
      </div>
    </Safe>
  )
}

/**
 * Reel « Nouveau sur le site » (RM-08) : le titre et le texte de la nouveauté,
 * sans aucun chiffre, puis sa page en production qui défile, puis la fin commune.
 */
export function SiteNews(props: ReelProps) {
  useFonts()
  const { reel, site, capture } = props
  const news = reel.site_news
  if (!news) throw new Error('Reel sans nouveauté')

  return (
    <>
      <Soundtrack audio={props.audio} />
      <PushedReel
        overlap={PUSH}
        scenes={[
          { node: <TitleHook kicker="Nouveau sur le site" title={news.title} text={news.text} />, length: TITLE_HOOK, label: 'Nouveau sur le site' },
          { node: <Phone file={capture} site={site} path={news.path} />, length: NEWS_PHONE, label: site },
          { node: <BrandOutro site={site} note={null} bar={false} />, length: VOTES_OUTRO, label: site },
        ]}
      />
    </>
  )
}
