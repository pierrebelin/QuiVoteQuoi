import { formatDate } from '../../types/scrutins'
import type { DecreeDto } from '../../types/government'

/** Renvoi à un décret du Journal officiel : date de signature, numéro NOR, page Légifrance. */
export default function DecreeLink({ label, decree }: { label: string; decree: DecreeDto }) {
  return (
    <span className="text-[13px] text-ink-faint">
      {label} :{' '}
      <a href={decree.url} target="_blank" rel="noreferrer" title={decree.title} className="link">
        décret du {formatDate(decree.signed_on)}
        <span aria-hidden> ↗</span>
      </a>{' '}
      <span className="whitespace-nowrap">NOR {decree.nor}</span>
    </span>
  )
}
