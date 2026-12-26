import type { DeclarantCapacity, DeclarantRecord, DeclarationSectionData, DeclarationsResponse } from '../types/declarations'
import { formatLongDate } from './budgetFormat.ts'

export interface TextPart {
  text: string
  withheld: boolean
}

export interface SectionRow {
  label: string
  mark: string | null
  openable: boolean
}

export const HATVP_DIRECTORY = 'https://www.hatvp.fr/consulter-les-declarations/'

/** Mention que la HATVP écrit à la place d'une donnée qu'elle occulte. */
const WITHHELD_MARKER = '[Données non publiées]'

const STATE_TITLES: Record<DeclarantRecord['state'], string> = {
  published: 'Déclaré à la HATVP',
  nothing_published: 'Aucune déclaration d\'intérêts publiée par la HATVP à ce jour.',
  not_carried: 'Déclarations non reprises par ce site',
}

const SECTION_LABELS: Record<string, string> = {
  professional_activities: 'Activités professionnelles',
  consulting_activities: 'Activités de consultant',
  governing_bodies: 'Organes dirigeants',
  financial_holdings: 'Participations financières',
  spouse_activity: 'Activité du conjoint',
  volunteer_roles: 'Fonctions bénévoles',
  elective_mandates: 'Mandats électifs',
  collaborators: 'Collaborateurs parlementaires',
  observations: 'Observations',
}

export function splitWithheld(text: string): TextPart[] {
  return text
    .split(WITHHELD_MARKER)
    .flatMap((written, index) => [
      ...(index > 0 ? [{ text: 'Donnée non publiée par la HATVP', withheld: true }] : []),
      { text: written, withheld: false },
    ])
    .filter((part) => part.text !== '')
}

/** Le nombre reste écrit comme déclaré : seule l'unité absente est ajoutée. */
export function withUnit(value: string, unit: '€' | '%'): string {
  return /^\d+(?:[ \u00a0\u202f]\d{3})*(?:[.,]\d+)?$/.test(value) ? `${value}\u00a0${unit}` : value
}

export function stateTitle(record: DeclarantRecord): string {
  return STATE_TITLES[record.state]
}

export function pendingNotice(record: DeclarantRecord): string | null {
  if (!record.pending_since) return null
  return `Une déclaration déposée le ${formatLongDate(record.pending_since)} n'est pas encore publiée.`
}

export function sectionRow(section: DeclarationSectionData): SectionRow {
  const mark = { entries: null, declared_nothing: 'Néant déclaré', left_blank: 'Rubrique laissée vide' }[section.state]
  return { label: SECTION_LABELS[section.kind] ?? section.kind, mark, openable: section.state === 'entries' }
}

/** Les qualités entre lesquelles choisir ; aucune quand la personne n'en a qu'une. */
export function capacityChoices(records: DeclarantRecord[]): DeclarantCapacity[] {
  return records.length > 1 ? records.map((record) => record.capacity) : []
}

export function openingCapacity(records: DeclarantRecord[], page: DeclarantCapacity): DeclarantCapacity {
  return records.some((record) => record.capacity === page) ? page : records[0].capacity
}

/** Le patrimoine d'un membre du Gouvernement n'est pas repris : la page renvoie à la HATVP (RM-02). */
export function wealthPointer(capacity: DeclarantCapacity): string | null {
  return capacity === 'government_member' ? HATVP_DIRECTORY : null
}

/** Une réponse sans qualité ne permet de rien conclure : la personne n'est pas reprise. */
export function shownRecords(response: DeclarationsResponse, capacity: DeclarantCapacity): DeclarantRecord[] {
  if (response.declarations.length > 0) return response.declarations
  return [{ capacity, state: 'not_carried', pending_since: null, declaration: null }]
}
