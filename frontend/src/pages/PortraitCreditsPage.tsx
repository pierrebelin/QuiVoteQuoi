import { ErrorPanel, Loading, PageHeader } from '../components/ui'
import { useActorPortraitCredits } from '../lib/actorPortraits'

/** Crédits des portraits des députés et des membres du Gouvernement : chaque
 * photo, son auteur, sa licence et son année, dans l'ordre alphabétique. */
export default function PortraitCreditsPage() {
  const { data, isPending, error } = useActorPortraitCredits()
  const credits = data ? Object.entries(data) : []

  return (
    <div className="space-y-7">
      <PageHeader
        title="Crédits des portraits"
        lede="Photos des députés et des membres du Gouvernement, publiées sous licence libre sur Wikimedia Commons."
      />
      <div className="max-w-3xl space-y-3 text-[15px] leading-[1.55] text-ink-soft">
        <p>
          La photo est celle de la fiche Wikidata de la personne ou, si elle est ancienne ou manque, une photo
          plus récente à son nom sur Wikimedia Commons. Toutes sont recadrées sur le visage, réduites à la
          même taille et réencodées ; la version recadrée reste sous la licence de l’original.
        </p>
        <p>
          L’année est celle de la prise de vue, quand la source la publie. Sans photo libre, le site affiche une
          silhouette : cela ne dit rien de la personne.
        </p>
      </div>

      {isPending && <Loading>Chargement des crédits…</Loading>}
      {error && <ErrorPanel error={error} />}
      {data && (
        <ul className="grid gap-x-10 border-t border-line text-[13px] leading-snug text-ink-soft lg:grid-cols-2">
          {credits.map(([uid, c]) => (
            <li key={uid} className="flex items-center gap-3 border-b border-line py-3">
              <img
                src={`/portraits/${uid}.webp`}
                alt=""
                loading="lazy"
                className="size-11 shrink-0 rounded-full object-cover ring-1 ring-line"
              />
              <span className="min-w-0">
                <span className="block text-[15px] font-semibold text-ink">{c.name}</span>
                <a href={c.page} target="_blank" rel="noreferrer" className="link break-words">
                  {c.file}
                </a>
                <span className="block break-words">
                  {c.author} ·{' '}
                  {c.license_url ? (
                    <a href={c.license_url} target="_blank" rel="noreferrer" className="link">
                      {c.license}
                    </a>
                  ) : (
                    c.license
                  )}{' '}
                  · {c.year ?? 'année non publiée'}
                </span>
              </span>
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
