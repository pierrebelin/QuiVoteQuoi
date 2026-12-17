import { governmentName, personName } from '../../lib/government'
import { formatDateShort } from '../../types/scrutins'
import type { GovernmentMemberDto } from '../../types/government'

/** Nom souligné : il ouvre la fiche du membre en tiroir. */
const MEMBER_LINK =
  'underline decoration-accent decoration-2 underline-offset-[3px] hover:text-accent-ink'

function period(start: string, end: string | null) {
  return end ? `${formatDateShort(start)} – ${formatDateShort(end)}` : `depuis le ${formatDateShort(start)}`
}

/**
 * Une fonction gouvernementale : portefeuille, nom, intitulé accordé, dates
 * publiées, et le titulaire précédent du portefeuille quand l'API le connaît.
 * `left` : fonction terminée avant la fin du gouvernement. Un nom ouvre la
 * fiche de la personne (`onOpen`).
 */
export default function GovernmentMemberRow({
  member,
  left = false,
  onOpen,
}: {
  member: GovernmentMemberDto
  left?: boolean
  onOpen: (uid: string) => void
}) {
  const p = member.predecessor
  return (
    <li className="flex flex-col gap-1 border-t border-line py-3.5">
      <span className={`text-[13px] font-semibold ${left ? 'text-ink-faint' : 'text-accent-ink'}`}>
        {member.office.short_label}
      </span>
      <span className="flex items-baseline justify-between gap-3">
        <button
          type="button"
          onClick={() => onOpen(member.actor_uid)}
          className={`text-left text-[17px] font-semibold text-ink ${MEMBER_LINK}`}
        >
          {personName(member)}
        </button>
        {!left && (
          <span className="shrink-0 whitespace-nowrap text-[13px] text-ink-faint">
            {period(member.start, member.ongoing ? null : member.end)}
          </span>
        )}
      </span>
      <span className="text-[13px] text-ink-soft">
        {member.label}
        {left && ` · ${period(member.start, member.end)}`}
      </span>
      {p && !left && (
        <span className="text-[13px] text-ink-faint">
          Avant :{' '}
          <button type="button" onClick={() => onOpen(p.actor_uid)} className={MEMBER_LINK}>
            {personName(p)}
          </button>
          {p.end && `, jusqu’au ${formatDateShort(p.end)}`}
          {p.government_name && ` (${governmentName(p.government_name)})`}
        </span>
      )}
    </li>
  )
}
