import type { GovernmentDto, GovernmentMemberDto } from '../types/government'

export const GOVERNMENT_PATH = '/gouvernement'

/** Paramètre d'adresse du membre dont la fiche est ouverte en tiroir. */
export const MEMBER_PARAM = 'membre'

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

/** Une fonction d'un membre, avec le gouvernement où il l'a exercée. */
export interface MemberTerm {
  member: GovernmentMemberDto
  government: GovernmentDto
}

/** Fonctions d'une personne dans tous les gouvernements, la plus récente d'abord. */
export function memberTerms(governments: GovernmentDto[], actorUid: string): MemberTerm[] {
  return governments
    .flatMap((government) =>
      government.members.filter((m) => m.actor_uid === actorUid).map((member) => ({ member, government })),
    )
    .sort((a, b) => b.member.start.localeCompare(a.member.start))
}

/** Intitulé court comparable : même normalisation que le rapprochement des prédécesseurs. */
function comparableLabel(label: string) {
  return label.replace(/\u2019/g, "'").split(/\s+/).filter(Boolean).join(' ')
}

/**
 * Fonctions successives sur un même portefeuille réunies : un bloc s'ouvre à
 * chaque changement d'intitulé court d'une fonction à la suivante. Le titulaire
 * précédent est celui de la fonction la plus ancienne du bloc, le suivant celui
 * de la plus récente.
 */
export function termsByOffice(terms: MemberTerm[]) {
  const blocks: { office: string; terms: MemberTerm[] }[] = []
  for (const t of terms) {
    const last = blocks.at(-1)
    if (last && comparableLabel(last.office) === comparableLabel(t.member.office.short_label)) last.terms.push(t)
    else blocks.push({ office: t.member.office.short_label, terms: [t] })
  }
  return blocks.map((b) => ({
    ...b,
    predecessor: b.terms.at(-1)!.member.predecessor,
    successor: b.terms[0].member.successor,
  }))
}
