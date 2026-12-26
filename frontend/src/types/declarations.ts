export type DeclarantCapacity = 'deputy' | 'government_member'

export interface DeclarationsResponse {
  declarations: DeclarantRecord[]
}

export interface DeclarantRecord {
  capacity: DeclarantCapacity
  state: 'published' | 'nothing_published' | 'not_carried'
  pending_since: string | null
  declaration: Declaration | null
}

export interface Declaration {
  kind: string
  deposited_on: string | null
  published_on: string | null
  source_url: string
  read_at: string
  sections: DeclarationSectionData[]
}

export interface DeclarationSectionData {
  kind: string
  state: 'entries' | 'declared_nothing' | 'left_blank'
  notice: string | null
  entries: DeclarationEntry[]
}

export interface DeclarationEntry {
  title: string | null
  detail: string | null
  comment: string | null
  start: string | null
  end: string | null
  kept: boolean | null
  remuneration: { basis: string | null; years: { year: string; amount: string }[] } | null
  holding: {
    valuation: string | null
    income: string | null
    capital_share: string | null
    shares: string | null
    consulting: string | null
    consulting_body: string | null
  } | null
}
