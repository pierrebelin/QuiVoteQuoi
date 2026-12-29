import { useEffect, useMemo, useRef, useState } from 'react'
import type { ReactNode } from 'react'
import { useSearchParams } from 'react-router'
import { Icon } from '../icons'
import type { Diagram, FlowModel, FlowNode } from '../../lib/budgetFlow'
import { sum } from '../../lib/budgetFlow'
import { description, display, exact, share } from '../../lib/flowFormat'
import { findNodes, follow, pathFor } from '../../lib/flowNavigation'
import { BudgetSankey } from './BudgetSankey'

interface Props {
  model: FlowModel
  year: number
  lawUrl: string
  children: ReactNode
}

function percentage(node: FlowNode, bank: FlowNode[]) {
  return node.unpriced ? '—' : share(node.euros, sum(bank))
}

function Rows({ bank, onPick, partial }: {
  partial?: boolean
  bank: Diagram['left']
  onPick: (node: FlowNode) => void
}) {
  return (
    <section className="flow-rows">
      {!partial && <h3>{bank.title} <span>{bank.items.length}</span></h3>}
      <ul>
        {bank.items.map((node, i) => (
          <li key={i}>
            <button type="button" className="flow-row" onClick={() => onPick(node)}>
              <span><small>{node.ref}</small>{node.label}</span>
              <span>
                <strong>{display(node, true)}</strong>
                <small>{percentage(node, bank.items)}</small>
              </span>
              <Icon name={node.kind === 'total' || node.children?.length ? 'chevron' : 'info'}
                className={'size-4 ' + (node.kind === 'total' ? 'rotate-180' : '')} />
            </button>
          </li>
        ))}
      </ul>
    </section>
  )
}

function Results({ model, search, onSelect }: {
  model: FlowModel
  search: string
  onSelect: (nodes: FlowNode[]) => void
}) {
  const hits = useMemo(() => findNodes(model, search), [model, search])
  const [limit, setLimit] = useState(40)
  return (
    <div className="flow-rows">
      <h3 role="status">{hits.length === 0 ? 'Aucun poste trouvé dans ce périmètre' :
        hits.length === 1 ? '1 résultat' : hits.length + ' résultats'}</h3>
      <ul>
        {hits.slice(0, limit).map(({ node, parents }, i) => (
          <li key={i}>
            <button type="button" className="flow-row" onClick={() => onSelect([...parents, node])}>
              <span>
                <small>{[...parents.map(p => p.short ?? p.label), node.ref].join(' › ')}</small>
                {node.label}
              </span>
              <strong>{display(node, true)}</strong>
              <Icon name={node.children?.length ? 'chevron' : 'info'} className="size-4" />
            </button>
          </li>
        ))}
      </ul>
      {limit < hits.length && (
        <button type="button" className="flow-button" onClick={() => setLimit(limit + 40)}>Voir la suite</button>
      )}
    </div>
  )
}

function Modal({ heading, title, children, close }: {
  heading: string
  title: string
  children: ReactNode
  close: () => void
}) {
  const ref = useRef<HTMLDialogElement>(null)
  function dismiss() {
    // Fermer avant le démontage pour rendre le focus au bouton appelant.
    ref.current?.close()
    close()
  }
  useEffect(() => {
    const element = ref.current!
    element.showModal()
    return () => element.close()
  }, [])
  return (
    <dialog ref={ref} className="flow-detail" aria-labelledby="flow-detail-title"
      onCancel={event => { event.preventDefault(); dismiss() }}
      onClick={event => { if (event.target === event.currentTarget) dismiss() }}>
      <div>
        <div className="flow-actions">
          <span>{heading}</span>
          <button type="button" aria-label="Fermer" className="flow-button" onClick={dismiss}>
            <Icon name="close" />
          </button>
        </div>
        <h2 className="heading-3" id="flow-detail-title">{title}</h2>
        {children}
      </div>
    </dialog>
  )
}

function Detail({ node, trail, diagram, year, lawUrl, close }: {
  node: FlowNode
  trail: FlowNode[]
  diagram: Diagram
  year: number
  lawUrl: string
  close: () => void
}) {
  const bank = diagram.left.items.includes(node) ? diagram.left : diagram.right
  return (
    <Modal title={node.label} heading={node.ref ?? bank.title} close={close}>
      {trail.length > 0 && <p>{trail.map(n => n.short ?? n.label).join(' › ')}</p>}
      <strong>{display(node, true)}</strong>
      {node.cents !== undefined && !node.unpriced && <p>Pour 1 000 € d’impôts · {exact(node.euros)} sur l’année</p>}
      {node.unpriced ? <p>La loi ne chiffre pas cette ligne. Aucun montant ne lui a été attribué.</p>
        : sum(bank.items) > 0 && <p>{percentage(node, bank.items)} de la colonne « {bank.title} »</p>}
      {node.note && <p>{node.note}</p>}
      <a className="link" href={lawUrl} target="_blank" rel="noreferrer">Loi de finances pour {year}</a>
    </Modal>
  )
}

export function FlowNavigator({ model, year, lawUrl, children }: Props) {
  const [params, setParams] = useSearchParams()
  const path = params.get('poste') ?? ''
  const { diagram, trail, leaf } = useMemo(() => follow(model, path), [model, path])
  const current = trail.at(-1)
  const unavailable = path !== pathFor(leaf ? [...trail, leaf] : trail)
  const [table, setTable] = useState(false)
  const [other, setOther] = useState<FlowNode>()
  const [search, setSearch] = useState('')
  const [searching, setSearching] = useState(false)
  const panel = useRef<HTMLDivElement>(null)
  const input = useRef<HTMLInputElement>(null)
  const resetSearch = () => {
    setSearch('')
    setSearching(false)
  }
  function focusPanel() {
    requestAnimationFrame(() => {
      const el = panel.current
      el?.focus({ preventScroll: true })
      if (el && el.getBoundingClientRect().top < 68) el.scrollIntoView({ block: 'start' })
    })
  }
  function navigate(nodes: FlowNode[], replace = false) {
    const next = new URLSearchParams(params)
    if (nodes.length) next.set('poste', pathFor(nodes))
    else next.delete('poste')
    setParams(next, { replace, preventScrollReset: true })
    resetSearch()
    setOther(undefined)
    if (!replace && (!nodes.length || nodes.at(-1)?.children?.length)) focusPanel()
  }
  function pick(node: FlowNode, category?: FlowNode) {
    if (node.kind === 'more' || category?.kind === 'more') {
      setOther(node.kind === 'more' ? node : category)
    } else if (node.kind === 'total') {
      navigate(trail.slice(0, -1))
    } else if (category) {
      // Un ruban croisé ouvre la seule intersection choisie.
      navigate(node.children?.length ? [...trail, node, category] : [...trail, category])
    } else {
      navigate([...trail, node])
    }
  }
  const query = search.trim()
  const root = !current
  return (
    <div className="flow-card" tabIndex={-1} ref={panel} role="region" aria-label="Exploration des flux">
      <div className="flow-toolbar">
        {children}
        <div className="flow-tools">
          <button type="button" className="flow-button" aria-expanded={searching} onClick={() => {
            if (searching) resetSearch()
            else {
              setSearching(true)
              requestAnimationFrame(() => input.current?.focus())
            }
          }}>
            <Icon name="search" className="size-4" /> Rechercher
          </button>
          <button type="button" className="flow-button" onClick={() => { resetSearch(); setTable(!table) }}>
            <Icon name={table ? 'votes' : 'list'} className="size-4" /> {table ? 'Graphique' : 'Tableau'}
          </button>
        </div>
      </div>
      {searching && (
        <div className="flow-search">
          <input type="search" ref={input} placeholder="Nom ou code, par exemple TVA, justice, 140…"
            aria-label="Rechercher dans ce périmètre" value={search} onChange={event => setSearch(event.target.value)}
            onKeyDown={event => { if (event.key === 'Escape') resetSearch() }} />
          <button type="button" onClick={resetSearch} className="flow-button" aria-label="Fermer la recherche">
            <Icon name="close" />
          </button>
        </div>
      )}
      {!query && unavailable && (
        <p role="status" className="flow-explanation mt-3">
          Ce poste n’est pas disponible dans cette vue. Le niveau le plus proche est affiché.
          {' '}<button type="button" className="link" onClick={() => navigate([])}>Vue d’ensemble</button>
        </p>
      )}
      {!query && (
        <div className="flow-path">
          <nav aria-label="Chemin dans le budget">
            <ol>
              <li>
                {root ? <span aria-current="step">Vue d’ensemble</span>
                  : <button type="button" onClick={() => navigate([])}>Vue d’ensemble</button>}
              </li>
              {trail.map((node, index) => (
                <li key={index}>
                  <Icon name="chevron" className="size-3" />
                  {node === current ? <span aria-current="step">{node.short ?? node.label}</span>
                    : <button type="button" onClick={() => navigate(trail.slice(0, index + 1))}>
                      {node.short ?? node.label}
                    </button>}
                </li>
              ))}
            </ol>
          </nav>
          {!root && (
            <button type="button" className="flow-button" onClick={() => navigate([])}>
              <Icon name="close" className="size-4" /> Réinitialiser
            </button>
          )}
        </div>
      )}
      {!query && current && (
        <div className="flow-focus">
          <div className="flow-focus-title">
            <button type="button" className="flow-button" aria-label="Niveau précédent"
              onClick={() => navigate(trail.slice(0, -1))}><Icon name="chevron" className="size-5 rotate-180" /></button>
            <div>
              <small>{current.ref}</small>
              <h2 className="heading-4" aria-live="polite">{current.label}</h2>
            </div>
            <strong title={description(current)}>{display(current, true)}</strong>
          </div>
          {current.note && <p>{current.note}</p>}
          {current.cents !== undefined && <p>Montant annuel · {exact(current.euros)}</p>}
          {current.children && current.euros !== sum(current.children) && (
            <p>Écart de 1 € entre le total et les lignes publiés dans l’état A.</p>
          )}
        </div>
      )}
      {query ? <Results key={query} model={model} search={query} onSelect={nodes => {
        setTable(false)
        navigate(nodes)
      }} /> : table ? (
        <div className="flow-tables">
          <Rows bank={diagram.left} onPick={pick} />
          <Rows bank={diagram.right} onPick={pick} />
        </div>
      ) : (
        <BudgetSankey key={pathFor(trail) + model.simulated} diagram={diagram}
          pooled={root && !diagram.links} onPick={pick} />
      )}
      {other?.children && (
        <Modal title={other.label} heading={display(other, true)} close={() => setOther(undefined)}>
          <p>Les pourcentages indiquent la part de chaque poste dans ce groupe.</p>
          <Rows partial bank={{ title: other.label, items: other.children }} onPick={pick} />
        </Modal>
      )}
      {leaf && <Detail node={leaf} trail={trail} diagram={diagram} year={year}
        lawUrl={lawUrl} close={() => navigate(trail, true)} />}
    </div>
  )
}
