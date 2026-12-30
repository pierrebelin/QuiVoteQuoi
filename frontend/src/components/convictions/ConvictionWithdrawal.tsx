import { useState } from 'react'
import { useMutation } from '@tanstack/react-query'
import { adminFetch } from '../../lib/adminToken'
import {
  WITHDRAWAL_REASON_LABELS,
  type WithdrawConvictionRequest,
  type WithdrawalReason,
} from '../../types/convictions'

/** CU-04 — Retrait d'une entrée publiée, confirmé avant envoi. */
export function ConvictionWithdrawal({
  id,
  onWithdrawn,
  onCancel,
}: {
  id: number
  onWithdrawn: () => void
  onCancel: () => void
}) {
  const [reason, setReason] = useState<WithdrawalReason | ''>('')
  const [confirmed, setConfirmed] = useState(false)

  const withdraw = useMutation({
    mutationFn: (request: WithdrawConvictionRequest) =>
      adminFetch(`/api/admin/condamnations/${id}/retrait`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(request),
      }),
    onSuccess: onWithdrawn,
  })

  return (
    <div className="space-y-2 rounded border border-line bg-surface px-4 py-3">
      <p className="text-sm font-medium">Retrait de l'entrée n° {id}</p>
      <p className="text-sm text-no">
        L'effacement est irréversible : l'entrée et sa correction en attente sont détruites.
        Seuls la date et le motif du retrait sont gardés.
      </p>

      <label className="block text-sm sm:w-64">
        <span className="text-xs text-ink-faint">Motif</span>
        <select
          value={reason}
          onChange={(e) => {
            setReason(e.target.value as WithdrawalReason | '')
            setConfirmed(false)
          }}
          className="mt-0.5 w-full rounded border border-line bg-canvas px-2 py-1 text-sm focus:border-accent focus:outline-none"
        >
          <option value="">Choisir un motif</option>
          {Object.entries(WITHDRAWAL_REASON_LABELS).map(([code, label]) => (
            <option key={code} value={code}>
              {label}
            </option>
          ))}
        </select>
      </label>

      <label className="flex items-center gap-2 text-sm">
        <input type="checkbox" checked={confirmed} onChange={(e) => setConfirmed(e.target.checked)} />
        Je confirme l'effacement
      </label>

      {withdraw.error && (
        <p role="alert" className="text-sm text-no">
          {withdraw.error.message}
        </p>
      )}

      <div className="flex gap-2">
        <button
          type="button"
          disabled={reason === '' || !confirmed || withdraw.isPending}
          onClick={() => reason !== '' && withdraw.mutate({ reason })}
          className="rounded border border-line px-3 py-1 text-sm text-no disabled:opacity-50"
        >
          Retirer
        </button>
        <button type="button" onClick={onCancel} className="rounded border border-line px-3 py-1 text-sm">
          Fermer
        </button>
      </div>
    </div>
  )
}
