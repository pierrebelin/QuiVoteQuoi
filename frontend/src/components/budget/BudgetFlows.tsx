import { useCallback, useMemo } from 'react'
import { useSearchParams } from 'react-router'
import { useQuery } from '@tanstack/react-query'
import type { BudgetExerciseDto } from '../../types/budget'
import { budgetFlow, validateBook } from '../../lib/budgetFlow'
import type { BudgetBook, Grouping } from '../../lib/budgetFlow'
import { amount, exact } from '../../lib/flowFormat'
import { fetchJson } from '../../lib/fetchJson'
import data2025 from '../../data/budget/2025.json?url'
import data2026 from '../../data/budget/2026.json?url'
import { Icon } from '../icons'
import { FlowNavigator } from './FlowNavigator'
import { FlowNotes } from './FlowNotes'
import './budgetFlows.css'

// Les fichiers sont servis avec le site et versionnés par Vite. Une seule
// année est téléchargée, sans embarquer les classeurs dans le JS des autres pages.
const books: Record<number, string> = { 2025: data2025, 2026: data2026 }
const accounts = {
  BA: 'Budgets annexes',
  CAS: 'Comptes d’affectation spéciale',
  CCF: 'Comptes de concours financiers',
} as const

interface Props {
  exercise: BudgetExerciseDto
  simulated: boolean
  onUnitChange: (simulated: boolean) => void
}

export function BudgetFlows(props: Props) {
  const { exercise } = props
  const url = books[exercise.year]
  const checked = useCallback((book: BudgetBook) => {
    validateBook(book, exercise)
    return book
  }, [exercise])
  const query = useQuery({
    queryKey: ['budget-flows', url],
    queryFn: () => fetchJson<BudgetBook>(url),
    enabled: Boolean(url),
    retry: false,
    staleTime: Infinity,
    select: checked,
  })
  if (!url || query.isError) {
    return (
      <p role="status" className="rounded bg-surface p-5 text-sm text-ink-soft">
        {url ? 'Impossible de vérifier les flux avec les données de cet exercice.' :
          'Les recettes détaillées ne sont pas encore disponibles pour cet exercice.'}
        {' '}Les crédits bruts restent consultables ci-dessous.
        {url && <button className="link ml-2" onClick={() => void query.refetch()}>Réessayer</button>}
      </p>
    )
  }
  if (!query.data) return <p role="status">Chargement des flux…</p>
  return <Explorer {...props} book={query.data} />
}

function Explorer({ book, exercise, simulated, onUnitChange }: Props & { book: BudgetBook }) {
  const [params, setParams] = useSearchParams()
  const code = params.get('compte')
  const scope = code && (['200', 'FDC'].includes(code) || book.accounts.some(a => a.code === code)) ? code : 'BG'
  const axis = params.get('axe')
  const group: Grouping = axis === 'ministere' ? 'ministry' : axis === 'nature' ? 'title' : 'mission'
  const model = useMemo(() => budgetFlow(book, scope, group, simulated), [book, group, scope, simulated])
  const general = scope === 'BG'
  const refund = scope === '200'
  const earmarked = scope === 'FDC'
  const net = model.receipts - model.levies
  const choose = (nextScope: string, nextGroup: Grouping = 'mission') => {
    const next = new URLSearchParams()
    if (nextScope !== 'BG') next.set('compte', nextScope)
    else if (model.simulated) next.set('unite', '1000')
    if (nextGroup !== 'mission') next.set('axe', nextGroup === 'ministry' ? 'ministere' : 'nature')
    setParams(next, { preventScrollReset: true })
  }
  const axes: [Grouping, string][] = [
    ['mission', general ? 'Par mission' : 'Par programme'],
    ['ministry', 'Par ministère'], ['title', 'Par nature'],
  ]

  return (
    <section className="flows" aria-label="Flux financiers">
      <div className="flow-controls">
        <label className="flow-scope">
          <Icon name="gouvernement" className="size-5" />
          <select aria-label="Périmètre du budget" value={scope} onChange={event => choose(event.target.value)}>
            <option value="BG">Budget général</option>
            <option value="200">Remboursements d’impôts d’État</option>
            <option value="FDC">Fonds de concours et attributions de produits</option>
            {Object.entries(accounts).map(([kind, label]) => (
              <optgroup key={kind} label={label}>
                {book.accounts.filter(a => a.kind === kind).map(a => (
                  <option value={a.code} key={a.code}>{a.label}</option>
                ))}
              </optgroup>
            ))}
          </select>
          <Icon name="down" className="size-4" />
        </label>
        {general ? (
          <div className="flow-switch is-unit" role="group" aria-label="Unité">
            <button type="button" aria-pressed={!simulated} onClick={() => onUnitChange(false)}>Montants annuels</button>
            <button type="button" aria-pressed={simulated} onClick={() => onUnitChange(true)}>Pour 1 000 € d’impôts</button>
          </div>
        ) : (
          <button type="button" className="flow-button" onClick={() => choose('BG')}>
            <Icon name="chevron" className="size-4 rotate-180" /> Budget général
          </button>
        )}
      </div>

      {model.simulated && (
        <p className="flow-explanation">
          <strong>Où iraient 1 000 € d’impôts ?</strong> La vue d’ensemble montre la composition des impôts nets
          à gauche et une répartition proportionnelle aux dépenses et transferts à droite.
          Aucun impôt précis n’est relié à un service.
        </p>
      )}
      {!general && (
        <div className="flow-explanation">
          <h2 className="heading-4 text-ink">
            {model.account?.label ?? (refund ? 'Remboursements et dégrèvements d’impôts d’État'
              : 'Fonds de concours et attributions de produits')}
          </h2>
          {refund && 'Programme 200 · Déjà déduit des impôts nets et des dépenses nettes du budget général.'}
          {earmarked && 'Ressources affectées au budget général. L’état F estime leur répartition par mission, sans détail par programme.'}
          {model.account && 'Ce budget est présenté séparément pour éviter de compter deux fois les versements entre budgets.'}
        </div>
      )}

      <FlowNavigator key={scope + group} model={model} year={book.year} lawUrl={exercise.law.legifrance_url}>
        {!refund && !earmarked && (
          <div className="flow-switch" role="group" aria-label="Ventilation des dépenses">
            {axes.map(([key, label]) => (
              <button type="button" key={key} aria-pressed={group === key} onClick={() => choose(scope, key)}>
                {label}
              </button>
            ))}
          </div>
        )}
      </FlowNavigator>

      {model.simulated ? (
        <p className="flow-explanation">
          <strong>Le financement réel est plus large.</strong> Pour 1 000 € d’impôts nets prévus,
          le budget compte aussi {amountForTax(model.receipts - book.taxTotal, book.taxTotal)} de recettes non fiscales
          et {amountForTax(model.gap, book.taxTotal)} de déficit à financer. Ces compléments ne sont pas
          répartis une seconde fois dans la simulation.
        </p>
      ) : !refund && !earmarked && (
        <dl className="flow-balance">
          <div>
            <dt>{general ? 'Recettes après prélèvements' : 'Recettes prévues'}</dt>
            <dd title={exact(net)}>{amount(net)}</dd>
          </div>
          <div>
            <dt>{general ? 'Dépenses nettes' : 'Crédits de paiement'}</dt>
            <dd title={exact(model.spending)}>{amount(model.spending)}</dd>
          </div>
          <div>
            <dt>{model.gap > 0 ? 'Déficit à financer' : model.gap < 0 ? 'Excédent' : 'Solde'}</dt>
            <dd title={exact(Math.abs(model.gap))}>{amount(Math.abs(model.gap))}</dd>
          </div>
        </dl>
      )}
      <FlowNotes book={book} exercise={exercise} model={model} url={books[book.year]} />
    </section>
  )
}

function amountForTax(value: number, taxes: number) {
  return (value * 1000 / taxes).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + ' €'
}
