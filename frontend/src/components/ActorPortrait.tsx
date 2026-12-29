import { Link } from 'react-router'
import { actorPortraitSrc, useActorPortraitCredits } from '../lib/actorPortraits'
import PortraitFrame from './PortraitFrame'

/** Portrait d'un député ou d'un membre du Gouvernement. Même taille, même
 * traitement pour tous, sans couleur de groupe (README §6). Décoratif : le nom
 * est toujours écrit à côté. */
export function ActorPortrait({ uid, className }: { uid: string; className: string }) {
  return <PortraitFrame src={actorPortraitSrc(uid)} className={className} />
}

/** Année, auteur et licence de la photo, dus par la licence. Rien sans photo. */
export function ActorPortraitCredit({ uid, className = '' }: { uid: string; className?: string }) {
  const hasPortrait = actorPortraitSrc(uid) !== null
  const { data } = useActorPortraitCredits(hasPortrait)
  const credit = data?.[uid]
  if (!credit) return null
  return (
    <p className={`text-xs leading-snug text-ink-faint ${className}`}>
      {credit.year ? `Photo de ${credit.year}` : 'Photo non datée'} ·{' '}
      <a href={credit.page} target="_blank" rel="noreferrer" className="link">
        {credit.author}
      </a>{' '}
      ·{' '}
      {credit.license_url ? (
        <a href={credit.license_url} target="_blank" rel="noreferrer" className="link">
          {credit.license}
        </a>
      ) : (
        credit.license
      )}{' '}
      ·{' '}
      <Link to="/portraits" className="link">
        Tous les crédits
      </Link>
    </p>
  )
}
