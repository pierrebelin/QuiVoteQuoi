import { useState } from 'react'
import { useMutation, useQuery } from '@tanstack/react-query'
import { AdminTokenField } from '../components/AdminTokenField'
import { ConvictionForm } from '../components/convictions/ConvictionForm'
import { ConvictionReview } from '../components/convictions/ConvictionReview'
import { ConvictionVerification } from '../components/convictions/ConvictionVerification'
import { ConvictionWithdrawal } from '../components/convictions/ConvictionWithdrawal'
import { adminFetch } from '../lib/adminToken'
import {
  FICHE_KIND_LABELS,
  type AdminConviction,
  type AdminConvictionsResponse,
} from '../types/convictions'

/**
 * CU-01 — Saisie des condamnations. Sans lien public ; brouillons lus et
 * écrits avec le jeton du jour seulement.
 */
export default function ConvictionAdminPage() {
  // `undefined` : formulaire fermé ; `null` : nouveau brouillon.
  const [edited, setEdited] = useState<AdminConviction | null | undefined>(undefined)

  const [decided, setDecided] = useState<{
    action: 'review' | 'verify' | 'withdraw'
    id: number
  } | null>(null)

  const list = useQuery({
    queryKey: ['condamnations-administration'],
    queryFn: (): Promise<AdminConvictionsResponse> =>
      adminFetch('/api/admin/condamnations').then((res) => res.json()),
    retry: false,
    gcTime: 0,
  })

  const abandon = useMutation({
    mutationFn: (id: number) =>
      adminFetch(`/api/admin/condamnations/${id}/abandon`, { method: 'POST' }),
    onSuccess: (_, id) => {
      if (edited?.id === id) setEdited(undefined)
      if (decided?.id === id) setDecided(null)
      list.refetch()
    },
  })

  const decidedEntry = list.data?.entries.find((entry) => entry.id === decided?.id)

  function closeDecision() {
    setDecided(null)
    list.refetch()
  }

  return (
    <div className="space-y-3">
      <div>
        <h2 className="heading-2">Saisie des condamnations</h2>
        <p className="mt-0.5 text-sm text-ink-soft">
          Condamnations pénales définitives seulement, sur source officielle. Un brouillon
          n'est pas publié.
        </p>
      </div>

      <div className="flex flex-wrap items-end gap-3 rounded border border-line bg-surface px-4 py-3">
        <AdminTokenField className="min-w-64 flex-1" />
        <button
          type="button"
          onClick={() => list.refetch()}
          className="rounded border border-line px-3 py-1 text-sm"
        >
          Charger la liste
        </button>
        <button
          type="button"
          onClick={() => setEdited(null)}
          className="rounded bg-accent px-3 py-1 text-sm font-medium text-surface"
        >
          Nouveau brouillon
        </button>
      </div>

      {edited !== undefined && (
        <ConvictionForm
          key={edited?.id ?? 'new'}
          entry={edited}
          onSaved={() => {
            setEdited(undefined)
            list.refetch()
          }}
          onCancel={() => setEdited(undefined)}
        />
      )}

      {decided?.action === 'review' && decidedEntry?.draft && (
        <ConvictionReview
          key={decided.id}
          id={decided.id}
          draft={decidedEntry.draft}
          fiches={decidedEntry.fiches}
          correction={decidedEntry.published !== null}
          onPublished={closeDecision}
          onCancel={() => setDecided(null)}
        />
      )}

      {decided?.action === 'verify' && decidedEntry?.published && (
        <ConvictionVerification
          key={decided.id}
          entry={decidedEntry}
          published={decidedEntry.published}
          onDone={closeDecision}
          onCancel={() => setDecided(null)}
        />
      )}

      {decided?.action === 'withdraw' && decidedEntry?.published && (
        <ConvictionWithdrawal
          key={decided.id}
          id={decided.id}
          onWithdrawn={closeDecision}
          onCancel={() => setDecided(null)}
        />
      )}

      {(list.error || abandon.error) && (
        <p role="alert" className="text-sm text-no">
          {(list.error ?? abandon.error)?.message}
        </p>
      )}

      {list.isLoading ? (
        <p className="animate-pulse text-ink-faint">Chargement…</p>
      ) : (
        <ul className="divide-y divide-line rounded border border-line bg-surface">
          {list.data?.entries.map((entry) => {
            const version = entry.draft ?? entry.published
            return (
              <li key={entry.id} className="flex items-start justify-between gap-4 px-4 py-2">
                <div className="min-w-0">
                  <p className="text-sm">
                    n° {entry.id} ·{' '}
                    {entry.fiches
                      .map((fiche) => `${fiche.name} (${FICHE_KIND_LABELS[fiche.kind]})`)
                      .join(', ')}
                  </p>
                  <p className="mt-0.5 text-xs text-ink-faint">
                    {version?.court} · {version?.decided_on} ·{' '}
                    {entry.published ? 'publiée' : 'brouillon'}
                    {entry.published && entry.draft && ' · correction en attente'}
                  </p>
                  {(entry.verification_due || entry.reminder_due || entry.without_fiche) && (
                    <p className="mt-0.5 text-xs text-abstain">
                      {[
                        entry.verification_due && 'À revérifier',
                        entry.reminder_due && 'Réhabilitation à contrôler',
                        entry.without_fiche && 'Sans fiche',
                      ]
                        .filter(Boolean)
                        .join(' · ')}
                    </p>
                  )}
                </div>
                <div className="flex shrink-0 gap-2">
                  {entry.draft && (
                    <button
                      type="button"
                      onClick={() => setDecided({ action: 'review', id: entry.id })}
                      className="rounded border border-line px-2 py-0.5 text-xs text-accent"
                    >
                      Relire
                    </button>
                  )}
                  {entry.published && (
                    <>
                      <button
                        type="button"
                        onClick={() => setDecided({ action: 'verify', id: entry.id })}
                        className="rounded border border-line px-2 py-0.5 text-xs text-accent"
                      >
                        Contrôler
                      </button>
                      <button
                        type="button"
                        onClick={() => setDecided({ action: 'withdraw', id: entry.id })}
                        className="rounded border border-line px-2 py-0.5 text-xs text-no"
                      >
                        Retirer
                      </button>
                    </>
                  )}
                  <button
                    type="button"
                    onClick={() => setEdited(entry)}
                    className="rounded border border-line px-2 py-0.5 text-xs text-ink-soft"
                  >
                    {entry.published ? 'Corriger' : 'Modifier'}
                  </button>
                  {entry.draft && (
                    <button
                      type="button"
                      disabled={abandon.isPending}
                      onClick={() => {
                        const question = entry.published
                          ? `Abandonner la correction de l'entrée n° ${entry.id} ? La version publiée reste.`
                          : `Abandonner le brouillon n° ${entry.id} ? Il sera effacé.`
                        if (window.confirm(question)) {
                          abandon.mutate(entry.id)
                        }
                      }}
                      className="rounded border border-line px-2 py-0.5 text-xs text-no"
                    >
                      Abandonner
                    </button>
                  )}
                </div>
              </li>
            )
          })}
        </ul>
      )}
    </div>
  )
}
