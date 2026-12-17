import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { deputyPath } from '../lib/deputies'

/**
 * Mention d'un député : lien vers sa fiche quand le référentiel le connaît
 * (la source publie son URL officielle), texte brut sinon. Aucun appariement
 * par nom : seul l'uid de l'Assemblée relie une mention à une fiche.
 */
export default function DeputyLink({
  uid,
  officialUrl,
  className,
  linkClassName = 'hover:underline',
  title,
  children,
}: {
  uid: string | null | undefined
  officialUrl: string | null | undefined
  className?: string
  linkClassName?: string
  title?: string
  children: ReactNode
}) {
  if (!uid || !officialUrl) {
    return (
      <span className={className} title={title}>
        {children}
      </span>
    )
  }
  return (
    <Link to={deputyPath(uid)} className={[className, linkClassName].filter(Boolean).join(' ')} title={title}>
      {children}
    </Link>
  )
}
