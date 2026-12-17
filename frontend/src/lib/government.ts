import type { GovernmentDto, GovernmentMemberDto } from '../types/government'

export const GOVERNMENT_PATH = '/gouvernement'

/** Adresse d'un gouvernement ; le gouvernement affiché par défaut garde l'adresse nue. */
export function governmentPath(uid: string, isDefault: boolean) {
  return isDefault ? GOVERNMENT_PATH : `${GOVERNMENT_PATH}/${encodeURIComponent(uid)}`
}

/** Gouvernement affiché sans sélection : celui en cours, à défaut le plus récent. */
export function defaultGovernment(governments: GovernmentDto[]) {
  return governments.find((g) => g.ongoing) ?? governments[0]
}

/** « LECORNU II » devient « Lecornu II » : les chiffres romains restent en capitales. */
export function governmentName(name: string) {
  return name
    .toLocaleLowerCase('fr')
    .split(/(\s+|-)/)
    .map((part) =>
      /^[ivxlc]+$/.test(part) ? part.toUpperCase() : part.charAt(0).toLocaleUpperCase('fr') + part.slice(1),
    )
    .join('')
}

export function personName(p: { first_name: string | null; last_name: string | null }) {
  return [p.first_name, p.last_name].filter(Boolean).join(' ') || 'Nom non publié'
}

/**
 * Composition affichée d'un gouvernement, et ceux qui l'ont quitté en route.
 *
 * Gouvernement en cours : les fonctions en cours. Gouvernement terminé : les
 * fonctions qui courent jusqu'à sa date de fin, c'est-à-dire sa composition au
 * dernier jour. Une fonction terminée plus tôt passe dans « Ont quitté ce
 * gouvernement ». L'ordre protocolaire publié est conservé.
 */
export function composition(government: GovernmentDto) {
  const inPlace = (m: GovernmentMemberDto) =>
    government.ongoing || government.end == null
      ? m.ongoing
      : m.end == null || m.end >= government.end
  return {
    members: government.members.filter(inPlace),
    left: government.members.filter((m) => !inPlace(m)),
  }
}

/** Intitulés de section quand la qualité compte plusieurs membres. */
const QUALITY_HEADINGS: Record<string, string> = {
  Ministre: 'Ministres',
  'Ministre délégué': 'Ministres délégués',
  "Ministre d'État": "Ministres d'État",
  'Ministre d’État': 'Ministres d’État',
  "Secrétaire d'État": "Secrétaires d'État",
  'Secrétaire d’État': 'Secrétaires d’État',
}

/**
 * Membres regroupés par qualité, dans l'ordre publié : une qualité ouvre une
 * section à chaque fois qu'elle change d'un membre au suivant.
 */
export function byQuality(members: GovernmentMemberDto[]) {
  const sections: { quality: string; members: GovernmentMemberDto[] }[] = []
  for (const m of members) {
    const last = sections.at(-1)
    if (last && last.quality === m.quality) last.members.push(m)
    else sections.push({ quality: m.quality, members: [m] })
  }
  return sections.map((s) => ({
    ...s,
    heading: s.members.length > 1 ? (QUALITY_HEADINGS[s.quality] ?? s.quality) : s.quality,
  }))
}
