import type { ReactNode } from 'react'
import { Icon } from '../icons'
import { FOCUS } from '../SheetControls'

/** Pastille du groupe ; anneau seul quand aucune couleur n'est connue. */
export function Dot({ color, size = 10 }: { color: string | null | undefined; size?: number }) {
  return (
    <span
      aria-hidden
      className="inline-block shrink-0 rounded-full ring-1 ring-inset ring-chip-edge"
      style={{ width: size, height: size, backgroundColor: color ?? 'transparent' }}
    />
  )
}

/** Mandat : disque plein en cours, cercle vide terminé. La couleur ne porte rien. */
export function MandateDot({ ongoing }: { ongoing: boolean }) {
  return (
    <span
      aria-hidden
      className={`inline-block size-2 shrink-0 rounded-full ${
        ongoing ? 'bg-ink' : 'border-[1.5px] border-ink-soft'
      }`}
    />
  )
}

/** Lien sortant vers l'Assemblée, souligné, flèche oblique. */
export function OutLink({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a href={href} target="_blank" rel="noreferrer" className="link font-semibold">
      {children}
      <span aria-hidden> ↗</span>
    </a>
  )
}

export function Pager({
  page,
  pageSize,
  count,
  total,
  onChange,
}: {
  page: number
  pageSize: number
  count: number
  total: number
  onChange: (page: number) => void
}) {
  if (total <= pageSize) return null
  const first = (page - 1) * pageSize + 1
  const last = first + count - 1
  const button = `inline-flex min-h-11 items-center gap-1.5 whitespace-nowrap rounded-[14px] bg-surface px-3.5 text-sm font-semibold text-ink transition-colors hover:bg-surface-soft disabled:cursor-not-allowed disabled:text-ink-faint disabled:opacity-60 ${FOCUS}`
  return (
    <div className="mt-6 flex items-center justify-between gap-2 md:justify-center md:gap-6">
      <button type="button" className={button} onClick={() => onChange(page - 1)} disabled={page <= 1}>
        ← Précédents
      </button>
      <span className="text-center text-xs text-ink-faint">
        {first.toLocaleString('fr-FR')} à {last.toLocaleString('fr-FR')} sur {total.toLocaleString('fr-FR')}
      </span>
      <button type="button" className={button} onClick={() => onChange(page + 1)} disabled={last >= total}>
        Suivants →
      </button>
    </div>
  )
}

/** Liste déroulante native, habillée comme les champs du site. */
export function SelectBox({
  label,
  value,
  onChange,
  options,
  inline = false,
}: {
  label: string
  value: string
  onChange: (value: string) => void
  options: (readonly [string, string])[]
  /** Libellé à gauche du champ plutôt qu'au-dessus. */
  inline?: boolean
}) {
  return (
    <label className={`flex min-w-0 ${inline ? 'items-center gap-3' : 'flex-col gap-1.5'}`}>
      <span className="shrink-0 text-[13px] font-semibold text-ink-faint">{label}</span>
      <span className="relative flex min-w-0 flex-1 items-center">
        <select
          value={value}
          onChange={(event) => onChange(event.target.value)}
          className={`min-h-12 w-full min-w-0 appearance-none truncate rounded-2xl bg-surface pr-10 pl-3.5 text-[15px] font-semibold text-ink ${FOCUS}`}
        >
          {options.map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </select>
        <Icon name="down" className="pointer-events-none absolute right-3.5 size-4 text-ink-soft" />
      </span>
    </label>
  )
}
