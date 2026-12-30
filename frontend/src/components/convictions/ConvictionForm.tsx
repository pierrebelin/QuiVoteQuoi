import { useState } from 'react'
import { useMutation, useQuery } from '@tanstack/react-query'
import { adminFetch } from '../../lib/adminToken'
import { fetchJson } from '../../lib/fetchJson'
import type { CandidateComparisonResponse } from '../../types/candidates'
import type { DeputyListResponse } from '../../types/deputies'
import type { GovernmentHistoryResponse } from '../../types/government'
import {
  CONVICTION_FIELD_LABELS,
  SOURCE_KIND_LABELS,
  type AdminConviction,
  type ConvictionField,
  type DraftConvictionRequest,
  type DraftOutcomeResponse,
  type OfficialSource,
  type SourceKind,
} from '../../types/convictions'

const FIELD =
  'mt-0.5 w-full rounded border bg-canvas px-2 py-1 text-sm focus:border-accent focus:outline-none'

const EMPTY_SOURCE: OfficialSource = { kind: 'constitutional_council', url: '' }

async function postDraft(
  url: string,
  request: DraftConvictionRequest,
): Promise<DraftOutcomeResponse> {
  const response = await adminFetch(url, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(request),
  })
  return response.json()
}

/** Le serveur refuse par `<champ>: <raison>`. */
function refusedField(message: string): ConvictionField | null {
  const field = message.split(':')[0]
  return field in CONVICTION_FIELD_LABELS ? (field as ConvictionField) : null
}

function initialRequest(entry: AdminConviction | null): DraftConvictionRequest {
  // Une correction sans brouillon en attente part de la version publiée.
  const draft = entry?.draft ?? entry?.published
  return {
    actor_uid: draft?.actor_uid ?? null,
    candidate_id: draft?.candidate_id ?? null,
    wikidata_id: draft?.wikidata_id ?? '',
    court: draft?.court ?? '',
    decided_on: draft?.decided_on ?? '',
    offences: draft?.offences ?? [],
    sentence: draft?.sentence ?? '',
    sources: draft?.sources ?? [EMPTY_SOURCE],
    // Le rappel d'une entrée publiée se règle au contrôle : une correction le refuse.
    reminder_on: entry?.published ? '' : (entry?.reminder_on ?? ''),
    author: draft?.entered_by ?? '',
    duplicate_confirmed: false,
  }
}

/** Personnes proposées par les listes publiques : jamais de saisie libre d'un nom. */
function usePeople() {
  const deputies = useQuery({
    queryKey: ['deputes'],
    queryFn: () => fetchJson<DeputyListResponse>('/api/deputes'),
  })
  const governments = useQuery({
    queryKey: ['gouvernement'],
    queryFn: () => fetchJson<GovernmentHistoryResponse>('/api/gouvernement'),
  })
  const candidates = useQuery({
    queryKey: ['candidats-2027'],
    queryFn: () => fetchJson<CandidateComparisonResponse>('/api/candidats-2027'),
  })

  const actors = new Map<string, string>()
  for (const government of governments.data?.governments ?? []) {
    for (const member of government.members) {
      actors.set(member.actor_uid, `${member.last_name ?? ''} ${member.first_name ?? ''}`)
    }
  }
  for (const deputy of deputies.data?.deputies ?? []) {
    actors.set(deputy.uid, `${deputy.last_name} ${deputy.first_name}`)
  }

  return {
    actors: [...actors].sort((a, b) => a[1].localeCompare(b[1], 'fr')),
    candidates: candidates.data?.candidates ?? [],
    failed: deputies.isError || governments.isError || candidates.isError,
  }
}

export function ConvictionForm({
  entry,
  onSaved,
  onCancel,
}: {
  entry: AdminConviction | null
  onSaved: () => void
  onCancel: () => void
}) {
  const [request, setRequest] = useState(() => initialRequest(entry))
  const [offences, setOffences] = useState(request.offences.join('\n'))
  const people = usePeople()
  const correction = Boolean(entry?.published)

  const save = useMutation({
    mutationFn: (duplicateConfirmed: boolean) =>
      postDraft(
        entry
          ? `/api/admin/condamnations/${entry.id}/${correction ? 'correction' : 'brouillon'}`
          : '/api/admin/condamnations',
        {
          ...request,
          offences: offences.split('\n').filter((line) => line.trim() !== ''),
          duplicate_confirmed: duplicateConfirmed,
        },
      ),
    onSuccess: (outcome) => {
      if (outcome.saved_id !== null) onSaved()
    },
  })

  function change(patch: Partial<DraftConvictionRequest>) {
    setRequest((current) => ({ ...current, ...patch }))
    save.reset()
  }

  function changeSource(index: number, patch: Partial<OfficialSource>) {
    change({
      sources: request.sources.map((source, i) =>
        i === index ? { ...source, ...patch } : source,
      ),
    })
  }

  const message = save.error?.message ?? ''
  const refused = refusedField(message)
  const fieldClass = (field: ConvictionField) =>
    `${FIELD} ${refused === field ? 'border-no' : 'border-line'}`
  const duplicates = save.data?.possible_duplicates ?? []

  // Une fiche absente des listes reste envoyée : elle doit se voir, pas s'afficher « — ».
  const actorMissing = request.actor_uid !== null && !people.actors.some(([uid]) => uid === request.actor_uid)
  const candidateMissing =
    request.candidate_id !== null && !people.candidates.some(({ id }) => id === request.candidate_id)

  const label = (field: ConvictionField) => (
    <span className="text-xs text-ink-faint">{CONVICTION_FIELD_LABELS[field]}</span>
  )

  return (
    <form
      className="space-y-2 rounded border border-accent/30 bg-accent-soft px-4 py-3"
      onSubmit={(e) => {
        e.preventDefault()
        save.mutate(false)
      }}
    >
      <p className="text-sm font-medium">
        {!entry
          ? 'Nouveau brouillon'
          : correction
            ? `Correction de l'entrée n° ${entry.id}`
            : `Brouillon n° ${entry.id}`}
      </p>

      <div className="grid gap-2 sm:grid-cols-3">
        <label className="block text-sm">
          <span className="text-xs text-ink-faint">Député ou membre du Gouvernement</span>
          <select
            value={request.actor_uid ?? ''}
            onChange={(e) => change({ actor_uid: e.target.value || null })}
            className={fieldClass('person')}
          >
            <option value="">—</option>
            {actorMissing && <option value={request.actor_uid ?? ''}>{request.actor_uid} (hors liste)</option>}
            {people.actors.map(([uid, name]) => (
              <option key={uid} value={uid}>
                {name}
              </option>
            ))}
          </select>
        </label>
        <label className="block text-sm">
          <span className="text-xs text-ink-faint">Candidature 2027</span>
          <select
            value={request.candidate_id ?? ''}
            onChange={(e) => change({ candidate_id: e.target.value || null })}
            className={fieldClass('person')}
          >
            <option value="">—</option>
            {candidateMissing && (
              <option value={request.candidate_id ?? ''}>{request.candidate_id} (hors liste)</option>
            )}
            {people.candidates.map((candidate) => (
              <option key={candidate.id} value={candidate.id}>
                {candidate.display_name}
              </option>
            ))}
          </select>
        </label>
        <label className="block text-sm">
          {label('wikidata_id')}
          <input
            value={request.wikidata_id}
            placeholder="Q42"
            onChange={(e) => change({ wikidata_id: e.target.value })}
            className={fieldClass('wikidata_id')}
          />
        </label>
        <label className="block text-sm">
          {label('court')}
          <input
            value={request.court}
            onChange={(e) => change({ court: e.target.value })}
            className={fieldClass('court')}
          />
        </label>
        <label className="block text-sm">
          {label('decided_on')}
          <input
            type="date"
            value={request.decided_on}
            onChange={(e) => change({ decided_on: e.target.value })}
            className={fieldClass('decided_on')}
          />
        </label>
        {!correction && (
          <label className="block text-sm">
            {label('reminder_on')}
            <input
              type="date"
              value={request.reminder_on}
              onChange={(e) => change({ reminder_on: e.target.value })}
              className={fieldClass('reminder_on')}
            />
          </label>
        )}
      </div>
      {people.failed && (
        <p className="text-xs text-no">Une liste de personnes n'a pas pu être chargée.</p>
      )}

      <label className="block text-sm">
        {label('offences')}
        <span className="text-xs text-ink-faint"> — une par ligne, mot pour mot</span>
        <textarea
          rows={3}
          value={offences}
          onChange={(e) => {
            setOffences(e.target.value)
            save.reset()
          }}
          className={fieldClass('offences')}
        />
      </label>
      <label className="block text-sm">
        {label('sentence')}
        <textarea
          rows={2}
          value={request.sentence}
          onChange={(e) => change({ sentence: e.target.value })}
          className={fieldClass('sentence')}
        />
      </label>

      <fieldset className="space-y-1">
        <legend>{label('sources')}</legend>
        <p className="text-xs text-ink-soft">
          Une déchéance prononcée par le Conseil constitutionnel est une source. Ce qu'elle
          ne dit pas vient d'une autre source officielle.
        </p>
        {request.sources.map((source, index) => (
          <div key={index} className="flex flex-wrap items-center gap-2">
            <select
              aria-label="Nature de la source"
              value={source.kind}
              onChange={(e) => changeSource(index, { kind: e.target.value as SourceKind })}
              className={`${fieldClass('sources')} sm:w-64`}
            >
              {Object.entries(SOURCE_KIND_LABELS).map(([kind, name]) => (
                <option key={kind} value={kind}>
                  {name}
                </option>
              ))}
            </select>
            <input
              aria-label="Lien de la source"
              type="url"
              value={source.url}
              placeholder="https://"
              onChange={(e) => changeSource(index, { url: e.target.value })}
              className={`${fieldClass('sources')} min-w-0 flex-1`}
            />
            {request.sources.length > 1 && (
              <button
                type="button"
                onClick={() =>
                  change({ sources: request.sources.filter((_, i) => i !== index) })
                }
                className="text-xs text-ink-soft hover:text-ink"
              >
                Retirer
              </button>
            )}
          </div>
        ))}
        <button
          type="button"
          onClick={() => change({ sources: [...request.sources, EMPTY_SOURCE] })}
          className="text-xs text-accent"
        >
          Ajouter une source
        </button>
      </fieldset>

      <label className="block text-sm sm:w-64">
        {label('author')}
        <input
          value={request.author}
          onChange={(e) => change({ author: e.target.value })}
          className={fieldClass('author')}
        />
      </label>

      {save.error && (
        <p role="alert" className="text-xs text-no">
          {refused ? `${CONVICTION_FIELD_LABELS[refused]} — ${message}` : message}
        </p>
      )}

      {duplicates.length > 0 && (
        <div role="alert" className="text-xs">
          <p>
            Même personne, même juridiction et même date que l'entrée n°{' '}
            {duplicates.join(', ')}. Rien n'a été enregistré.
          </p>
          <button
            type="button"
            disabled={save.isPending}
            onClick={() => save.mutate(true)}
            className="mt-1 rounded border border-line bg-surface px-2 py-0.5"
          >
            Enregistrer comme entrée distincte
          </button>
        </div>
      )}

      <div className="flex items-center gap-3">
        <button
          type="submit"
          disabled={save.isPending}
          className="rounded bg-accent px-3 py-1 text-sm font-medium text-surface hover:bg-accent-strong disabled:opacity-40"
        >
          {save.isPending ? 'Enregistrement…' : 'Enregistrer le brouillon'}
        </button>
        <button type="button" onClick={onCancel} className="text-sm text-ink-soft hover:text-ink">
          Annuler
        </button>
      </div>
    </form>
  )
}
