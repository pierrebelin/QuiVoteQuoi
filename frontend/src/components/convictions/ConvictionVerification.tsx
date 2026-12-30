import { useState } from 'react'
import { useMutation } from '@tanstack/react-query'
import { adminFetch } from '../../lib/adminToken'
import {
  SOURCE_KIND_LABELS,
  type AdminConviction,
  type PublishedVersion,
  type ScheduleReminderRequest,
} from '../../types/convictions'

/** CU-03 — Contrôle d'une entrée publiée : sources, vérification et date de rappel. */
export function ConvictionVerification({
  entry,
  published,
  onDone,
  onCancel,
}: {
  entry: AdminConviction
  published: PublishedVersion
  onDone: () => void
  onCancel: () => void
}) {
  const [reminder, setReminder] = useState(entry.reminder_on ?? '')

  const verify = useMutation({
    mutationFn: () =>
      adminFetch(`/api/admin/condamnations/${entry.id}/verification`, { method: 'POST' }),
    onSuccess: onDone,
  })

  const schedule = useMutation({
    mutationFn: (request: ScheduleReminderRequest) =>
      adminFetch(`/api/admin/condamnations/${entry.id}/rappel`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(request),
      }),
    onSuccess: onDone,
  })

  const pending = verify.isPending || schedule.isPending
  const error = verify.error ?? schedule.error

  return (
    <div className="space-y-2 rounded border border-accent/30 bg-accent-soft px-4 py-3">
      <p className="text-sm font-medium">Contrôle de l'entrée n° {entry.id}</p>
      <p className="text-sm">
        {published.court} · {published.decided_on} · vérifiée le {published.verified_on}
      </p>

      {(entry.verification_due || entry.reminder_due || entry.without_fiche) && (
        <ul className="text-sm text-abstain">
          {entry.verification_due && <li>À revérifier</li>}
          {entry.reminder_due && <li>Rappel échu : contrôler une réhabilitation</li>}
          {entry.without_fiche && <li>Sans fiche</li>}
        </ul>
      )}

      <ul className="space-y-0.5 text-sm">
        {published.sources.map((source) => (
          <li key={source.url}>
            {SOURCE_KIND_LABELS[source.kind]} :{' '}
            <a href={source.url} target="_blank" rel="noreferrer" className="break-all text-accent">
              {source.url}
            </a>
          </li>
        ))}
      </ul>

      <button
        type="button"
        disabled={pending}
        onClick={() => verify.mutate()}
        className="rounded bg-accent px-3 py-1 text-sm font-medium text-surface disabled:opacity-50"
      >
        Confirmer que l'entrée reste exacte
      </button>

      <div className="flex flex-wrap items-end gap-2">
        <label className="block text-sm">
          <span className="text-xs text-ink-faint">Date de rappel</span>
          <input
            type="date"
            value={reminder}
            onChange={(e) => setReminder(e.target.value)}
            className="mt-0.5 block rounded border border-line bg-canvas px-2 py-1 text-sm focus:border-accent focus:outline-none"
          />
        </label>
        <button
          type="button"
          disabled={pending || reminder === ''}
          onClick={() => schedule.mutate({ reminder_on: reminder })}
          className="rounded border border-line bg-surface px-3 py-1 text-sm disabled:opacity-50"
        >
          Enregistrer le rappel
        </button>
        {entry.reminder_on && (
          <button
            type="button"
            disabled={pending}
            onClick={() => schedule.mutate({ reminder_on: null })}
            className="rounded border border-line bg-surface px-3 py-1 text-sm disabled:opacity-50"
          >
            Supprimer le rappel
          </button>
        )}
      </div>

      {error && (
        <p role="alert" className="text-sm text-no">
          {error.message}
        </p>
      )}

      <button type="button" onClick={onCancel} className="rounded border border-line px-3 py-1 text-sm">
        Fermer
      </button>
    </div>
  )
}
