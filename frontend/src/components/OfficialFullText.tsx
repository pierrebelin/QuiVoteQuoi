import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { fetchJson } from '../lib/fetchJson'
import type { OfficialFullTextDto } from '../types/finalVotes'
import { formatDate } from '../types/scrutins'

/**
 * Lecture intégrale de la version liée à un vote (plan « Entrée par thèmes »,
 * §3.4) : fermée par défaut, chargée seulement à l'ouverture. Le HTML arrive
 * nettoyé par le serveur ; le texte est celui de la copie figée, dont la
 * version, la source, la date et l'empreinte restent affichées au-dessus.
 */
export function OfficialFullText({ scrutinUid }: { scrutinUid: string }) {
  const [open, setOpen] = useState(false)
  const { data, isPending, isError } = useQuery({
    queryKey: ['votes-finaux', scrutinUid, 'texte'],
    queryFn: () =>
      fetchJson<OfficialFullTextDto>(
        `/api/votes-finaux/${encodeURIComponent(scrutinUid)}/texte`,
        15_000,
      ),
    enabled: open,
    staleTime: Infinity,
  })

  return (
    <details
      className="mt-2 rounded-md border border-line"
      onToggle={(event) => setOpen(event.currentTarget.open)}
    >
      <summary className="cursor-pointer select-none px-3 py-2 text-xs font-medium text-accent">
        Lire le texte intégral
      </summary>
      <div className="border-t border-line px-3 py-2">
        {!open ? null : isPending ? (
          <p className="text-xs text-ink-faint">Chargement du texte…</p>
        ) : isError || !data ? (
          <p className="text-xs text-ink-faint">
            Le texte intégral n’est pas disponible pour le moment. La version
            officielle reste consultable par le lien ci-dessus.
          </p>
        ) : (
          <>
            <p className="text-xs text-ink-faint">
              {data.version.version_label} · copie figée le{' '}
              {formatDate(data.captured_at.slice(0, 10))} depuis{' '}
              <a
                href={data.content_url}
                target="_blank"
                rel="noreferrer"
                className="text-accent underline"
              >
                le document publié par {data.version.source_producer}
              </a>{' '}
              · licence : {data.version.source_license}
            </p>
            <p className="mt-0.5 break-all text-[11px] text-ink-faint">
              Empreinte du document : {data.content_fingerprint}
            </p>
            <div
              className="official-text mt-2 max-h-[70vh] overflow-y-auto rounded bg-surface-soft px-3 py-2"
              // HTML nettoyé côté serveur par liste blanche
              // (src/api/official_text_html.rs) : ni script, ni lien, ni
              // ressource distante.
              dangerouslySetInnerHTML={{ __html: data.html }}
            />
          </>
        )}
      </div>
    </details>
  )
}
