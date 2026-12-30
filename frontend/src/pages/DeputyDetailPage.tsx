import type { ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link, useParams, useSearchParams } from 'react-router'
import { ActorPortrait, ActorPortraitCredit } from '../components/ActorPortrait'
import Convictions from '../components/convictions/Convictions'
import Declarations from '../components/declarations/Declarations'
import DeputyInitiatives from '../components/deputies/DeputyInitiatives'
import DeputyVotes from '../components/deputies/DeputyVotes'
import { Dot, MandateDot, OutLink } from '../components/deputies/shared'
import { useGroupMeta } from '../lib/useGroupMeta'
import { useFreshness } from '../components/Freshness'
import { Icon } from '../components/icons'
import { FOCUS } from '../components/SheetControls'
import { BackLink, ErrorPanel, Loading } from '../components/ui'
import {
  constituencyLabel,
  currentLegislatureMandates,
  datedMemberships,
  formatDay,
  periodLabel,
} from '../lib/deputies'
import { fetchJson } from '../lib/fetchJson'
import type { DeputyMandateDto, DeputyProfileResponse, GroupMembershipDto } from '../types/deputies'

type Tab = 'votes' | 'initiatives' | 'parcours' | 'declarations'
const TABS: { value: Tab; label: string }[] = [
  { value: 'votes', label: 'Votes' },
  { value: 'initiatives', label: 'Initiatives' },
  { value: 'parcours', label: 'Parcours' },
  { value: 'declarations', label: 'Déclarations' },
]

/** Date de la dernière synchronisation réussie du registre des députés. */
function useRegistrySync() {
  const freshness = useFreshness()
  const at = freshness.data?.sources.find((s) => s.source === 'actor_registry')?.last_success_at
  return at ? formatDay(at.slice(0, 10)) : null
}

function SourceLine() {
  const sync = useRegistrySync()
  return (
    <p className="mt-4 text-xs text-ink-faint">
      Source : Assemblée nationale{sync && <> · données synchronisées le {sync}</>}
    </p>
  )
}

/** Amène l'onglet actif dans la barre sur un écran étroit, sans faire défiler la page. */
function revealTab(button: HTMLButtonElement | null) {
  const list = button?.parentElement
  if (!button || !list) return
  const [tab, bar] = [button.getBoundingClientRect(), list.getBoundingClientRect()]
  list.scrollLeft += tab.left + tab.width / 2 - (bar.left + bar.width / 2)
}

/**
 * Fiche d'un député de la législature, mandat en cours ou terminé (#1517).
 *
 * Quatre onglets sous l'en-tête : Votes, Initiatives, Parcours, Déclarations. À partir de
 * 1024 px, l'identité et les groupes datés passent dans une colonne collante.
 * Nombres bruts seulement : aucun taux, aucun rang, aucun adjectif, ni âge ni
 * date de naissance (README.md §6).
 */
export default function DeputyDetailPage() {
  const { uid = '' } = useParams()
  const [params, setParams] = useSearchParams()
  const tab = (TABS.find((t) => t.value === params.get('onglet'))?.value ?? 'votes') as Tab

  const profile = useQuery<DeputyProfileResponse>({
    queryKey: ['depute', uid],
    queryFn: () => fetchJson(`/api/deputes/${uid}`),
  })

  if (profile.isLoading) return <Loading>Chargement de la fiche…</Loading>
  if (profile.isError) {
    const missing = profile.error instanceof Error && profile.error.message === 'HTTP 404'
    return (
      <>
        <BackLink to="/deputes">Tous les députés</BackLink>
        {missing ? (
          <p className="mt-6 text-ink-soft">Aucun député de la législature ne porte cet identifiant.</p>
        ) : (
          <ErrorPanel error={profile.error} />
        )}
      </>
    )
  }
  const p = profile.data!
  const mandates = currentLegislatureMandates(p)
  const memberships = datedMemberships(p.group_memberships)

  function selectTab(next: Tab) {
    // Les filtres d'un onglet ne suivent pas dans l'autre.
    setParams(next === 'votes' ? {} : { onglet: next }, { replace: true })
  }

  return (
    <div className="lg:grid lg:grid-cols-[280px_minmax(0,1fr)] lg:items-start lg:gap-x-10">
      <aside className="lg:sticky lg:top-24 lg:max-h-[calc(100vh-7rem)] lg:overflow-y-auto lg:pb-6">
        <BackLink to="/deputes" className="text-ink-soft">
          Tous les députés
        </BackLink>
        <Identity profile={p} mandate={mandates[0]} memberships={memberships} />
        <div className="mt-4 empty:hidden">
          <Convictions key={uid} source="actor" id={uid} collapsed />
        </div>
        <div className="mt-8 hidden lg:block">
          <Legislature mandates={mandates} memberships={memberships} profile={p} />
        </div>
      </aside>

      <div className="mt-8 min-w-0 lg:mt-12">
        <div className="-mx-5 border-b border-line md:mx-0">
          <div role="tablist" aria-label="Sections de la fiche" className="-mb-px flex gap-4 overflow-x-auto px-5 [scrollbar-width:none] sm:gap-6 md:px-0">
            {TABS.map((t) => {
              const active = tab === t.value
              return (
                <button
                  key={t.value}
                  ref={active ? revealTab : undefined}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  onClick={() => selectTab(t.value)}
                  className={`min-h-11 shrink-0 border-b-2 text-[15px] font-semibold transition-colors ${FOCUS} ${
                    active ? 'border-accent text-ink' : 'border-transparent text-ink-soft hover:text-ink'
                  }`}
                >
                  {t.label}
                </button>
              )
            })}
          </div>
        </div>

        <div role="tabpanel" className="mt-8">
          {tab === 'votes' && <DeputyVotes uid={uid} name={p.full_name} memberships={memberships} />}
          {tab === 'initiatives' && <DeputyInitiatives uid={uid} />}
          {tab === 'declarations' && <Declarations uid={uid} capacity="deputy" />}
          {tab === 'parcours' && (
            <>
              <div className="lg:hidden">
                <Legislature mandates={mandates} memberships={memberships} profile={p} />
              </div>
              <Before profile={p} legislature={mandates[0]?.legislature} />
            </>
          )}
          <Sources profile={p} />
        </div>
      </div>
    </div>
  )
}

function Identity({
  profile,
  mandate,
  memberships,
}: {
  profile: DeputyProfileResponse
  mandate: DeputyMandateDto | undefined
  memberships: GroupMembershipDto[]
}) {
  const { byUid } = useGroupMeta()
  const ongoing = mandate?.ongoing ?? false
  const current = ongoing ? memberships.find((m) => m.end == null) : memberships[0]
  const place = mandate
    ? constituencyLabel(mandate.department_name, mandate.department_code, mandate.constituency_number, true)
    : null

  return (
    <header className="mt-4">
      <div className="flex items-center gap-4 lg:block">
        <ActorPortrait uid={profile.uid} className="size-[88px] lg:size-32" />
        <h2 className="min-w-0 heading-2 text-ink md:heading-1 lg:mt-4">{profile.full_name}</h2>
      </div>
      <ActorPortraitCredit uid={profile.uid} className="mt-2" />
      {current ? (
        <div className="mt-2 grid grid-cols-[12px_1fr] items-baseline gap-x-2.5">
          <Dot color={byUid.get(current.group_uid)?.color} size={12} />
          <p className="text-[18px] font-semibold text-ink">{current.group_label}</p>
          <p className="col-start-2 text-[13px] text-ink-soft">
            {ongoing
              ? `${current.quality} · depuis le ${formatDay(current.start)}`
              : `Dernier groupe · ${current.quality}${current.end ? ` · jusqu’au ${formatDay(current.end)}` : ''}`}
          </p>
        </div>
      ) : (
        <p className="mt-2 text-sm text-ink-soft">Aucun groupe n’est publié pour ce député.</p>
      )}

      <dl className="mt-3 text-[15px] lg:mt-5 lg:divide-y lg:divide-line lg:border-t lg:border-line">
        {place && (
          <div className="lg:py-3">
            <dt className="hidden text-[13px] text-ink-faint lg:block">Circonscription</dt>
            <dd className="text-ink-soft lg:font-semibold lg:text-ink">{place}</dd>
          </div>
        )}
        {mandate && (
          <div className="mt-1 lg:mt-0 lg:py-3">
            <dt className="hidden text-[13px] text-ink-faint lg:block">
              Mandat · {mandate.legislature}
              <sup>e</sup> législature
            </dt>
            <dd className={`flex items-center gap-2 ${ongoing ? 'text-ink-soft lg:font-semibold lg:text-ink' : 'font-semibold text-ink'}`}>
              <MandateDot ongoing={ongoing} />
              {ongoing
                ? `Mandat en cours${mandate.took_office ? ` depuis le ${formatDay(mandate.took_office)}` : ''}`
                : `Mandat terminé${mandate.ended ? ` le ${formatDay(mandate.ended)}` : ''}`}
            </dd>
            {!ongoing && mandate.end_cause && (
              <dd className="pl-4 text-ink-soft">Cause officielle : {mandate.end_cause}</dd>
            )}
          </div>
        )}
      </dl>
      {profile.official_url && (
        <p className="mt-4 text-[15px] lg:border-t lg:border-line lg:pt-4">
          <OutLink href={profile.official_url}>Fiche sur le site de l’Assemblée nationale</OutLink>
        </p>
      )}
    </header>
  )
}

function SubTitle({ children }: { children: ReactNode }) {
  return <h4 className="mt-5 mb-2 text-[13px] font-semibold text-ink-faint">{children}</h4>
}

/** Dans cette législature : mandat, frise des groupes datés, fonctions datées. */
function Legislature({
  mandates,
  memberships,
  profile,
}: {
  mandates: DeputyMandateDto[]
  memberships: GroupMembershipDto[]
  profile: DeputyProfileResponse
}) {
  const { byUid } = useGroupMeta()
  const first = mandates[mandates.length - 1]
  const last = mandates[0]

  // Fonctions regroupées par intitulé et organe, chaque période sur sa ligne.
  const functions = new Map<string, { label: string; body: string; periods: [string, string | null][] }>()
  for (const f of [...profile.functions].sort((a, b) => b.start.localeCompare(a.start))) {
    const key = `${f.label}|${f.body_uid}`
    const entry = functions.get(key) ?? { label: f.label, body: f.body_label, periods: [] }
    entry.periods.push([f.start, f.end])
    functions.set(key, entry)
  }
  for (const g of profile.group_presidencies) {
    const key = `presidence|${g.group_uid}`
    const entry = functions.get(key) ?? { label: 'Présidence du groupe', body: g.group_label, periods: [] }
    entry.periods.push([g.start, g.end])
    functions.set(key, entry)
  }

  return (
    <section>
      <h3 className="heading-3 text-ink">Dans cette législature</h3>
      {first && (
        <p className="mt-1 text-[13px] text-ink-soft">
          {first.legislature}e législature · mandat{' '}
          {periodLabel(first.took_office, last?.ongoing ? null : last?.ended ?? null)}
          {first.entry_cause && ` · entrée : ${first.entry_cause}`}
        </p>
      )}

      <SubTitle>Groupes</SubTitle>
      {memberships.length === 0 ? (
        <p className="text-sm text-ink-soft">Aucun groupe n’est publié pour ce député.</p>
      ) : (
        <ol className="relative">
          {memberships.map((m, index) => (
            <li key={`${m.group_uid}-${m.start}`} className="relative grid grid-cols-[12px_1fr] gap-x-3 pb-3.5 last:pb-0">
              {index < memberships.length - 1 && (
                <span aria-hidden className="absolute top-[20px] bottom-[-4px] left-[5.5px] w-px bg-line" />
              )}
              <span className="relative pt-[5px]">
                <Dot color={byUid.get(m.group_uid)?.color} size={12} />
              </span>
              <div>
                <p className="font-semibold text-ink">{m.group_label}</p>
                <p className="text-[13px] text-ink-soft">
                  {m.quality} · {periodLabel(m.start, m.end)}
                </p>
              </div>
            </li>
          ))}
        </ol>
      )}

      <SubTitle>Fonctions</SubTitle>
      {functions.size === 0 ? (
        <p className="text-[15px] text-ink-soft">
          Aucune fonction n’est publiée par l’Assemblée pour cette législature.
        </p>
      ) : (
        <ul className="border-t border-line">
          {[...functions.values()].map((f) => (
            <li key={`${f.label}-${f.body}`} className="border-b border-line py-3 last:border-b-0">
              <p className="font-semibold text-ink">{f.label}</p>
              <p className="text-[14px] text-ink-soft">{f.body}</p>
              <ul className="mt-1 text-[13px] text-ink-soft">
                {f.periods.map(([start, end]) => (
                  <li key={start}>{periodLabel(start, end)}</li>
                ))}
              </ul>
            </li>
          ))}
        </ul>
      )}
      <SourceLine />
    </section>
  )
}

/** Avant cette législature : mandats antérieurs à l'Assemblée, profession déclarée. */
function Before({ profile, legislature }: { profile: DeputyProfileResponse; legislature: number | undefined }) {
  const earlier = profile.mandates
    .filter((m) => legislature == null || m.legislature < legislature)
    .sort((a, b) => b.legislature - a.legislature || (b.took_office ?? '').localeCompare(a.took_office ?? ''))
  const job = profile.profession

  return (
    <section className="mt-10 lg:mt-0">
      <h3 className="heading-3 text-ink">Avant cette législature</h3>
      <SubTitle>Mandats à l’Assemblée avant la {legislature}e législature</SubTitle>
      {earlier.length === 0 ? (
        <p className="text-[15px] text-ink-soft">Aucun mandat antérieur n’est publié par l’Assemblée.</p>
      ) : (
        <ul className="border-t border-line">
          {earlier.map((m) => (
            <li key={m.uid} className="border-b border-line py-3 last:border-b-0">
              <p className="font-semibold text-ink">
                {m.legislature}
                <sup>e</sup> législature
              </p>
              <p className="text-[13px] text-ink-soft">
                {periodLabel(m.took_office, m.ended)}
                {m.end_cause && ` · ${m.end_cause}`}
              </p>
              <p className="text-[13px] text-ink-soft">
                {constituencyLabel(m.department_name, m.department_code, m.constituency_number, true)}
              </p>
            </li>
          ))}
        </ul>
      )}
      <SourceLine />

      <SubTitle>Profession déclarée à l’Assemblée</SubTitle>
      {job?.label ? (
        <>
          <p className="text-[18px] font-semibold text-ink">{job.label}</p>
          {job.category && <p className="mt-1 text-[13px] text-ink-soft">Catégorie : {job.category}</p>}
        </>
      ) : (
        <p className="text-[15px] text-ink-soft">Aucune profession n’est déclarée à l’Assemblée.</p>
      )}
      <SourceLine />
    </section>
  )
}

const LIMITS = [
  'L’Assemblée publie des groupes parlementaires, pas des partis. Certains groupes rassemblent plusieurs partis, des députés y sont rattachés sans en être membres, et certains partis n’ont aucun groupe. Le libellé affiché est celui du groupe.',
  'Le groupe affiché est celui du député à la date de chaque vote, de chaque amendement et de chaque explication : un changement de groupe ne réécrit pas le passé.',
  'Les votes à main levée ne sont pas publiés par l’Assemblée : ils sont absents de ces chiffres, comme du reste du site.',
  'Les fonctions reprises sont celles du Bureau, des commissions permanentes et de la présidence de groupe.',
  'La déclaration de situation patrimoniale des députés n’est consultable qu’en préfecture.',
  'Aucun taux, aucun classement, aucune note : les nombres affichés sont des décomptes bruts.',
]

function Sources({ profile }: { profile: DeputyProfileResponse }) {
  const sync = useRegistrySync()
  return (
    <details className="group mt-12 border-t border-line pt-5">
      <summary className={`flex cursor-pointer list-none items-start justify-between gap-4 ${FOCUS}`}>
        <span>
          <span className="block text-[17px] text-ink">Sources et limites</span>
          <span className="block text-[13px] text-ink-soft">Origine des données et ce qu’elles ne disent pas.</span>
        </span>
        <Icon name="down" className="mt-1 size-4 text-ink-soft transition-transform group-open:rotate-180" />
      </summary>
      <h4 className="mt-6 text-[13px] font-semibold text-ink-faint">Sources, toutes publiques</h4>
      <p className="mt-2 text-[15px] leading-relaxed text-ink">
        Assemblée nationale : fiche du député, scrutins publics, amendements, comptes rendus de séance.
        {sync && <> Dernière synchronisation du registre des députés et des groupes : {sync}.</>}
      </p>
      <p className="mt-2 text-[15px] leading-relaxed text-ink">
        Haute Autorité pour la transparence de la vie publique : déclarations d’intérêts (Licence Ouverte).
      </p>
      {profile.official_url && (
        <p className="mt-4 text-[15px]">
          <OutLink href={profile.official_url}>Fiche du député sur le site de l’Assemblée nationale</OutLink>
        </p>
      )}
      <h4 className="mt-6 text-[13px] font-semibold text-ink-faint">Limites</h4>
      <ul className="mt-2 flex flex-col gap-3 text-[15px] leading-relaxed text-ink">
        {LIMITS.map((l) => (
          <li key={l} className="grid grid-cols-[28px_1fr]">
            <span aria-hidden className="text-ink-faint">–</span>
            {l}
          </li>
        ))}
      </ul>
      <p className="mt-4 text-[13px]">
        <Link to="/comprendre" className="link">
          Comprendre un vote à l’Assemblée
        </Link>
      </p>
    </details>
  )
}
