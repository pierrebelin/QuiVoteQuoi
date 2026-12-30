import type { ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router'
import { ActorPortrait, ActorPortraitCredit } from '../ActorPortrait'
import { BottomSheet } from '../BottomSheet'
import Convictions from '../convictions/Convictions'
import Declarations from '../declarations/Declarations'
import DecreeLink from './DecreeLink'
import { Dot, OutLink } from '../deputies/shared'
import { fetchJson } from '../../lib/fetchJson'
import { useGroupMeta } from '../../lib/useGroupMeta'
import { constituencyLabel, datedMemberships, deputyPath } from '../../lib/deputies'
import { governmentName, memberTerms, personName, termsByOffice } from '../../lib/government'
import { formatDateShort } from '../../types/scrutins'
import type { GovernmentDto, GovernmentHolderDto } from '../../types/government'
import type { DeputyProfileResponse } from '../../types/deputies'

function period(start: string, end: string | null) {
  return end ? `${formatDateShort(start)} – ${formatDateShort(end)}` : `depuis le ${formatDateShort(start)}`
}

function Heading({ children }: { children: ReactNode }) {
  return <h3 className="heading-3 text-ink">{children}</h3>
}

/**
 * Fiche d'un membre du Gouvernement, en tiroir sur la page Gouvernement
 * (#1521) : fonction en cours ou dernière, fonctions depuis juillet 2024
 * groupées par portefeuille, titulaires avant et après, le mandat de député
 * s'il a siégé, puis les déclarations à la HATVP. Tout vient des données déjà
 * chargées par la page, sauf le mandat de député, lu sur la fiche du député
 * quand le référentiel le connaît, et les déclarations, lues par leur section.
 */
export default function GovernmentMemberSheet({
  governments,
  actorUid,
  onClose,
  onOpenMember,
}: {
  governments: GovernmentDto[]
  actorUid: string
  onClose: () => void
  onOpenMember: (uid: string) => void
}) {
  const terms = memberTerms(governments, actorUid)
  const latest = terms[0]
  const name = latest ? personName(latest.member) : 'Membre du Gouvernement'

  return (
    <BottomSheet open onClose={onClose} title={name} sideOnWide>
      <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 pb-6">
        {!latest ? (
          <p className="py-4 text-ink-soft">Aucune fonction publiée pour cette personne.</p>
        ) : (
          <div className="flex flex-col gap-7 pt-1">
            <section className="flex flex-col gap-3">
              <div className="flex items-center gap-4">
                <ActorPortrait uid={actorUid} className="size-24" />
                <ActorPortraitCredit uid={actorUid} className="min-w-0" />
              </div>
              <div className="flex flex-col gap-1 rounded-2xl bg-surface p-4">
                {latest.member.ongoing ? (
                  <>
                    <span className="text-[13px] font-semibold text-accent-ink">
                      {latest.member.office.short_label}
                    </span>
                    <span className="text-[17px] leading-snug font-semibold text-ink">{latest.member.label}</span>
                    <span className="text-[13px] text-ink-faint">
                      Gouvernement {governmentName(latest.government.name)} · depuis le{' '}
                      {formatDateShort(latest.member.start)}
                    </span>
                  </>
                ) : (
                  <>
                    <span className="text-[13px] font-semibold text-ink-faint">
                      Ne fait plus partie du Gouvernement
                    </span>
                    <span className="text-[17px] leading-snug font-semibold text-ink">
                      Dernière fonction : {latest.member.office.short_label}
                    </span>
                    <span className="text-[13px] text-ink-faint">
                      {latest.member.label} · Gouvernement {governmentName(latest.government.name)}
                      {latest.member.end && ` · jusqu’au ${formatDateShort(latest.member.end)}`}
                    </span>
                  </>
                )}
              </div>
              {latest.member.official_url && (
                <div className="flex flex-col items-start gap-2">
                  <Link to={deputyPath(actorUid)} className="link font-semibold">
                    Sa fiche de député : votes, initiatives
                    <span aria-hidden> →</span>
                  </Link>
                  <OutLink href={latest.member.official_url}>Fiche sur le site de l’Assemblée nationale</OutLink>
                </div>
              )}
            </section>

            <section>
              <Heading>Au Gouvernement</Heading>
              <p className="mt-1 text-[13px] text-ink-faint">
                Fonctions depuis juillet 2024, de la plus récente à la plus ancienne.
              </p>
              <div className="mt-3">
                {termsByOffice(terms).map((block, i) => (
                  <div key={`${block.office}-${i}`} className="flex flex-col gap-2.5 border-t border-line py-4">
                    <span className="text-[13px] font-semibold text-accent-ink">{block.office}</span>
                    <ol>
                      {block.terms.map(({ member, government }, j) => (
                        <li key={member.source_uid} className="relative grid grid-cols-[12px_1fr] gap-x-3 pb-3 last:pb-0">
                          {j < block.terms.length - 1 && (
                            <span aria-hidden className="absolute top-[18px] bottom-0 left-[5.5px] w-px bg-line" />
                          )}
                          <span
                            aria-hidden
                            className={`relative mt-[5px] size-3 rounded-full border-2 ${
                              member.ongoing ? 'border-accent bg-accent' : 'border-line-strong bg-canvas'
                            }`}
                          />
                          <div className="flex flex-col gap-0.5">
                            <span className="font-semibold text-ink">Gouvernement {governmentName(government.name)}</span>
                            <span className="text-sm text-ink-soft">{member.label}</span>
                            <span className="text-[13px] text-ink-faint">
                              {period(member.start, member.ongoing ? null : member.end)}
                            </span>
                            {member.appointment_decree ? (
                              <DecreeLink label="Nomination" decree={member.appointment_decree} />
                            ) : (
                              <span className="text-[13px] text-ink-faint">
                                Nomination : aucun décret rattaché avec certitude
                              </span>
                            )}
                            {member.attribution_decrees.map((decree) => (
                              <DecreeLink key={decree.nor} label="Attributions" decree={decree} />
                            ))}
                            {member.end_decree ? (
                              <DecreeLink label="Fin de fonction" decree={member.end_decree} />
                            ) : (
                              member.end != null &&
                              member.end === government.end &&
                              government.cessation_decree && (
                                <DecreeLink label="Démission du Gouvernement" decree={government.cessation_decree} />
                              )
                            )}
                          </div>
                        </li>
                      ))}
                    </ol>
                    {(block.predecessor || block.successor) && (
                      <div className="flex flex-col gap-0.5 rounded-xl bg-surface px-3 py-2.5 text-[13px] text-ink-faint">
                        {block.predecessor && (
                          <Holder label="Avant" holder={block.predecessor} onOpen={onOpenMember} until />
                        )}
                        {block.successor && <Holder label="Après" holder={block.successor} onOpen={onOpenMember} />}
                      </div>
                    )}
                  </div>
                ))}
              </div>
            </section>

            <Assembly actorUid={actorUid} known={latest.member.official_url != null} />

            <Convictions key={`condamnations-${actorUid}`} source="actor" id={actorUid} collapsed={false} />

            <section className="flex flex-col gap-3">
              <Heading>Déclaré à la HATVP</Heading>
              <Declarations key={actorUid} uid={actorUid} capacity="government_member" titled />
            </section>

            <section className="flex flex-col gap-2 rounded-2xl bg-surface p-4 text-sm text-ink-soft">
              <Heading>Sources et limites</Heading>
              <p>
                Fonctions publiées par l’Assemblée nationale (organes « Gouvernement »), depuis le premier
                gouvernement en place en juillet 2024.
              </p>
              <p>
                L’intitulé exact du poste n’est pas toujours publié : « Ministre » seul en est la trace. Le décret
                de nomination le donne en entier.
              </p>
              <p>
                Décrets du Journal officiel, rattachés par date de parution et nom complet ; les attributions, par
                l’intitulé de la fonction. Une fonction commence le jour où le décret paraît, souvent le lendemain
                de sa signature. Après une démission, le Gouvernement expédie les affaires courantes jusqu’au
                suivant.
              </p>
              <p>
                « Avant » et « Après » : titulaire précédent ou suivant d’un poste de même intitulé, une autre
                personne. Rien n’est affiché sinon.
              </p>
            </section>
          </div>
        )}
      </div>
    </BottomSheet>
  )
}

/** Titulaire avant ou après : son nom ouvre sa propre fiche dans le tiroir. */
function Holder({
  label,
  holder,
  onOpen,
  until = false,
}: {
  label: string
  holder: GovernmentHolderDto
  onOpen: (uid: string) => void
  until?: boolean
}) {
  return (
    <span>
      {label} :{' '}
      <button
        type="button"
        onClick={() => onOpen(holder.actor_uid)}
        className="font-semibold text-ink-soft underline decoration-accent decoration-2 underline-offset-[3px] hover:text-accent-ink"
      >
        {personName(holder)}
      </button>
      {until
        ? holder.end && `, jusqu’au ${formatDateShort(holder.end)}`
        : `, ${period(holder.start, holder.end)}`}
      {holder.government_name && ` (${governmentName(holder.government_name)})`}
    </span>
  )
}

/** Mandat de député, lu sur la fiche du député (même cache que la page député). */
function Assembly({ actorUid, known }: { actorUid: string; known: boolean }) {
  const { byUid } = useGroupMeta()
  const query = useQuery<DeputyProfileResponse>({
    queryKey: ['depute', actorUid],
    queryFn: () => fetchJson(`/api/deputes/${actorUid}`),
    enabled: known,
  })

  if (!known) {
    return (
      <section className="flex flex-col gap-1">
        <Heading>À l’Assemblée nationale</Heading>
        <p className="text-ink-soft">Aucun mandat de député publié par l’Assemblée nationale.</p>
      </section>
    )
  }
  const profile = query.data
  if (!profile) {
    return (
      <section className="flex flex-col gap-1">
        <Heading>À l’Assemblée nationale</Heading>
        <p className="text-[13px] text-ink-faint">
          {query.isError ? 'Mandat de député indisponible pour le moment.' : 'Chargement du mandat de député…'}
        </p>
      </section>
    )
  }
  const mandates = [...profile.mandates].sort((a, b) => b.legislature - a.legislature)
  const legislature = mandates[0]?.legislature
  const current = mandates.filter((m) => m.legislature === legislature)
  const before = mandates.filter((m) => m.legislature !== legislature)
  const memberships = datedMemberships(profile.group_memberships)

  return (
    <section className="flex flex-col gap-4">
      <Heading>À l’Assemblée nationale</Heading>
      {current.map((m) => (
        <div key={m.uid} className="flex flex-col gap-0.5">
          <span className="font-semibold text-ink">
            Député, {m.legislature}
            <sup>e</sup> législature
          </span>
          <span className="text-[13px] text-ink-faint">
            {constituencyLabel(m.department_name, m.department_code, m.constituency_number, true)}
          </span>
          {m.took_office && (
            <span className="text-[13px] text-ink-faint">{period(m.took_office, m.ongoing ? null : m.ended)}</span>
          )}
          {m.end_cause && !m.ongoing && <span className="text-[13px] text-ink-faint">Fin : {m.end_cause}</span>}
        </div>
      ))}
      {memberships.length > 0 && (
        <div className="flex flex-col gap-2">
          <h4 className="text-[13px] font-semibold text-ink-faint">Groupes</h4>
          <ol className="flex flex-col gap-2.5">
            {memberships.map((g) => (
              <li key={`${g.group_uid}-${g.start}`} className="grid grid-cols-[12px_1fr] gap-x-3">
                <span className="pt-[5px]">
                  <Dot color={byUid.get(g.group_uid)?.color} size={12} />
                </span>
                <div>
                  <p className="font-semibold text-ink">{g.group_label}</p>
                  <p className="text-[13px] text-ink-faint">
                    {g.quality} · {period(g.start, g.end)}
                  </p>
                </div>
              </li>
            ))}
          </ol>
        </div>
      )}
      {before.length > 0 && (
        <div className="flex flex-col">
          <h4 className="text-[13px] font-semibold text-ink-faint">Mandats avant la {legislature}e législature</h4>
          <ul>
            {before.map((m) => (
              <li key={m.uid} className="flex flex-col gap-0.5 border-t border-line py-3 first:border-t-0">
                <span className="font-semibold text-ink">
                  {m.legislature}
                  <sup>e</sup> législature
                </span>
                <span className="text-[13px] text-ink-faint">
                  {m.took_office && period(m.took_office, m.ended)}
                  {m.end_cause && ` · ${m.end_cause}`}
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  )
}
