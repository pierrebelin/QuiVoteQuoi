import { useEffect, useRef } from 'react'
import { Link } from 'react-router'
import { FOCUS } from '../SheetControls'
import { governmentName, governmentPath } from '../../lib/government'
import { formatDateShort } from '../../types/scrutins'
import type { GovernmentDto } from '../../types/government'

/**
 * Frise des gouvernements, qui sert de sélecteur. Cases de largeur égale :
 * aucune n'est proportionnée à la durée du gouvernement.
 */
export default function GovernmentStrip({
  governments,
  selected,
  defaultUid,
}: {
  governments: GovernmentDto[]
  selected: GovernmentDto
  defaultUid: string
}) {
  const selectedRef = useRef<HTMLAnchorElement>(null)
  // Sur mobile la frise défile : la case choisie doit rester visible.
  useEffect(() => {
    selectedRef.current?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [selected.uid])

  return (
    <nav
      aria-label="Choisir un gouvernement"
      className="-mx-5 flex gap-2 overflow-x-auto px-5 pb-1.5 [scrollbar-width:none] md:mx-0 md:grid md:grid-flow-col md:auto-cols-fr md:gap-3 md:overflow-visible md:px-0"
    >
      {governments.map((g) => {
        const on = g.uid === selected.uid
        return (
          <Link
            key={g.uid}
            ref={on ? selectedRef : undefined}
            to={governmentPath(g.uid, g.uid === defaultUid)}
            aria-current={on ? 'page' : undefined}
            className={`flex min-h-[74px] w-[142px] flex-none flex-col gap-1 rounded-2xl px-3.5 py-3 transition-colors md:w-auto md:min-h-20 md:px-[18px] md:py-4 ${FOCUS} ${
              on ? 'bg-ink text-canvas' : 'bg-surface text-ink hover:bg-surface-soft'
            }`}
          >
            <b className="font-semibold">{governmentName(g.name)}</b>
            <span className={`text-[13px] leading-snug ${on ? 'text-canvas/75' : 'text-ink-faint'}`}>
              {g.ongoing || g.end == null
                ? `depuis le ${formatDateShort(g.start)}`
                : `${formatDateShort(g.start)} – ${formatDateShort(g.end)}`}
            </span>
          </Link>
        )
      })}
    </nav>
  )
}
