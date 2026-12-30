import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router'
import { formatLongDate } from '../../lib/budgetFormat'
import { fetchJson } from '../../lib/fetchJson'
import { SOURCE_KIND_LABELS } from '../../types/convictions'
import type { PublicConviction, PublicConvictionsResponse } from '../../types/convictions'
import { OutLink } from '../deputies/shared'
import { FOCUS } from '../SheetControls'

const PATHS = { actor: 'acteurs', candidate: 'candidats-2027' } as const

/**
 * Condamnations définitives d'une personne (README.md §8.4). Rien n'est montré sans
 * entrée. `collapsed` : seul le nombre est visible avant ouverture.
 */
export default function Convictions({
  source,
  id,
  collapsed,
}: {
  source: keyof typeof PATHS
  id: string
  collapsed: boolean
}) {
  // Aucune réponse gardée : une entrée retirée ne doit pas réapparaître.
  const query = useQuery<PublicConvictionsResponse>({
    queryKey: ['condamnations', source, id],
    queryFn: () => fetchJson(`/api/${PATHS[source]}/${id}/condamnations`),
    staleTime: 0,
    gcTime: 0,
  })

  if (query.isError) {
    return <p className="text-sm text-ink-soft">Le registre des condamnations n’a pas pu être chargé.</p>
  }
  const convictions = query.data?.convictions ?? []
  if (convictions.length === 0) return null

  const count =
    convictions.length === 1 ? '1 condamnation définitive' : `${convictions.length} condamnations définitives`
  const body = (
    <>
      <ul className="mt-2 divide-y divide-line border-y border-line">
        {convictions.map((conviction, index) => (
          <Entry key={index} conviction={conviction} />
        ))}
      </ul>
      <p className="mt-2 text-[13px] text-ink-faint">
        Condamnations définitives seulement. Ce registre peut être incomplet.
      </p>
      <p className="mt-1 flex flex-wrap gap-x-4 gap-y-1 text-[13px] text-ink-faint">
        <ReportLink />
        <Link to="/condamnations/methode" className="link">
          Méthode du registre
        </Link>
      </p>
    </>
  )

  if (collapsed) {
    return (
      <details>
        <summary className={`min-h-11 cursor-pointer py-2.5 font-semibold text-ink ${FOCUS}`}>{count}</summary>
        {body}
      </details>
    )
  }
  return (
    <section>
      <h3 className="font-semibold text-ink">{count}</h3>
      {body}
    </section>
  )
}

/** Adresse de signalement réglée sur le serveur, ou son absence dite. */
export function ReportLink() {
  const query = useQuery<{ email: string | null }>({
    queryKey: ['contact'],
    queryFn: () => fetchJson('/api/contact'),
  })

  if (query.isError) return <span>L’adresse de signalement n’a pas pu être chargée.</span>
  if (!query.data) return null
  const { email } = query.data
  if (!email) return <span>Signalement par courriel indisponible.</span>
  return (
    <a href={`mailto:${email}`} className="link">
      Signaler une erreur : {email}
    </a>
  )
}

function Entry({ conviction }: { conviction: PublicConviction }) {
  return (
    <li className="flex flex-col gap-1 py-3 text-sm text-ink-soft">
      {conviction.offences.map((offence) => (
        <span key={offence} className="font-semibold text-ink">
          {offence}
        </span>
      ))}
      <span>
        {conviction.court} · {formatLongDate(conviction.decided_on)}
      </span>
      <span>{conviction.sentence}</span>
      {conviction.sources.map((source) => (
        <span key={source.url}>
          <OutLink href={source.url}>{SOURCE_KIND_LABELS[source.kind]}</OutLink>
        </span>
      ))}
      <span className="text-[13px] text-ink-faint">Vérifié le {formatLongDate(conviction.verified_on)}</span>
    </li>
  )
}
