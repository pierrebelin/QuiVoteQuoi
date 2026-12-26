import { formatLongDate } from '../../lib/budgetFormat'
import { sectionRow, splitWithheld, withUnit } from '../../lib/declarations'
import type { Declaration, DeclarationEntry, DeclarationSectionData } from '../../types/declarations'
import { OutLink } from '../deputies/shared'
import { Icon } from '../icons'
import { FOCUS } from '../SheetControls'

/** Une rubrique, fermée à l'ouverture, avec le rappel de sa source (RM-08). */
export default function DeclarationSection({
  section,
  declaration,
}: {
  section: DeclarationSectionData
  declaration: Declaration
}) {
  const { label, mark, openable } = sectionRow(section)
  return (
    <li className="border-b border-line py-3.5">
      {openable ? (
        <details className="group">
          <summary className={`flex cursor-pointer list-none items-center justify-between gap-4 ${FOCUS}`}>
            <span className="font-semibold text-ink">{label}</span>
            <Icon name="down" className="size-4 text-accent transition-transform group-open:rotate-180" />
          </summary>
          <Notice text={section.notice} />
          <ul className="mt-2">
            {section.entries.map((entry, index) => (
              <Entry key={index} entry={entry} />
            ))}
          </ul>
        </details>
      ) : (
        <>
          <p className="flex flex-wrap items-baseline justify-between gap-x-4">
            <span className="font-semibold text-ink">{label}</span>
            <span className="text-[14px] text-ink-soft">{mark}</span>
          </p>
          <Notice text={section.notice} />
        </>
      )}
      <p className="mt-1 text-xs text-ink-faint">
        {declaration.deposited_on
          ? `Déclaré à la HATVP le ${formatLongDate(declaration.deposited_on)}`
          : 'Déclaré à la HATVP, date de dépôt non publiée'}
        {' · '}
        <OutLink href={declaration.source_url}>Voir la déclaration</OutLink>
      </p>
    </li>
  )
}

function Notice({ text }: { text: string | null }) {
  return text ? <p className="mt-2 text-[13px] text-ink-soft">{text}</p> : null
}

/** Texte de la personne, sans correction ; seules les occultations sont nommées (RM-09). */
function AsDeclared({ text }: { text: string }) {
  return (
    <span className="whitespace-pre-line">
      {splitWithheld(text).map((part, index) =>
        part.withheld ? (
          <em key={index} className="text-ink-faint">
            {part.text}
          </em>
        ) : (
          part.text
        ),
      )}
    </span>
  )
}

function Entry({ entry }: { entry: DeclarationEntry }) {
  const { remuneration, holding } = entry
  const facts: [string, string | null | undefined][] = [
    ['Début', entry.start],
    ['Fin', entry.end],
    ['Évaluation', holding?.valuation && withUnit(holding.valuation, '€')],
    ['Revenus', holding?.income && withUnit(holding.income, '€')],
    ['Part du capital détenue', holding?.capital_share && withUnit(holding.capital_share, '%')],
    ['Nombre de parts', holding?.shares],
    ['Activité de conseil', holding?.consulting],
    ['Organisme conseillé', holding?.consulting_body],
    ['Rémunération', remuneration?.basis],
    ...(remuneration?.years.map(({ year, amount }): [string, string] => [year, withUnit(amount, '€')]) ?? []),
  ]
  return (
    <li className="border-t border-line py-3 text-[15px] first:border-t-0">
      {entry.title && (
        <p className="font-semibold text-ink">
          <AsDeclared text={entry.title} />
        </p>
      )}
      {entry.detail && (
        <p className="text-ink-soft">
          <AsDeclared text={entry.detail} />
        </p>
      )}
      <dl className="text-[14px] text-ink-soft">
        {facts.map(
          ([term, value], index) =>
            value && (
              <div key={index} className="flex gap-x-1.5">
                <dt className="shrink-0 text-ink-faint">{term} :</dt>
                <dd>
                  <AsDeclared text={value} />
                </dd>
              </div>
            ),
        )}
      </dl>
      {entry.kept && <p className="text-[14px] text-ink-soft">Conservée pendant le mandat</p>}
      {entry.comment && (
        <p className="text-[14px] text-ink-soft">
          <AsDeclared text={entry.comment} />
        </p>
      )}
    </li>
  )
}
