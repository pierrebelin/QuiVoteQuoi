import { useQuery } from '@tanstack/react-query'
import portraitIds from '../content/actorPortraitIds.json'

/**
 * Portraits des députés et des membres du Gouvernement, servis depuis
 * `public/portraits/` (`<uid>.webp`, 240 px). Images libres de Wikimedia
 * Commons, recadrées à l'identique pour tous ; `scripts/build-actor-portraits.py`
 * décrit la récolte. Les deux fichiers de `content/` en sont le produit : ne pas les
 * modifier à la main.
 *
 * Les listes n'ont besoin que de savoir qui a une photo (`actorPortraitIds`) ;
 * les crédits, plus lourds, ne sont chargés que sur une fiche et sur la page
 * de crédits.
 */
export interface ActorPortraitCredit {
  name: string
  file: string
  page: string
  author: string
  license: string
  license_url: string | null
  /** Année de prise de vue, `null` si la source ne la publie pas. */
  year: string | null
}

const WITH_PORTRAIT = new Set<string>(portraitIds)

export function actorPortraitSrc(uid: string): string | null {
  return WITH_PORTRAIT.has(uid) ? `/portraits/${uid}.webp` : null
}

export function useActorPortraitCredits(enabled = true) {
  return useQuery({
    queryKey: ['actor-portrait-credits'],
    queryFn: async () =>
      (await import('../content/actorPortraitCredits.json')).default as Record<string, ActorPortraitCredit>,
    staleTime: Infinity,
    enabled,
  })
}
