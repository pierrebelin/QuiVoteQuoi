import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { formatLongDate } from '../../lib/budgetFormat'
import {
  capacityChoices,
  HATVP_DIRECTORY,
  openingCapacity,
  pendingNotice,
  shownRecords,
  stateTitle,
  wealthPointer,
} from '../../lib/declarations'
import { fetchJson } from '../../lib/fetchJson'
import type { DeclarantCapacity, DeclarantRecord, DeclarationsResponse } from '../../types/declarations'
import { OutLink } from '../deputies/shared'
import { ErrorPanel, Loading } from '../ui'
import DeclarationSection from './DeclarationSection'
import { FOCUS } from '../SheetControls'

const CHOICES: Record<DeclarantCapacity, string> = {
  deputy: 'Comme député',
  government_member: 'Comme membre du Gouvernement',
}

const CAPACITIES: Record<DeclarantCapacity, string> = {
  deputy: 'Au titre du mandat de député',
  government_member: 'Au titre des fonctions de membre du Gouvernement',
}

const KINDS: Record<string, string> = {
  di: 'Déclaration d’intérêts',
  dim: 'Déclaration d’intérêts modificative',
}

/**
 * Déclarations d'intérêts d'une personne, une section par qualité, jamais fusionnées ;
 * avec les deux qualités, une seule est montrée à la fois. `titled` : la section qui
 * l'accueille porte déjà le titre « Déclaré à la HATVP ».
 */
export default function Declarations({
  uid,
  capacity,
  titled = false,
}: {
  uid: string
  capacity: DeclarantCapacity
  titled?: boolean
}) {
  const [chosen, setChosen] = useState<DeclarantCapacity | null>(null)
  const query = useQuery<DeclarationsResponse>({
    queryKey: ['declarations', uid],
    queryFn: () => fetchJson(`/api/acteurs/${uid}/declarations`),
  })

  if (query.isLoading) return <Loading>Chargement des déclarations…</Loading>
  if (query.isError) return <ErrorPanel error={query.error} />

  const records = shownRecords(query.data!, capacity)
  const choices = capacityChoices(records)
  const selected = chosen ?? openingCapacity(records, capacity)
  return (
    <div className="flex flex-col gap-10">
      {choices.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {choices.map((choice) => (
            <button
              key={choice}
              type="button"
              aria-pressed={choice === selected}
              onClick={() => setChosen(choice)}
              className={`rounded-full border px-3.5 py-2 text-sm font-semibold ${FOCUS} ${
                choice === selected ? 'border-accent bg-surface text-accent-ink' : 'border-line text-ink-soft'
              }`}
            >
              {CHOICES[choice]}
            </button>
          ))}
        </div>
      )}
      {records
        .filter((record) => choices.length === 0 || record.capacity === selected)
        .map((record) => (
          <Record key={record.capacity} record={record} titled={titled} />
        ))}
      <p className="text-xs text-ink-faint">
        Source : Haute Autorité pour la transparence de la vie publique (HATVP) · Licence Ouverte
      </p>
    </div>
  )
}

function Record({ record, titled }: { record: DeclarantRecord; titled: boolean }) {
  const { declaration } = record
  const pending = pendingNotice(record)
  const wealth = wealthPointer(record.capacity)
  return (
    <section>
      <p className="text-[13px] font-semibold text-ink-faint">{CAPACITIES[record.capacity]}</p>
      {!(titled && record.state === 'published') && <h3 className="heading-3 mt-1 text-ink">{stateTitle(record)}</h3>}
      {declaration && (
        <p className="mt-2 text-[15px] text-ink-soft">
          {KINDS[declaration.kind] ?? declaration.kind}
          {declaration.deposited_on && ` · déposée le ${formatLongDate(declaration.deposited_on)}`}
          {' · '}
          <OutLink href={declaration.source_url}>Voir sur le site de la HATVP</OutLink>
        </p>
      )}
      {declaration && (
        <p className="mt-2 text-[15px] text-ink-soft">
          Les textes sont ceux de la personne déclarante. Ce site ne corrige, ne résume et ne totalise rien.
        </p>
      )}
      {pending && <p className="mt-2 text-[15px] text-ink-soft">{pending}</p>}
      {record.state !== 'published' && (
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
      {wealth && (
        <p className="mt-4 text-[15px] text-ink-soft">
          La déclaration de patrimoine n’est pas reprise par ce site.{' '}
          <OutLink href={wealth}>La consulter sur le site de la HATVP</OutLink>
        </p>
      )}
    </section>
  )
}
