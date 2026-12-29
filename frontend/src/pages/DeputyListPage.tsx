import { useMemo, useState, type ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link, useSearchParams } from 'react-router'
import { ActorPortrait } from '../components/ActorPortrait'
import { BottomSheet } from '../components/BottomSheet'
import { Icon } from '../components/icons'
import { FOCUS, SheetButton, SheetSection } from '../components/SheetControls'
import { ErrorPanel, Loading, PageHeader } from '../components/ui'
import { Dot, MandateDot, Pager, SelectBox } from '../components/deputies/shared'
import { useGroupMeta, type GroupMeta } from '../lib/useGroupMeta'
import { constituencyLabel, fold, formatDay } from '../lib/deputies'
import { fetchJson } from '../lib/fetchJson'
import type { DeputyListItemDto, DeputyListResponse } from '../types/deputies'

const PAGE_SIZE = 20
/** Valeur du filtre de groupe pour les députés sans groupe publié. */
const UNPUBLISHED = 'non-publie'

const GROUP_NOTE =
  'Le groupe pris en compte est le groupe actuel du député ; pour un mandat terminé, son dernier groupe.'

function matchesGroup(deputy: DeputyListItemDto, group: string) {
  if (!group) return true
  if (group === UNPUBLISHED) return deputy.group.status === 'unpublished'
  return deputy.group.uid === group
}

/**
 * Liste des députés de la législature, mandats terminés compris (#1517).
 *
 * Tri alphabétique des noms, et lui seul : aucun tri par activité ni par
 * participation, qui ferait de la liste un classement (README.md §6).
 * Recherche, groupe, département et page vivent dans l'URL.
 */
export default function DeputyListPage() {
  const [params, setParams] = useSearchParams()
  const query = params.get('q') ?? ''
  const group = params.get('groupe') ?? ''
  const department = params.get('departement') ?? ''
  const page = Math.max(1, Number(params.get('page')) || 1)
  const [sheetOpen, setSheetOpen] = useState(false)

  const list = useQuery<DeputyListResponse>({
    queryKey: ['deputes'],
    queryFn: () => fetchJson<DeputyListResponse>('/api/deputes'),
  })
  const { groups, byUid } = useGroupMeta()

  const sorted = useMemo(
    () =>
      [...(list.data?.deputies ?? [])].sort(
        (a, b) =>
          a.last_name.localeCompare(b.last_name, 'fr', { sensitivity: 'base' }) ||
          a.first_name.localeCompare(b.first_name, 'fr', { sensitivity: 'base' }),
      ),
    [list.data],
  )

  const departments = useMemo(() => {
    const seen = new Map<string, string>()
    for (const d of sorted) {
      const c = d.constituency
      if (c) seen.set(c.department_code, c.department_name ?? c.department_code)
    }
    return [...seen.entries()].sort((a, b) => a[1].localeCompare(b[1], 'fr'))
  }, [sorted])

  const needle = fold(query.trim())
  const filtered = sorted.filter(
    (d) =>
      (!needle || fold(`${d.first_name} ${d.last_name}`).includes(needle) ||
        fold(`${d.last_name} ${d.first_name}`).includes(needle)) &&
      matchesGroup(d, group) &&
      (!department || d.constituency?.department_code === department),
  )
  const shown = filtered.slice((page - 1) * PAGE_SIZE, page * PAGE_SIZE)
  const activeCount = (group ? 1 : 0) + (department ? 1 : 0)

  function apply(next: Record<string, string>) {
    const merged = new URLSearchParams(params)
    for (const [key, value] of Object.entries(next)) {
      if (value) merged.set(key, value)
      else merged.delete(key)
    }
    if (!('page' in next)) merged.delete('page')
    setParams(merged, { replace: true })
  }
  const resetFilters = () => apply({ groupe: '', departement: '' })
  const changePage = (p: number) => {
    apply({ page: p > 1 ? String(p) : '' })
    window.scrollTo({ top: 0 })
  }

  const legislature = list.data?.legislature ?? 17
  const lede = (
    <>
      Tous les députés de la {legislature}
      <sup>e</sup> législature, mandats terminés compris, par ordre alphabétique des noms. Le groupe
      affiché est le groupe actuel du député ; pour un mandat terminé, son dernier groupe.
    </>
  )
  const countLabel = `${filtered.length.toLocaleString('fr-FR')} député${filtered.length > 1 ? 's' : ''}`

  const groupOptions: { value: string; abbrev?: string; label: string; color?: string | null }[] = [
    ...groups.map((g) => ({ value: g.uid, abbrev: g.abbrev, label: g.label, color: g.color })),
    { value: UNPUBLISHED, label: 'Groupe non publié' },
  ]

  const departmentSelect = (
    <SelectBox
      label="Département"
      value={department}
      onChange={(value) => apply({ departement: value })}
      options={[['', 'Tous les départements'], ...departments]}
    />
  )

  return (
    <>
      <PageHeader
        title="Députés"
        lede={lede}
        aside={
          <p className="text-sm text-ink-faint lg:hidden">
            <span className="figure text-lg text-ink">{filtered.length.toLocaleString('fr-FR')}</span>{' '}
            député{filtered.length > 1 ? 's' : ''}
          </p>
        }
      />

      <div className="lg:grid lg:grid-cols-[280px_minmax(0,1fr)] lg:items-start lg:gap-6">
        {/* Filtres : visibles à partir de 1024 px, dans un tiroir en dessous. */}
        <aside className="lg:sticky lg:top-24">
          <div className="flex gap-2">
            <SearchBox value={query} onChange={(q) => apply({ q })} />
            <button
              type="button"
              onClick={() => setSheetOpen(true)}
              className={`inline-flex min-h-12 shrink-0 items-center gap-2 rounded-2xl bg-surface px-4 text-[15px] font-semibold text-ink lg:hidden ${FOCUS}`}
            >
              <Icon name="tune" className="size-5" />
              Filtres
              {activeCount > 0 && (
                <span className="inline-flex size-5 items-center justify-center rounded-full bg-ink text-[11px] text-surface">
                  {activeCount}
                </span>
              )}
            </button>
          </div>
          <div className="hidden lg:block">
            <section className="mt-6">
              <h3 className="mb-1.5 text-[13px] font-semibold text-ink-faint">Groupe</h3>
              <ul className="flex flex-col gap-0.5" role="group" aria-label="Groupe">
                <GroupRadio active={!group} onClick={() => apply({ groupe: '' })}>
                  Tous les groupes
                </GroupRadio>
                {groupOptions.map((o) => (
                  <GroupRadio
                    key={o.value}
                    active={group === o.value}
                    color={o.color}
                    onClick={() => apply({ groupe: group === o.value ? '' : o.value })}
                  >
                    {o.abbrev && <b className="font-semibold text-ink">{o.abbrev} </b>}
                    {o.label}
                  </GroupRadio>
                ))}
              </ul>
            </section>
            <div className="mt-6">{departmentSelect}</div>
            <button
              type="button"
              onClick={() => apply({ q: '', groupe: '', departement: '' })}
              disabled={activeCount === 0 && !query}
              className={`mt-5 min-h-12 w-full rounded-2xl bg-surface text-[15px] font-semibold text-ink transition-colors hover:bg-surface-soft disabled:cursor-not-allowed disabled:text-ink-faint disabled:opacity-60 ${FOCUS}`}
            >
              Réinitialiser les filtres
            </button>
          </div>
        </aside>

        <section className="mt-4 lg:mt-0">
          <p className="mb-2 text-[13px] text-ink-faint lg:mb-4">
            <span className="hidden lg:inline">
              <span className="figure mr-1 text-2xl text-ink">{filtered.length.toLocaleString('fr-FR')}</span>
              député{filtered.length > 1 ? 's' : ''} · ordre alphabétique des noms
            </span>
            <span className="lg:hidden">Ordre alphabétique des noms</span>
          </p>

          {list.isLoading && <Loading>Chargement des députés…</Loading>}
          {list.isError && <ErrorPanel error={list.error} />}
          {list.data && filtered.length === 0 && (
            <p className="border-t border-line py-6 text-ink-soft">
              Aucun député ne correspond à ces critères.
            </p>
          )}
          {shown.length > 0 && (
            <>
              <div className="hidden grid-cols-[minmax(0,1.1fr)_minmax(0,1.2fr)_minmax(0,0.8fr)_minmax(0,0.9fr)_16px] gap-x-5 border-b border-line pb-2 text-[13px] font-semibold text-ink-faint lg:grid">
                <span>Nom</span>
                <span>Groupe</span>
                <span>Circonscription</span>
                <span>Mandat</span>
                <span />
              </div>
              <ul className="border-t border-line lg:border-t-0">
                {shown.map((d) => (
                  <DeputyRow key={d.uid} deputy={d} meta={d.group.uid ? byUid.get(d.group.uid) : undefined} />
                ))}
              </ul>
              <Pager
                page={page}
                pageSize={PAGE_SIZE}
                count={shown.length}
                total={filtered.length}
                onChange={changePage}
              />
            </>
          )}
        </section>
      </div>

      <BottomSheet
        open={sheetOpen}
        onClose={() => setSheetOpen(false)}
        title="Filtres"
        footer={
          <>
            <SheetButton onClick={resetFilters} disabled={activeCount === 0}>
              Réinitialiser
            </SheetButton>
            <SheetButton primary onClick={() => setSheetOpen(false)}>
              Voir {countLabel}
            </SheetButton>
          </>
        }
      >
        <p role="status" className="sr-only">
          {countLabel}
        </p>
        <SheetSection title="Groupe">
          <div role="group" aria-label="Groupe" className="flex flex-wrap gap-2">
            <Chip active={!group} onClick={() => apply({ groupe: '' })}>
              Tous
            </Chip>
            {groupOptions.map((o) => (
              <Chip
                key={o.value}
                active={group === o.value}
                color={o.color}
                onClick={() => apply({ groupe: group === o.value ? '' : o.value })}
              >
                {o.abbrev ?? o.label}
              </Chip>
            ))}
          </div>
          <p className="mx-0.5 mt-2.5 text-[12.5px] leading-snug text-ink-soft">{GROUP_NOTE}</p>
        </SheetSection>
        <div className="mt-4">{departmentSelect}</div>
      </BottomSheet>
    </>
  )
}

function mandateLabel(d: DeputyListItemDto, short: boolean) {
  if (d.mandate.ongoing) return 'En cours'
  const ended = d.mandate.ended ? ` le ${formatDay(d.mandate.ended)}` : ''
  return `${short ? 'Terminé' : 'Mandat terminé'}${ended}`
}

function DeputyRow({ deputy: d, meta }: { deputy: DeputyListItemDto; meta: GroupMeta | undefined }) {
  const place = d.constituency
    ? constituencyLabel(d.constituency.department_name, d.constituency.department_code, d.constituency.number)
    : 'Circonscription non publiée'
  const abbrev = d.group.status === 'unpublished' ? 'Groupe non publié' : (meta?.abbrev ?? d.group.label ?? '')
  return (
    <li className="border-b border-line">
      <Link
        to={`/deputes/${d.uid}`}
        className={`group grid grid-cols-[44px_minmax(0,1fr)_16px] items-center gap-x-3 py-3 lg:grid-cols-[44px_minmax(0,1.1fr)_minmax(0,1.2fr)_minmax(0,0.8fr)_minmax(0,0.9fr)_16px] lg:gap-x-5 lg:py-2.5 ${FOCUS}`}
      >
        <ActorPortrait uid={d.uid} className="size-11" />
        <span className="min-w-0 lg:contents">
          <span className="block text-[17px] leading-snug text-ink transition-colors group-hover:text-accent">
            <b className="font-semibold">{d.last_name}</b> {d.first_name}
          </span>
          {/* Téléphone : sigle et circonscription sur une ligne, mandat terminé dessous. */}
          <span className="mt-0.5 flex flex-wrap items-center gap-x-2 text-[13.5px] text-ink-soft lg:hidden">
            <Dot color={meta?.color} />
            <b className="font-semibold">{abbrev}</b>
            <span className="ml-1.5">{place}</span>
          </span>
          {!d.mandate.ongoing && (
            <span className="mt-0.5 flex items-center gap-2 text-[13.5px] text-ink-soft lg:hidden">
              <MandateDot ongoing={false} />
              {mandateLabel(d, false)}
            </span>
          )}
          <span className="hidden items-start gap-2 text-[14.5px] leading-snug text-ink-soft lg:flex">
            <span className="pt-[5px]">
              <Dot color={meta?.color} />
            </span>
            <span>
              {d.group.status === 'unpublished' ? (
                'Groupe non publié'
              ) : (
                <>
                  {meta && <b className="font-semibold text-ink">{meta.abbrev} </b>}
                  {d.group.label}
                </>
              )}
            </span>
          </span>
          <span className="hidden text-[14.5px] text-ink-soft lg:block">{place}</span>
          <span
            className={`hidden items-center gap-2 text-[14.5px] lg:flex ${
              d.mandate.ongoing ? 'text-ink-soft' : 'font-semibold text-ink'
            }`}
          >
            <MandateDot ongoing={d.mandate.ongoing} />
            {mandateLabel(d, true)}
          </span>
        </span>
        <Icon name="chevron" className="size-4 text-ink-faint" />
      </Link>
    </li>
  )
}

function SearchBox({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <label className="relative flex min-w-0 flex-1 items-center">
      <span className="sr-only">Rechercher un député par son nom</span>
      <Icon name="search" className="pointer-events-none absolute left-4 size-5 text-ink-soft" />
      <input
        type="search"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder="Rechercher un nom…"
        className={`min-h-12 w-full rounded-2xl bg-surface pr-4 pl-12 text-[15px] text-ink placeholder:text-ink-faint ${FOCUS}`}
      />
    </label>
  )
}

function Chip({
  active,
  color,
  onClick,
  children,
}: {
  active: boolean
  color?: string | null
  onClick: () => void
  children: ReactNode
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={`inline-flex min-h-11 items-center gap-2 rounded-full px-4 text-sm font-semibold transition-colors ${FOCUS} ${
        active ? 'bg-ink text-surface' : 'bg-surface text-ink-soft hover:text-ink'
      }`}
    >
      {active ? <Icon name="check" className="size-3.5" strokeWidth={3} /> : color !== undefined && <Dot color={color} />}
      {children}
    </button>
  )
}

function GroupRadio({
  active,
  color,
  onClick,
  children,
}: {
  active: boolean
  color?: string | null
  onClick: () => void
  children: ReactNode
}) {
  return (
    <li>
      <button
        type="button"
        aria-pressed={active}
        onClick={onClick}
        className={`flex min-h-10 w-full items-start gap-2.5 rounded-xl px-2.5 py-2 text-left text-[14.5px] leading-snug transition-colors ${FOCUS} ${
          active ? 'bg-surface font-semibold text-ink' : 'text-ink-soft hover:bg-surface hover:text-ink'
        }`}
      >
        <span className="flex w-3 shrink-0 justify-center pt-[5px]">
          {active ? (
            <Icon name="check" className="-mt-[3px] size-3.5" strokeWidth={3} />
          ) : (
            color !== undefined && <Dot color={color} />
          )}
        </span>
        <span>{children}</span>
      </button>
    </li>
  )
}
