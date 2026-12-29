import { PoliticalLogo } from '../PoliticalLogo'
import PortraitFrame from '../PortraitFrame'
import { PARTIES } from '../../content/logos'
import { PORTRAITS } from '../../content/portraits'
import type { CandidateDto } from '../../types/candidates'

/** Identité visuelle du premier parti déclaré : une candidature sans parti
 * sourcé n'en reçoit aucune, plutôt qu'une appartenance déduite. */
function partyOf(candidate: CandidateDto) {
  const organization = candidate.political_organizations[0]
  return organization ? PARTIES[organization.label] : undefined
}

/** Sans logo référencé, pas de plaque : un sigle reconstitué pour un parti
 * que l'Assemblée ne nomme pas serait une invention du site. */
export function CandidateLogo({ candidate, className }: { candidate: CandidateDto; className?: string }) {
  const party = partyOf(candidate)
  if (!party) return null
  return <PoliticalLogo logo={party.logo} fallback="" color={party.color} className={className} />
}

/** Portrait libre de la candidature, ou silhouette neutre : la liste garde le
 * même alignement, qu'une photo existe ou non. */
export function CandidatePortrait({ candidate, className }: { candidate: CandidateDto; className: string }) {
  return <PortraitFrame src={PORTRAITS[candidate.id]?.src ?? null} className={className} imageClassName="object-[50%_20%]" />
}
