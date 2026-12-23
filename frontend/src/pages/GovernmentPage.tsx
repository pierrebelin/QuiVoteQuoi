import { useQuery } from '@tanstack/react-query'
import { Link, useParams, useSearchParams } from 'react-router'
import DecreeLink from '../components/government/DecreeLink'
import GovernmentMemberRow from '../components/government/GovernmentMemberRow'
import GovernmentMemberSheet from '../components/government/GovernmentMemberSheet'
import GovernmentStrip from '../components/government/GovernmentStrip'
import { ErrorPanel, Loading, PageHeader } from '../components/ui'
import { fetchJson } from '../lib/fetchJson'
import { GOVERNMENT_PATH, MEMBER_PARAM, byQuality, composition, defaultGovernment, governmentName } from '../lib/government'
import { formatDate } from '../types/scrutins'
import type { GovernmentDto, GovernmentHistoryResponse } from '../types/government'

const LEDE =
  'Composition du Gouvernement telle que publiée par l’Assemblée nationale, dans l’ordre protocolaire publié. Un nom ouvre la fiche du membre : ses fonctions depuis juillet 2024 et, s’il a siégé, son mandat de député.'

/**
 * Gouvernements de la législature (#1521) : une frise pour choisir, puis la
 * composition du gouvernement choisi, groupée par qualité dans l'ordre publié.
 * Le gouvernement en cours est l'adresse nue ; un autre vit sous son uid. La
 * fiche d'un membre s'ouvre en tiroir et vit dans `?membre=<uid>` : l'adresse
 * se partage tiroir ouvert.
 */
export default function GovernmentPage() {
  const { uid } = useParams<{ uid?: string }>()
  const query = useQuery<GovernmentHistoryResponse>({
    queryKey: ['gouvernement'],
    queryFn: () => fetchJson<GovernmentHistoryResponse>('/api/gouvernement'),
  })

  const governments = query.data?.governments ?? []
  const fallback = defaultGovernment(governments)
  const selected = uid ? governments.find((g) => g.uid === uid) : fallback
  const [params, setParams] = useSearchParams()
  const memberUid = params.get(MEMBER_PARAM)
  const openMember = (actorUid: string) => setParams({ [MEMBER_PARAM]: actorUid })
  const closeMember = () =>
    setParams((current) => {
      const next = new URLSearchParams(current)
      next.delete(MEMBER_PARAM)
      return next
    })

  return (
    <>
      <PageHeader title="Gouvernement" lede={LEDE} />

      {query.isLoading && <Loading>Chargement des gouvernements…</Loading>}
      {query.isError && <ErrorPanel error={query.error} />}
      {query.data && !fallback && (
        <p className="border-t border-line py-6 text-ink-soft">Aucun gouvernement publié.</p>
      )}

      {fallback && (
        <>
          <section className="flex flex-col gap-3">
            <h2 className="text-[13px] font-semibold text-ink-faint">Gouvernements en fonction depuis juillet 2024</h2>
            <GovernmentStrip governments={governments} selected={selected ?? fallback} defaultUid={fallback.uid} />
          </section>
          {selected ? (
            <GovernmentComposition government={selected} onOpen={openMember} />
          ) : (
            <p className="mt-8 border-t border-line py-6 text-ink-soft">
              Ce gouvernement n’est pas publié.{' '}
              <Link to={GOVERNMENT_PATH} className="font-semibold text-accent-ink hover:underline">
                Voir le gouvernement {fallback.ongoing ? 'en cours' : 'le plus récent'}
              </Link>
            </p>
          )}
          {memberUid && (
            <GovernmentMemberSheet
              governments={governments}
              actorUid={memberUid}
              onClose={closeMember}
              onOpenMember={openMember}
            />
          )}
        </>
      )}
    </>
  )
}

function GovernmentComposition({ government, onOpen }: { government: GovernmentDto; onOpen: (uid: string) => void }) {
  const { members, left } = composition(government)
  const ended = !government.ongoing && government.end != null
  // Un gouvernement commence avec la nomination de son Premier ministre.
  const formation = government.members.find((m) => m.start === government.start)?.appointment_decree
  return (
    <>
      <section className="mt-6 flex flex-col gap-1 md:mt-10">
        <h2 className="heading-2 text-ink">{governmentName(government.name)}</h2>
        <p className="text-ink-soft">
          {ended
            ? `Du ${formatDate(government.start)} au ${formatDate(government.end!)}`
            : `En fonction depuis le ${formatDate(government.start)}`}
        </p>
        {formation && <DecreeLink label="Nomination du Premier ministre" decree={formation} />}
        {government.cessation_decree && (
          <DecreeLink label="Démission du Gouvernement" decree={government.cessation_decree} />
        )}
        {ended && (
          <p className="mt-3 text-[13px] font-semibold text-ink-faint">
            Composition au {formatDate(government.end!)}
          </p>
        )}
      </section>

      {byQuality(members).map((section, i) => (
        <section key={`${section.quality}-${i}`} className="mt-5 flex flex-col gap-1.5 md:mt-7">
          <h3 className="heading-4 pt-2 text-ink">{section.heading}</h3>
          <ul className="md:grid md:grid-cols-2 md:gap-x-12">
            {section.members.map((m) => (
              <GovernmentMemberRow key={m.source_uid} member={m} onOpen={onOpen} />
            ))}
          </ul>
        </section>
      ))}

      {left.length > 0 && (
        <section className="mt-7 flex flex-col gap-1.5 rounded-2xl bg-surface px-5 py-5 md:mt-10 md:px-6">
          <h2 className="heading-3 text-ink">Ont quitté ce gouvernement</h2>
          <p className="text-[13px] text-ink-faint">Fonctions terminées avant la fin du gouvernement.</p>
          <ul className="md:grid md:grid-cols-2 md:gap-x-12">
            {left.map((m) => (
              <GovernmentMemberRow key={m.source_uid} member={m} left onOpen={onOpen} />
            ))}
          </ul>
        </section>
      )}
    </>
  )
}
