/** Réponses de `/api/deputes` (src/api/deputy_dto.rs, deputy_vote_dto.rs, deputy_initiative_dto.rs). */

export interface ConstituencyDto {
  department_code: string
  department_name: string | null
  number: number | null
}

export interface DeputyListItemDto {
  uid: string
  civility: string | null
  first_name: string
  last_name: string
  official_url: string | null
  constituency: ConstituencyDto | null
  mandate: {
    ongoing: boolean
    took_office: string | null
    ended: string | null
    end_cause: string | null
  }
  /** Groupe actuel ; pour un mandat terminé, le dernier groupe. */
  group: {
    status: 'ongoing' | 'ended' | 'unpublished'
    uid: string | null
    label: string | null
    ended: string | null
  }
}

export interface DeputyListResponse {
  legislature: number
  deputies: DeputyListItemDto[]
}

export interface DeputyMandateDto {
  uid: string
  legislature: number
  department_code: string | null
  department_name: string | null
  constituency_number: number | null
  took_office: string | null
  ended: string | null
  ongoing: boolean
  entry_cause: string | null
  end_cause: string | null
  resumed_mandate_uid: string | null
  substitute: { uid: string; name: string | null; start: string | null; end: string | null } | null
}

export interface DeputyFunctionDto {
  body_uid: string
  body_kind: string
  body_label: string
  quality: string
  label: string
  start: string
  end: string | null
  ongoing: boolean
}

export interface GroupPresidencyDto {
  group_uid: string
  group_label: string
  start: string
  end: string | null
  ongoing: boolean
}

export interface GroupMembershipDto {
  group_uid: string
  group_label: string
  quality: string
  start: string
  end: string | null
  ongoing: boolean
}

export interface DeputyProfileResponse {
  uid: string
  full_name: string
  official_url: string | null
  profession: { label: string | null; category: string | null; family: string | null } | null
  mandates: DeputyMandateDto[]
  functions: DeputyFunctionDto[]
  group_presidencies: GroupPresidencyDto[]
  group_memberships: GroupMembershipDto[]
}

export interface MandatePeriodDto {
  took_office: string
  ended: string | null
  end_cause: string | null
}

/** Groupe à une date : `published` faux quand l'Assemblée n'en publie aucun. */
export interface DatedGroupDto {
  published: boolean
  uid: string | null
  label: string | null
}

export type DeputyPosition = 'for' | 'against' | 'abstention' | 'not_voting'

export interface DeputyVoteDto {
  scrutin_uid: string
  number: string
  date: string
  subject: string
  ballot_type_label: string
  outcome_label: string
  position: DeputyPosition
  cause: string | null
  by_delegation: boolean
  group: DatedGroupDto
  themes: string[]
  correction: { claimed_position: DeputyPosition; malfunction: boolean } | null
  official_url: string
}

export interface DeputyVotesResponse {
  page: number
  per_page: number
  total: number
  total_pages: number
  without_theme: number | null
  coverage_note: string
  mandate_periods: MandatePeriodDto[]
  votes: DeputyVoteDto[]
}

export interface DeputyParticipationResponse {
  took_part: number
  held: number
  not_voting: { cause: string | null; count: number }[]
  rule: string
  coverage_note: string
  mandate_periods: MandatePeriodDto[]
}

interface PageFacts {
  page: number
  per_page: number
  total: number
  total_pages: number
}

export interface DeputyDossierDto {
  dossier_uid: string
  title: string
  deposited_on: string | null
  group: DatedGroupDto
  reference_date: string | null
  official_url: string | null
}

export interface DeputyAmendmentDto {
  amendment_uid: string
  number: string
  deposited_on: string | null
  role: 'author' | 'cosignatory'
  target_title: string
  fate_label: string
  deputy_group: DatedGroupDto
  deputy_group_origin: string
  author: { uid: string; name: string; group: DatedGroupDto } | null
  official_url: string | null
}

export interface DeputyExplanationDto {
  sitting_record_uid: string
  sitting_date: string
  /** Un scrutin, ou plusieurs pour une explication de vote commune. */
  scrutins: { uid: string; number: string | null }[]
  heading: string
  text: string
  group: DatedGroupDto
  group_basis: string
  official_url: string
}

export type InitiativePage<T> = PageFacts & { items: T[] }
