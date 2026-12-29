/** Rond de portrait, ou silhouette neutre sans photo : les listes gardent le
 * même alignement dans les deux cas. */
export default function PortraitFrame({
  src,
  className,
  imageClassName = '',
}: {
  src: string | null
  className: string
  imageClassName?: string
}) {
  return (
    <span aria-hidden className={`flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-surface-soft ring-1 ring-line ${className}`}>
      {src ? (
        <img src={src} alt="" loading="lazy" decoding="async" className={`size-full object-cover ${imageClassName}`} />
      ) : (
        <svg viewBox="0 0 24 24" fill="currentColor" className="size-3/4 translate-y-[12%] text-ink-faint/50">
          <circle cx="12" cy="8" r="4.5" />
          <path d="M3 22c0-5 4-8.5 9-8.5s9 3.5 9 8.5z" />
        </svg>
      )}
    </span>
  )
}
