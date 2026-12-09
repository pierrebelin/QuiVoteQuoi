import { Soundtrack } from '../components'
import { BigCount, BrandOutro, PushedReel, Safe, shortDate, TitleHook, useEnter, useFonts } from '../motion'
import { FONT_DISPLAY, NIGHT } from '../theme'
import { NUMBERS, PUSH, THEME_TEXTS, TITLE_HOOK, VOTES_OUTRO } from '../timeline'
import type { ReelProps, ReelThemeDto, ReelThemeTextDto } from '../types'

const plural = (count: number, one: string, many: string) => (count > 1 ? many : one)

function Numbers({ theme }: { theme: ReelThemeDto }) {
  const texts = useEnter(4, 80)
  const scrutins = useEnter(16, 80)
  const items = [
    { style: texts, value: theme.text_count, label: plural(theme.text_count, 'texte', 'textes'), color: NIGHT.ink, start: 6 },
    { style: scrutins, value: theme.scrutin_count, label: plural(theme.scrutin_count, 'scrutin classé', 'scrutins classés'), color: NIGHT.accent, start: 18 },
  ]
  return (
    <Safe>
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', justifyContent: 'center', gap: 90 }}>
        {items.map((item) => (
          <div key={item.label} style={{ ...item.style, display: 'flex', flexDirection: 'column', gap: 8 }}>
            <span style={{ fontFamily: FONT_DISPLAY, fontSize: 260, fontWeight: 800, lineHeight: 0.85, letterSpacing: -10, color: item.color, fontVariantNumeric: 'tabular-nums' }}>
              <BigCount value={item.value} start={item.start} />
            </span>
            <span style={{ fontSize: 64, fontWeight: 800 }}>{item.label}</span>
          </div>
        ))}
      </div>
    </Safe>
  )
}

/** Un texte du thème : intitulé, nombre de scrutins, date du dernier vote, tels que l'API les publie. */
function ThemeText({ text, delay }: { text: ReelThemeTextDto; delay: number }) {
  const enter = useEnter(delay, 50)
  return (
    <div style={{ ...enter, display: 'flex', flexDirection: 'column', gap: 14, borderRadius: 32, background: NIGHT.panel, padding: '28px 34px 30px' }}>
      <div style={{ fontFamily: FONT_DISPLAY, fontSize: 44, fontWeight: 700, lineHeight: 1.12, letterSpacing: -0.5, display: '-webkit-box', WebkitLineClamp: 3, WebkitBoxOrient: 'vertical', overflow: 'hidden' }}>
        {text.label}
      </div>
      <div style={{ display: 'flex', gap: 24, fontSize: 32, fontWeight: 600, color: NIGHT.inkSoft }}>
        <span>
          <span style={{ fontFamily: FONT_DISPLAY, fontWeight: 800, color: NIGHT.accent }}>{text.scrutin_count}</span> {plural(text.scrutin_count, 'scrutin', 'scrutins')}
        </span>
        {text.last_vote && <span>Dernier vote le {shortDate(text.last_vote)}</span>}
      </div>
    </div>
  )
}

/** Les textes du thème votés le plus récemment, dans l'ordre de l'API : aucun choix éditorial. */
function Texts({ texts }: { texts: ReelThemeTextDto[] }) {
  const head = useEnter(0, 30)
  return (
    <Safe>
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', justifyContent: 'center', gap: 26, paddingBottom: 60 }}>
        <div style={{ ...head, display: 'flex', alignItems: 'center', gap: 24 }}>
          <span style={{ fontSize: 34, fontWeight: 800, letterSpacing: 5, textTransform: 'uppercase', color: NIGHT.accent, whiteSpace: 'nowrap' }}>Derniers textes votés</span>
          <span style={{ flex: 1, height: 3, background: NIGHT.accent }} />
        </div>
        {texts.map((text, index) => (
          <ThemeText key={text.key} text={text} delay={6 + index * 8} />
        ))}
      </div>
    </Safe>
  )
}

/** Reel « Thème » (RM-07) : le thème, les nombres publiés sur sa page, ses derniers textes votés, puis l'adresse du site. */
export function Theme(props: ReelProps) {
  useFonts()
  const { reel, site, themeTexts = [] } = props
  const theme = reel.theme
  if (!theme) throw new Error('Reel sans thème')

  return (
    <>
      <Soundtrack audio={props.audio} />
      <PushedReel
        overlap={PUSH}
        scenes={[
          { node: <TitleHook kicker="Un thème, tous ses votes" title={theme.label} />, length: TITLE_HOOK, label: 'Thème' },
          { node: <Numbers theme={theme} />, length: NUMBERS, label: theme.label },
          ...(themeTexts.length > 0 ? [{ node: <Texts texts={themeTexts} />, length: THEME_TEXTS, label: theme.label }] : []),
          { node: <BrandOutro site={site} note={null} bar={false} />, length: VOTES_OUTRO, label: site },
        ]}
      />
    </>
  )
}
