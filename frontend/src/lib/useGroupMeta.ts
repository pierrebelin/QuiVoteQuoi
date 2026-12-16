import { useQuery } from '@tanstack/react-query'
import { fetchJson } from './fetchJson'
import type { GroupListResponse } from '../types/groups'

export interface GroupMeta {
  abbrev: string
  label: string
  color: string | null
}

/**
 * Sigle et couleur des groupes, publiés par l'Assemblée et servis par
 * `/api/groupes` (même clé de cache que la liste des groupes).
 */
export function useGroupMeta() {
  const query = useQuery<GroupListResponse>({
    queryKey: ['groupes'],
    queryFn: () => fetchJson<GroupListResponse>('/api/groupes'),
  })
  const byUid = new Map<string, GroupMeta>()
  for (const g of query.data?.groups ?? []) {
    byUid.set(g.uid, { abbrev: g.abbrev, label: g.label, color: g.color })
  }
  return { groups: query.data?.groups ?? [], byUid }
}
