import { useState, type ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router'
import { Icon } from '../icons'
import { FOCUS } from '../SheetControls'
import { ErrorPanel, Loading } from '../ui'
import { OutLink, Pager } from './shared'
import { formatDay } from '../../lib/deputies'
import { fetchJson } from '../../lib/fetchJson'
import { formatDateShort } from '../../types/scrutins'
import type {
  DatedGroupDto,
  DeputyAmendmentDto,
  DeputyDossierDto,
  DeputyExplanationDto,
  InitiativePage,
} from '../../types/deputies'

const PAGE_SIZE = 20
const fmt = (n: number) => n.toLocaleString('fr-FR')
const groupName = (g: DatedGroupDto) => (g.published && g.label ? g.label : 'groupe non publié')

/**
 * Une section d'initiatives : les premières lignes, puis toute la liste,
 * paginée, sur demande. Le nombre affiché est le total publié, jamais rapporté
 * à celui d'un autre député (README.md §6).
 */
function InitiativeSection<T>({
  uid,
  path,
  title,
  preview,
  allLabel,
  empty,
  render,
}: {
  uid: string
  path: 'dossiers' | 'amendements' | 'explications'
  title: string
  preview: number
  allLabel: string
  empty: string
  render: (items: T[]) => ReactNode
}) {
  const [all, setAll] = useState(false)
  const [page, setPage] = useState(1)
  const perPage = all ? PAGE_SIZE : preview
  const query = useQuery<InitiativePage<T>>({
    queryKey: ['depute-initiatives', uid, path, page, perPage],
    queryFn: () => fetchJson(`/api/deputes/${uid}/${path}?page=${page}&per_page=${perPage}`),
    placeholderData: (previous) => previous,
  })
  const data = query.data
  const id = `initiatives-${path}`
  return (
    <section aria-labelledby={id} className="mt-8 first:mt-2">
      <div className="flex items-baseline justify-between border-b border-line pb-2">
        <h3 id={id} className="text-[13px] font-semibold text-ink-faint">
          {title}
        </h3>
        {data && <span className="text-[13px] text-ink-faint">{fmt(data.total)}</span>}
      </div>
      {query.isLoading && <Loading>Chargement…</Loading>}
      {query.isError && <ErrorPanel error={query.error} />}
      {data && data.items.length === 0 && <p className="py-4 text-sm text-ink-soft">{empty}</p>}
      {data && data.items.length > 0 && (
        <div className={query.isPlaceholderData ? 'opacity-60' : ''}>{render(data.items)}</div>
      )}
      {data && all && (
        <Pager
          page={page}
          pageSize={PAGE_SIZE}
          count={data.items.length}
          total={data.total}
          onChange={(next) => {
            setPage(next)
            document.getElementById(id)?.scrollIntoView()
          }}
        />
      )}
      {data && !all && data.total > preview && (
        <button
          type="button"
          onClick={() => setAll(true)}
          className={`link mt-4 font-semibold ${FOCUS}`}
        >
          {allLabel} ({fmt(data.total)}) →
        </button>
      )}
    </section>
  )
}

function Row({ to, href, children }: { to?: string; href?: string | null; children: ReactNode }) {
  const className = `group grid grid-cols-[minmax(0,1fr)_16px] gap-x-3 border-b border-line py-3.5 ${FOCUS}`
  const arrow = <Icon name="chevron" className="mt-1 size-4 text-accent" />
  if (to)
    return (
      <li>
        <Link to={to} className={className}>
          <span className="min-w-0">{children}</span>
          {arrow}
        </Link>
      </li>
    )
  if (href)
    return (
      <li>
        <a href={href} target="_blank" rel="noreferrer" className={className}>
          <span className="min-w-0">{children}</span>
          {arrow}
        </a>
      </li>
    )
  return <li className={className}>{children}</li>
}

export default function DeputyInitiatives({ uid }: { uid: string }) {
  return (
    <div>
      <InitiativeSection<DeputyDossierDto>
        uid={uid}
        path="dossiers"
        title="Textes déposés"
        preview={PAGE_SIZE}
        allLabel="Tous les textes déposés"
        empty="Aucun texte déposé n’est publié pour ce député dans cette législature."
        render={(items) => (
          <ul>
            {items.map((d) => (
              <Row key={d.dossier_uid} to={`/dossiers/${d.dossier_uid}`}>
                <span className="block font-semibold leading-snug text-ink group-hover:text-accent">{d.title}</span>
                <span className="mt-1 block text-[13px] text-ink-soft">
                  {d.deposited_on ? `Déposé le ${formatDay(d.deposited_on)}` : 'Date de dépôt non publiée'} · groupe à
                  cette date : {groupName(d.group)}
                </span>
              </Row>
            ))}
          </ul>
        )}
      />
      <InitiativeSection<DeputyAmendmentDto>
        uid={uid}
        path="amendements"
        title="Amendements"
        preview={3}
        allLabel="Tous les amendements"
        empty="Aucun amendement n’est publié pour ce député dans cette législature."
        render={(items) => (
          <ul>
            {items.map((a) => (
              <Row key={a.amendment_uid} href={a.official_url}>
                <span className="block font-semibold leading-snug text-ink group-hover:text-accent">
                  Amendement n° {a.number}
                  {a.target_title && ` · ${a.target_title}`}
                </span>
                <span className="mt-1 block text-[13px] text-ink-soft">
                  {a.role === 'author' ? 'Auteur' : 'Cosignataire'}
                  {a.deposited_on && ` · déposé le ${formatDay(a.deposited_on)}`}
                  {a.fate_label && ` · ${a.fate_label}`}
                </span>
                {a.role === 'cosignatory' && a.author && (
                  <span className="block text-[13px] text-ink-soft">
                    Auteur : {a.author.name}
                    {a.author.group.published && a.author.group.label && `, ${a.author.group.label}`}
                  </span>
                )}
              </Row>
            ))}
          </ul>
        )}
      />
      <InitiativeSection<DeputyExplanationDto>
        uid={uid}
        path="explications"
        title="Explications de vote"
        preview={2}
        allLabel="Toutes les explications de vote"
        empty="Aucune explication de vote n’est publiée pour ce député dans cette législature."
        render={(items) => (
          <ul>
            {items.map((e) => (
              <li key={`${e.sitting_record_uid}-${e.official_url}`} className="border-b border-line py-4">
                <p className="text-[13px] text-ink-soft">
                  <b className="font-semibold text-ink">{formatDateShort(e.sitting_date)}</b> · scrutin
                  {e.scrutins.length > 1 ? 's' : ''} n°{' '}
                  {e.scrutins.map((s) => s.number ?? s.uid).join(', ')} · {e.heading} ·{' '}
                  {groupName(e.group)}
                </p>
                <blockquote className="mt-2 line-clamp-4 text-[16px] leading-relaxed text-ink">
                  « {e.text} »
                </blockquote>
                <p className="mt-2.5 text-sm">
                  <OutLink href={e.official_url}>Lire dans le compte rendu</OutLink>
                </p>
              </li>
            ))}
          </ul>
        )}
      />
    </div>
  )
}
