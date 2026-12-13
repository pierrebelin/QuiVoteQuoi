import type { ComponentType } from 'react'
import { Composition, type CalculateMetadataFunction } from 'remotion'
import essai from '../samples/essai.json'
import nouveaute from '../samples/nouveaute.json'
import programmes from '../samples/programmes.json'
import theme from '../samples/theme.json'
import votes from '../samples/votes.json'
import { Essai, essaiDuration } from './compositions/Essai'
import { Programmes } from './compositions/Programmes'
import { SiteNews } from './compositions/SiteNews'
import { Story } from './compositions/Story'
import { Theme } from './compositions/Theme'
import { Votes } from './compositions/Votes'
import { FPS, HEIGHT, POST_HEIGHT, WIDTH } from './theme'
import { scenesOf, stillFrames } from './timeline'
import type { ReelProps } from './types'

/** La durée suit le nombre de cartes : 90 s au plus pour l'ensemble des cartes (T7). */
const calculateMetadata: CalculateMetadataFunction<ReelProps> = ({ props }) => ({
  durationInFrames: scenesOf(props).total,
})

/** Post : même durée, et les images à tirer pour le carrousel (`scripts/stills.mjs`). */
const calculatePostMetadata: CalculateMetadataFunction<ReelProps> = ({ props }) => {
  const post = { ...props, post: true }
  return { durationInFrames: scenesOf(post).total, props: { ...post, stillFrames: stillFrames(post) } }
}

/**
 * Les exemples de `samples/` servent au studio et à la vérification 1 :
 * `votes.json` reprend la semaine publique du 16 novembre 2026, les trois
 * autres sont illustratifs. En production, `scripts/prepare.mjs` passe les
 * propriétés lues sur l'API (`--props`).
 */
const COMPOSITIONS: { id: string; component: ComponentType<ReelProps>; sample: unknown }[] = [
  { id: 'Votes', component: Votes, sample: votes },
  { id: 'Programmes', component: Programmes, sample: programmes },
  { id: 'SiteNews', component: SiteNews, sample: nouveaute },
  { id: 'Theme', component: Theme, sample: theme },
]

export function Root() {
  return (
    <>
      {COMPOSITIONS.map(({ id, component, sample }) => (
        <Composition
          key={id}
          id={id}
          component={component}
          width={WIDTH}
          height={HEIGHT}
          fps={FPS}
          durationInFrames={1}
          defaultProps={sample as ReelProps}
          calculateMetadata={calculateMetadata}
        />
      ))}
      {/* Réel d'essai : un seul scrutin, choisi par le site, dans la DA du carrousel, en vidéo seulement (RM-06). */}
      <Composition
        id="VotesEssai"
        component={Essai}
        width={WIDTH}
        height={HEIGHT}
        fps={FPS}
        durationInFrames={essaiDuration()}
        defaultProps={essai as unknown as ReelProps}
      />
      {/* Post du jour : mêmes scènes en 4:5, dont `scripts/stills.mjs` tire une image par scène. */}
      {COMPOSITIONS.map(({ id, component, sample }) => (
        <Composition
          key={`${id}Post`}
          id={`${id}Post`}
          component={component}
          width={WIDTH}
          height={POST_HEIGHT}
          fps={FPS}
          durationInFrames={1}
          defaultProps={{ ...(sample as ReelProps), post: true }}
          calculateMetadata={calculatePostMetadata}
        />
      ))}
      {/* Story d'annonce du post du jour : image fixe, titre du sujet (`scripts/prepare.mjs`). */}
      {COMPOSITIONS.map(({ id, sample }) => (
        <Composition
          key={`${id}Story`}
          id={`${id}Story`}
          component={Story}
          width={WIDTH}
          height={HEIGHT}
          fps={FPS}
          durationInFrames={1}
          defaultProps={sample as ReelProps}
        />
      ))}
    </>
  )
}
