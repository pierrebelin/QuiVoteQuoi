export type SourceKind =
  | 'constitutional_council'
  | 'official_gazette'
  | 'court_statement'
  | 'prosecutor_statement'

export type FicheKind = 'deputy' | 'government_member' | 'candidate'

export interface PublicConvictionsResponse {
  convictions: PublicConviction[]
}

export interface PublicConviction {
  offences: string[]
  court: string
  decided_on: string
  sentence: string
  sources: OfficialSource[]
  verified_on: string
}

export interface AdminConvictionsResponse {
  entries: AdminConviction[]
}

export interface AdminConviction {
  id: number
  fiches: Fiche[]
  draft: DraftVersion | null
  published: PublishedVersion | null
  reminder_on: string | null
  verification_due: boolean
  reminder_due: boolean
  without_fiche: boolean
}

export interface ScheduleReminderRequest {
  reminder_on: string | null
}

export interface Fiche {
  kind: FicheKind
  id: string
  name: string
}

export interface OfficialSource {
  kind: SourceKind
  url: string
}

export interface ConvictionContent {
  actor_uid: string | null
  candidate_id: string | null
  wikidata_id: string
  court: string
  decided_on: string
  offences: string[]
  sentence: string
  sources: OfficialSource[]
}

export interface DraftVersion extends ConvictionContent {
  entered_by: string
  revision: number
}

export interface PublishedVersion extends ConvictionContent {
  entered_by: string
  reviewed_by: string
  first_published_on: string
  verified_on: string
}

export interface DraftConvictionRequest {
  actor_uid: string | null
  candidate_id: string | null
  wikidata_id: string
  court: string
  decided_on: string
  offences: string[]
  sentence: string
  sources: OfficialSource[]
  reminder_on: string
  author: string
  duplicate_confirmed: boolean
}

export interface DraftOutcomeResponse {
  saved_id: number | null
  possible_duplicates: number[]
}

export interface PublishConvictionRequest {
  definitive: boolean
  sources_name_person: boolean
  right_person: boolean
  revision: number
  reviewer: string
}

export type WithdrawalReason =
  | 'rehabilitation'
  | 'amnesty'
  | 'annulment'
  | 'error'
  | 'source_unavailable'
  | 'out_of_scope'

export interface WithdrawConvictionRequest {
  reason: WithdrawalReason
}

export const WITHDRAWAL_REASON_LABELS: Record<WithdrawalReason, string> = {
  rehabilitation: 'Réhabilitation',
  amnesty: 'Amnistie',
  annulment: 'Annulation',
  error: 'Erreur',
  source_unavailable: 'Source indisponible',
  out_of_scope: 'Sortie du champ du registre',
}

export type ConvictionField =
  | 'person'
  | 'wikidata_id'
  | 'court'
  | 'decided_on'
  | 'offences'
  | 'sentence'
  | 'sources'
  | 'reminder_on'
  | 'author'

export const CONVICTION_FIELD_LABELS: Record<ConvictionField, string> = {
  person: 'Personne',
  wikidata_id: 'Identifiant Wikidata',
  court: 'Juridiction',
  decided_on: 'Date de la décision',
  offences: 'Infractions',
  sentence: 'Peine',
  sources: 'Sources officielles',
  reminder_on: 'Date de rappel',
  author: 'Auteur de la saisie',
}

export const SOURCE_KIND_LABELS: Record<SourceKind, string> = {
  constitutional_council: 'Conseil constitutionnel',
  official_gazette: 'Journal officiel',
  court_statement: 'Communiqué de juridiction',
  prosecutor_statement: 'Communiqué de parquet',
}

export const FICHE_KIND_LABELS: Record<FicheKind, string> = {
  deputy: 'Député',
  government_member: 'Membre du Gouvernement',
  candidate: 'Candidature 2027',
}
