import type { DeputyMandateDto, DeputyProfileResponse, GroupMembershipDto } from '../types/deputies'

/** 08/07/2024 : la forme des dates d'identité (mandat, groupe, fonction). */
export function formatDay(iso: string) {
  const [y, m, d] = iso.split('-')
  return `${d}/${m}/${y}`
}

/** 1re, 2e… : rang de circonscription ou de législature. */
export function ordinal(n: number, feminine = true) {
  if (n === 1) return feminine ? '1re' : '1er'
  return `${n}e`
}

export function constituencyLabel(
  departmentName: string | null,
  departmentCode: string | null,
  number: number | null,
  long = false,
) {
  const dept = departmentName ?? departmentCode ?? ''
  if (number == null) return dept
  return `${dept}, ${ordinal(number)}${long ? ' circonscription' : ''}`
}

/** Comparaison de noms sans casse ni accents, pour la recherche et le tri. */
export function fold(text: string) {
  return text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase('fr')
}

/** Mandats de la législature la plus récente du député, le plus récent d'abord. */
export function currentLegislatureMandates(profile: DeputyProfileResponse): DeputyMandateDto[] {
  const legislature = Math.max(...profile.mandates.map((m) => m.legislature))
  return profile.mandates
    .filter((m) => m.legislature === legislature)
    .sort((a, b) => (b.took_office ?? '').localeCompare(a.took_office ?? ''))
}

/** Lendemain d'une date ISO `AAAA-MM-JJ`. */
function nextDay(iso: string) {
  const d = new Date(`${iso}T00:00:00Z`)
  d.setUTCDate(d.getUTCDate() + 1)
  return d.toISOString().slice(0, 10)
}

/**
 * Appartenances de groupe, la plus récente d'abord.
 *
 * Un groupe renommé arrive de l'API sous un seul identifiant, mais en deux
 * périodes jointives (l'Assemblée ouvre un nouveau mandat au renommage). Deux
 * périodes jointives au même groupe, avec la même qualité, n'en font qu'une :
 * le député n'a pas changé de groupe.
 */
export function datedMemberships(memberships: GroupMembershipDto[]): GroupMembershipDto[] {
  const ascending = [...memberships].sort((a, b) => a.start.localeCompare(b.start))
  const merged: GroupMembershipDto[] = []
  for (const m of ascending) {
    const last = merged.at(-1)
    if (
      last &&
      last.group_uid === m.group_uid &&
      last.quality === m.quality &&
      last.end != null &&
      nextDay(last.end) === m.start
    ) {
      merged[merged.length - 1] = { ...last, end: m.end, ongoing: m.ongoing }
    } else merged.push(m)
  }
  return merged.reverse()
}

/** Une période datée : « depuis le … », « du … au … ». */
export function periodLabel(start: string | null, end: string | null) {
  if (start && end) return `du ${formatDay(start)} au ${formatDay(end)}`
  if (start) return `depuis le ${formatDay(start)}`
  if (end) return `jusqu'au ${formatDay(end)}`
  return 'dates non publiées'
}

/** Majuscule initiale : les objets de scrutin commencent par « l'ensemble… ». */
export function capitalize(text: string) {
  return text.charAt(0).toLocaleUpperCase('fr') + text.slice(1)
}

/** Route de la fiche d'un député, par son uid de l'Assemblée. */
export function deputyPath(uid: string) {
  return `/deputes/${encodeURIComponent(uid)}`
}
