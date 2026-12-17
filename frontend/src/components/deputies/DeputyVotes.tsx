import { Fragment } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link, useSearchParams } from 'react-router'
import { FamilyBadges } from '../ThemeBadges'
import { InfoTip } from '../InfoTip'
import { StateDot } from '../entry/PositionGlyph'
import { FOCUS } from '../SheetControls'
import { ErrorPanel, Loading } from '../ui'
import { Pager, SelectBox } from './shared'
import { useFreshness } from '../Freshness'
import { capitalize, formatDay } from '../../lib/deputies'
import { fetchJson } from '../../lib/fetchJson'
import { formatDateShort } from '../../types/scrutins'
import type { FamiliesResponse } from '../../types/themes'
import type {
  DeputyParticipationResponse,
  DeputyPosition,
  DeputyVoteDto,
  DeputyVotesResponse,
  GroupMembershipDto,
  MandatePeriodDto,
} from '../../types/deputies'

const LATEST = 10
const PAGE_SIZE = 20

const POSITIONS: { value: '' | Exclude<DeputyPosition, 'not_voting'>; label: string }[] = [
  { value: '', label: 'Toutes' },
  { value: 'for', label: 'Pour' },
  { value: 'against', label: 'Contre' },
  { value: 'abstention', label: 'Abstention' },
]

const POSITION_LABEL: Record<DeputyPosition, string> = {
  for: 'Pour',
  against: 'Contre',
  abstention: 'Abstention',
  not_voting: 'Non-votant',
}

const POSITION_TEXT: Record<DeputyPosition, string> = {
  for: 'text-yes',
  against: 'text-no',
  abstention: 'text-abstain',
  not_voting: 'text-ink-soft',
}

/** Ce que le nombre de participations ne dit pas : en (i) sur téléphone, en clair dès 768 px. */
const LIMITS = [
  'Les votes à main levée ne sont pas publiés par l’Assemblée : ils sont absents de la source, donc de ce nombre.',
  'Le travail en commission (examen des textes, auditions, rapports) n’y figure pas : seuls les scrutins publics sont comptés.',
  'Un vote par délégation est compté dans le décompte, avec la mention « par délégation » : il ne dit pas qui était présent en séance.',
  'Un député membre du Gouvernement ne vote pas : les scrutins tenus pendant ses fonctions gouvernementales sont comptés à part, par cause, et non comme des absences.',
]
const NO_RATE = 'Le site ne calcule ni taux, ni classement de participation.'

function votesUrl(uid: string, params: Record<string, string | number>) {
  const search = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) if (value !== '') search.set(key, String(value))
  return `/api/deputes/${uid}/votes?${search}`
}

function useVoteCount(uid: string, position: string, theme: string) {
  return useQuery<DeputyVotesResponse>({
    queryKey: ['depute-votes', uid, position, theme, 1, 1],
    queryFn: () => fetchJson(votesUrl(uid, { position, theme, page: 1, per_page: 1 })),
  })
}

const fmt = (n: number) => n.toLocaleString('fr-FR')

function periodText(period: MandatePeriodDto) {
  if (!period.ended) return `depuis le ${formatDay(period.took_office)}`
  const cause = period.end_cause ? ` (${period.end_cause})` : ''
  return `du ${formatDay(period.took_office)} au ${formatDay(period.ended)}${cause}`
}

/**
 * Onglet Votes de la fiche député : participation en nombres bruts, positions
 * exprimées, puis les votes du plus récent au plus ancien avec le groupe du
 * député à la date de chaque vote (README.md §3.2). Aucun taux (§6).
 */
export default function DeputyVotes({
  uid,
  name,
  memberships,
}: {
  uid: string
  name: string
  memberships: GroupMembershipDto[]
}) {
  const [params, setParams] = useSearchParams()
  const position = params.get('position') ?? ''
  const theme = params.get('theme') ?? ''
  const all = params.get('votes') === 'tous'
  const page = all ? Math.max(1, Number(params.get('page')) || 1) : 1
  const perPage = all ? PAGE_SIZE : LATEST

  const participation = useQuery<DeputyParticipationResponse>({
    queryKey: ['depute-participation', uid],
    queryFn: () => fetchJson(`/api/deputes/${uid}/participation`),
  })
  const total = useVoteCount(uid, '', '')
  const counts = {
    for: useVoteCount(uid, 'for', ''),
    against: useVoteCount(uid, 'against', ''),
    abstention: useVoteCount(uid, 'abstention', ''),
  }
  const families = useQuery<FamiliesResponse>({
    queryKey: ['themes'],
    queryFn: () => fetchJson<FamiliesResponse>('/api/themes'),
  })
  const list = useQuery<DeputyVotesResponse>({
    queryKey: ['depute-votes', uid, position, theme, page, perPage],
    queryFn: () => fetchJson(votesUrl(uid, { position, theme, page, per_page: perPage })),
    placeholderData: (previous) => previous,
  })
  const freshness = useFreshness()
  const lastVote = freshness.data?.last_scrutin_date

  const themeLabel = new Map((families.data?.families ?? []).map((f) => [f.code, f.label]))

  function apply(next: Record<string, string>) {
    const merged = new URLSearchParams(params)
    for (const [key, value] of Object.entries(next)) {
      if (value) merged.set(key, value)
      else merged.delete(key)
    }
    if (!('page' in next)) merged.delete('page')
    setParams(merged, { replace: true })
  }

  const p = participation.data
  const notVoting = p?.not_voting.reduce((sum, n) => sum + n.count, 0) ?? 0
  const votes = list.data?.votes ?? []

  return (
    <section aria-labelledby="votes-titre">
      <div className="flex items-baseline justify-between gap-4">
        <h3 id="votes-titre" className="heading-3 text-ink">
          Votes
        </h3>
        {total.data && (
          <span className="text-[13px] text-ink-faint">{fmt(total.data.total)} votes publics</span>
        )}
      </div>

      {participation.isError && <ErrorPanel error={participation.error} />}
      {p && (
        <p className="mt-4 max-w-2xl text-[19px] leading-snug text-ink md:text-xl">
          {name} a pris part à <span className="figure text-[24px]">{fmt(p.took_part)}</span> des{' '}
          <span className="figure text-[24px]">{fmt(p.held)}</span> scrutins publics tenus pendant son
          mandat.
          <InfoTip label="Ce que ce nombre ne mesure pas" className="md:hidden">
            <p className="font-semibold">Ce que ce nombre ne mesure pas</p>
            <ul className="mt-1.5 flex flex-col gap-1.5">
              {LIMITS.map((l) => (
                <li key={l} className="grid grid-cols-[16px_1fr]">
                  <span aria-hidden>–</span>
                  {l}
                </li>
              ))}
            </ul>
            <p className="mt-2">{p.rule}</p>
            <p className="mt-2">{NO_RATE}</p>
          </InfoTip>
        </p>
      )}
      {p && p.mandate_periods.length > 0 && (
        <p className="mt-2 text-sm text-ink-soft">
          Période{p.mandate_periods.length > 1 ? 's' : ''} de mandat comptée{p.mandate_periods.length > 1 ? 's' : ''} :{' '}
          {p.mandate_periods.map(periodText).join(' ; ')}.
        </p>
      )}
      {p && notVoting > 0 && (
        <p className="mt-2 text-sm text-ink-soft">
          Non-votant{notVoting > 1 ? 's' : ''}, comptés à part :{' '}
          {p.not_voting
            .map((n) => `${fmt(n.count)}${n.cause ? ` (cause publiée : ${n.cause})` : ''}`)
            .join(', ')}
          .
        </p>
      )}

      <h4 className="mt-5 text-[13px] font-semibold text-ink-faint">Positions exprimées dans ces scrutins</h4>
      <dl className="mt-1 flex gap-10 md:gap-20">
        {(['for', 'against', 'abstention'] as const).map((key) => (
          <div key={key} className="flex flex-col-reverse">
            <dt className="text-[13px] text-ink-soft">
              {{ for: 'pour', against: 'contre', abstention: 'abstentions' }[key]}
            </dt>
            <dd className={`figure text-[32px] ${POSITION_TEXT[key]}`}>
              {counts[key].data ? fmt(counts[key].data.total) : '…'}
            </dd>
          </div>
        ))}
      </dl>

      <div className="mt-5 hidden border-t border-line pt-4 md:block">
        <h4 className="text-[13px] font-semibold text-ink">Ce que ce nombre ne mesure pas</h4>
        <ul className="mt-2 grid gap-x-10 gap-y-3 text-sm leading-relaxed text-ink-soft lg:grid-cols-2">
          {LIMITS.map((l) => (
            <li key={l} className="grid grid-cols-[18px_1fr]">
              <span aria-hidden>–</span>
              {l}
            </li>
          ))}
        </ul>
        {p && <p className="mt-3 text-sm leading-relaxed text-ink-soft">{p.rule}</p>}
        <p className="mt-3 text-xs text-ink-faint">{NO_RATE}</p>
      </div>

      <p className="mt-4 text-xs text-ink-faint md:border-t md:border-line md:pt-4">
        Source : scrutins publics de l’Assemblée nationale
        {lastVote && <> · dernier vote publié le {formatDay(lastVote)}</>}
      </p>

      <div className="mt-6 flex flex-col gap-3 lg:flex-row lg:items-center lg:gap-5">
        <div role="group" aria-label="Position" className="grid grid-cols-4 gap-0.5 rounded-xl bg-surface p-0.5 lg:min-w-[400px]">
          {POSITIONS.map((o) => {
            const active = position === o.value
            return (
              <button
                key={o.value}
                type="button"
                aria-pressed={active}
                onClick={() => apply({ position: o.value })}
                className={`inline-flex min-h-11 items-center justify-center rounded-[10px] px-1 text-sm font-semibold transition-colors ${FOCUS} ${
                  active ? 'bg-canvas text-ink shadow-seg' : 'text-ink-soft hover:text-ink'
                }`}
              >
                {o.label}
              </button>
            )
          })}
        </div>
        <div className="lg:min-w-[360px]">
          <SelectBox
            inline
            label="Thème"
            value={theme}
            onChange={(value) => apply({ theme: value })}
            options={[
              ['', 'Tous les thèmes'],
              ...(families.data?.families ?? []).map((f) => [f.code, f.label] as const),
            ]}
          />
        </div>
      </div>

      {list.isLoading && <Loading>Chargement des votes…</Loading>}
      {list.isError && <ErrorPanel error={list.error} />}
      {list.data && votes.length === 0 && (
        <p className="mt-4 border-t border-line py-6 text-ink-soft">
          {position || theme
            ? 'Aucun vote ne correspond à ces filtres.'
            : 'Aucun vote public enregistré pendant les périodes de mandat indiquées ci-dessus.'}
        </p>
      )}
      {votes.length > 0 && (
        <div className={`mt-4 ${list.isPlaceholderData ? 'opacity-60' : ''}`}>
          <div className="hidden grid-cols-[110px_120px_minmax(0,1fr)_150px] gap-x-6 border-b border-line pb-2 text-[13px] font-semibold text-ink-faint lg:grid">
            <span>Date</span>
            <span>Position</span>
            <span>Objet du vote</span>
            <span>Groupe à la date du vote</span>
          </div>
          <ol>
            {votes.map((vote, index) => {
              const older = votes[index + 1]
              return (
                <Fragment key={vote.scrutin_uid}>
                  <VoteRow vote={vote} themeLabel={themeLabel} />
                  {older && <GroupChange newer={vote} older={older} memberships={memberships} />}
                </Fragment>
              )
            })}
          </ol>
        </div>
      )}

      {list.data && all && (
        <Pager
          page={page}
          pageSize={PAGE_SIZE}
          count={votes.length}
          total={list.data.total}
          onChange={(next) => {
            apply({ page: next > 1 ? String(next) : '' })
            document.getElementById('votes-titre')?.scrollIntoView()
          }}
        />
      )}
      {list.data && !all && list.data.total > LATEST && (
        <button
          type="button"
          onClick={() => apply({ votes: 'tous' })}
          className={`mt-6 flex w-full items-center justify-between gap-4 rounded-2xl bg-accent px-5 py-3.5 text-left text-white transition-opacity hover:opacity-90 lg:w-auto lg:min-w-[420px] ${FOCUS}`}
        >
          <span>
            <span className="block font-semibold">Tous les votes</span>
            <span className="block text-[13px] opacity-85">
              {fmt(list.data.total)} votes publics, du plus récent au plus ancien
            </span>
          </span>
          <span aria-hidden>→</span>
        </button>
      )}
    </section>
  )
}

function VoteRow({ vote, themeLabel }: { vote: DeputyVoteDto; themeLabel: Map<string, string> }) {
  const families = vote.themes.map((code) => ({
    code,
    label: themeLabel.get(code) ?? code,
    opened_on: '',
    motive: null,
  }))
  const group = vote.group.published ? (vote.group.label ?? 'non publié') : 'non publié'
  const glyph = vote.position === 'not_voting' ? 'nobody' : vote.position
  return (
    <li className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 border-b border-line py-4 lg:grid-cols-[110px_120px_minmax(0,1fr)_150px] lg:gap-x-6">
      <span className={`row-start-1 inline-flex items-center gap-1.5 text-sm font-semibold lg:col-start-2 lg:items-start ${POSITION_TEXT[vote.position]}`}>
        <StateDot position={glyph} />
        {POSITION_LABEL[vote.position]}
      </span>
      <span className="col-start-2 row-start-1 text-right text-sm text-ink-soft lg:col-start-1 lg:text-left lg:text-ink">
        {formatDateShort(vote.date)}
      </span>
      <div className="col-span-2 mt-2 lg:col-span-1 lg:col-start-3 lg:row-start-1 lg:mt-0">
        <Link to={`/scrutins/${vote.scrutin_uid}`} className="font-semibold leading-snug text-ink hover:text-accent">
          {capitalize(vote.subject)}
        </Link>
        <p className="mt-1.5 text-[13px] text-ink-soft">
          {capitalize(vote.ballot_type_label)} · {capitalize(vote.outcome_label)}
          {vote.by_delegation && <> · par délégation</>}
          {vote.cause && <> · cause publiée : {vote.cause}</>}
        </p>
        {vote.correction && (
          <p className="mt-1 text-[13px] text-ink-soft">
            Mise au point publiée : souhaitait voter « {POSITION_LABEL[vote.correction.claimed_position].toLowerCase()} »
            {vote.correction.malfunction && ' (dysfonctionnement signalé)'}. Le décompte officiel reste celui affiché.
          </p>
        )}
        {families.length > 0 && (
          <div className="mt-2">
            <FamilyBadges families={families} />
          </div>
        )}
        <p className="mt-2 text-[13px] text-ink-soft lg:hidden">
          Groupe à la date du vote : <b className="font-semibold text-ink">{group}</b>
        </p>
      </div>
      <span className="hidden text-[13px] text-ink-soft lg:col-start-4 lg:row-start-1 lg:block">{group}</span>
    </li>
  )
}

/**
 * Séparateur entre deux votes émis sous deux groupes différents : le groupe
 * affiché sur chaque vote est celui de sa date, le changement se voit à
 * l'endroit où il a eu lieu.
 */
function GroupChange({
  newer,
  older,
  memberships,
}: {
  newer: DeputyVoteDto
  older: DeputyVoteDto
  memberships: GroupMembershipDto[]
}) {
  if (!newer.group.published || !older.group.published || newer.group.uid === older.group.uid) return null
  const joined = memberships.find(
    (m) => m.group_uid === newer.group.uid && m.start > older.date && m.start <= newer.date,
  )
  const left = memberships.find(
    (m) => m.group_uid === older.group.uid && m.end != null && m.end >= older.date && m.end < newer.date,
  )
  return (
    <li className="my-2 rounded-xl bg-surface px-4 py-3 text-sm">
      <p className="font-semibold text-ink">
        Changement de groupe{' '}
        {joined ? `le ${formatDay(joined.start)}` : `entre le ${formatDay(older.date)} et le ${formatDay(newer.date)}`}
      </p>
      <p className="mt-0.5 text-[13px] text-ink-soft">
        {older.group.label}
        {left?.end && ` jusqu’au ${formatDay(left.end)}`}, puis {newer.group.label}.
      </p>
    </li>
  )
}
