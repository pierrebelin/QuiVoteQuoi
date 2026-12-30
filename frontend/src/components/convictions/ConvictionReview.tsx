import { useState } from 'react'
import { useMutation } from '@tanstack/react-query'
import { Link } from 'react-router'
import { adminFetch } from '../../lib/adminToken'
import {
  FICHE_KIND_LABELS,
  SOURCE_KIND_LABELS,
  type DraftVersion,
  type Fiche,
  type PublishConvictionRequest,
} from '../../types/convictions'

const CONFIRMATIONS = [
  ['definitive', 'La décision est définitive'],
  ['sources_name_person', 'Les sources officielles nomment la personne'],
  ['right_person', "C'est la bonne personne"],
] as const

function fichePath(fiche: Fiche): string {
  if (fiche.kind === 'deputy') return `/deputes/${fiche.id}`
  if (fiche.kind === 'government_member') return `/gouvernement/${fiche.id}`
  return '/candidats-2027'
}

/** CU-02 — Relecture d'un brouillon avant publication. */
export function ConvictionReview({
  id,
  draft,
  fiches,
  correction,
  onPublished,
  onCancel,
}: {
  id: number
  draft: DraftVersion
  fiches: Fiche[]
  correction: boolean
  onPublished: () => void
  onCancel: () => void
}) {
  // La révision relue est celle affichée à l'ouverture, pas celle d'un rechargement.
  const [reviewed] = useState(draft)
  const [review, setReview] = useState<PublishConvictionRequest>({
    definitive: false,
    sources_name_person: false,
    right_person: false,
    revision: reviewed.revision,
    reviewer: '',
  })

  const publish = useMutation({
    mutationFn: () =>
      adminFetch(`/api/admin/condamnations/${id}/publication`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(review),
      }),
    onSuccess: onPublished,
  })

  const complete =
    CONFIRMATIONS.every(([point]) => review[point]) && review.reviewer.trim() !== ''

  return (
    <div className="space-y-2 rounded border border-accent/30 bg-accent-soft px-4 py-3">
      <p className="text-sm font-medium">
        {correction ? `Relecture de la correction de l'entrée n° ${id}` : `Relecture du brouillon n° ${id}`}
      </p>

      <dl className="grid gap-x-4 gap-y-1 text-sm sm:grid-cols-[max-content_1fr]">
        <dt className="text-ink-faint">Juridiction</dt>
        <dd>{reviewed.court}</dd>
        <dt className="text-ink-faint">Date de la décision</dt>
        <dd>{reviewed.decided_on}</dd>
        <dt className="text-ink-faint">Infractions</dt>
        <dd>
          {reviewed.offences.map((offence, index) => (
            <p key={index}>{offence}</p>
          ))}
        </dd>
        <dt className="text-ink-faint">Peine</dt>
        <dd>{reviewed.sentence}</dd>
        <dt className="text-ink-faint">Saisi par</dt>
        <dd>{reviewed.entered_by}</dd>
      </dl>

      <ul className="space-y-0.5 text-sm">
        {reviewed.sources.map((source) => (
          <li key={source.url}>
            {SOURCE_KIND_LABELS[source.kind]} :{' '}
            <a href={source.url} target="_blank" rel="noreferrer" className="break-all text-accent">
              {source.url}
            </a>
          </li>
        ))}
        {fiches.map((fiche) => (
          <li key={`${fiche.kind}-${fiche.id}`}>
            Fiche :{' '}
            <Link to={fichePath(fiche)} target="_blank" className="text-accent">
              {fiche.name} ({FICHE_KIND_LABELS[fiche.kind]})
            </Link>
          </li>
        ))}
        <li>
          Wikidata :{' '}
          <a
            href={`https://www.wikidata.org/wiki/${reviewed.wikidata_id}`}
            target="_blank"
            rel="noreferrer"
            className="text-accent"
          >
            {reviewed.wikidata_id}
          </a>
        </li>
      </ul>

      <fieldset className="space-y-1 text-sm">
        {CONFIRMATIONS.map(([point, label]) => (
          <label key={point} className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={review[point]}
              onChange={(e) => setReview({ ...review, [point]: e.target.checked })}
            />
            {label}
          </label>
        ))}
      </fieldset>

      <label className="block text-sm sm:w-64">
        <span className="text-xs text-ink-faint">Relecteur</span>
        <input
          value={review.reviewer}
          onChange={(e) => setReview({ ...review, reviewer: e.target.value })}
          className="mt-0.5 w-full rounded border border-line bg-canvas px-2 py-1 text-sm focus:border-accent focus:outline-none"
        />
      </label>

      {publish.error && (
        <p role="alert" className="text-sm text-no">
          {publish.error.message}
        </p>
      )}

      <div className="flex gap-2">
        <button
          type="button"
          disabled={!complete || publish.isPending}
          onClick={() => publish.mutate()}
          className="rounded bg-accent px-3 py-1 text-sm font-medium text-surface disabled:opacity-50"
        >
          Publier
        </button>
        <button type="button" onClick={onCancel} className="rounded border border-line px-3 py-1 text-sm">
          Fermer
        </button>
      </div>
    </div>
  )
}
