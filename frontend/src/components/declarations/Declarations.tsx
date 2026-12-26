import { useQuery } from '@tanstack/react-query'
import { formatLongDate } from '../../lib/budgetFormat'
import { pendingNotice, shownRecords, stateTitle } from '../../lib/declarations'
import { fetchJson } from '../../lib/fetchJson'
import type { DeclarantCapacity, DeclarantRecord, DeclarationsResponse } from '../../types/declarations'
import { OutLink } from '../deputies/shared'
import { ErrorPanel, Loading } from '../ui'
import DeclarationSection from './DeclarationSection'

const HATVP_DIRECTORY = 'https://www.hatvp.fr/consulter-les-declarations/'

const CAPACITIES: Record<DeclarantCapacity, string> = {
  deputy: 'Au titre du mandat de député',
  government_member: 'Au titre des fonctions de membre du Gouvernement',
}

const KINDS: Record<string, string> = {
  di: 'Déclaration d’intérêts',
  dim: 'Déclaration d’intérêts modificative',
}

/** Déclarations d'intérêts d'une personne, une section par qualité, jamais fusionnées. */
export default function Declarations({ uid, capacity }: { uid: string; capacity: DeclarantCapacity }) {
  const query = useQuery<DeclarationsResponse>({
    queryKey: ['declarations', uid],
    queryFn: () => fetchJson(`/api/acteurs/${uid}/declarations`),
  })

  if (query.isLoading) return <Loading>Chargement des déclarations…</Loading>
  if (query.isError) return <ErrorPanel error={query.error} />

  const records = shownRecords(query.data!, capacity)
  return (
    <div className="flex flex-col gap-10">
      {records.map((record) => (
        <Record key={record.capacity} record={record} />
      ))}
      <p className="text-xs text-ink-faint">
        Source : Haute Autorité pour la transparence de la vie publique (HATVP) · Licence Ouverte
      </p>
    </div>
  )
}

function Record({ record }: { record: DeclarantRecord }) {
  const { declaration } = record
  const pending = pendingNotice(record)
  return (
    <section>
      <p className="text-[13px] font-semibold text-ink-faint">{CAPACITIES[record.capacity]}</p>
      <h3 className="heading-3 mt-1 text-ink">{stateTitle(record)}</h3>
      {declaration && (
        <p className="mt-2 text-[15px] text-ink-soft">
          {KINDS[declaration.kind] ?? declaration.kind}
          {declaration.deposited_on && ` · déposée le ${formatLongDate(declaration.deposited_on)}`}
          {' · '}
          <OutLink href={declaration.source_url}>Voir sur le site de la HATVP</OutLink>
        </p>
      )}
      {pending && <p className="mt-2 text-[15px] text-ink-soft">{pending}</p>}
      {record.state === 'not_carried' && (
        <p className="mt-2 text-[15px]">
          <OutLink href={HATVP_DIRECTORY}>Annuaire des déclarations de la HATVP</OutLink>
        </p>
      )}
      {declaration && (
        <ul className="mt-4 border-t border-line">
          {declaration.sections.map((section) => (
            <DeclarationSection key={section.kind} section={section} declaration={declaration} />
          ))}
        </ul>
      )}
    </section>
  )
}
