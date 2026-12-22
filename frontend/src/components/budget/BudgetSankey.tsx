import { useId, useMemo, useRef, useState } from 'react'
import type { PointerEvent } from 'react'
import { Icon } from '../icons'
import { useMediaQuery } from '../../lib/useMediaQuery'
import type { Diagram, FlowNode } from '../../lib/budgetFlow'
import { sum } from '../../lib/budgetFlow'
import { compactBank, crossPaths, layout, poolPaths } from '../../lib/flowLayout'
import type { Slot } from '../../lib/flowLayout'
import { amount, description, display, exact, share } from '../../lib/flowFormat'

interface Props {
  diagram: Diagram
  pooled: boolean
  onPick: (node: FlowNode, category?: FlowNode) => void
}

type Highlight = { left?: FlowNode; right?: FlowNode; euros?: number; cents?: number }

function color(slot: Slot, left: boolean) {
  if (slot.node.kind === 'more') return 'var(--flow-rest)'
  if (slot.node.kind === 'balance') return 'var(--flow-balance)'
  if (slot.node.kind === 'total') return 'var(--flow-total)'
  return 'var(--flow-' + (left ? 'in' : 'out') + (slot.index + 1) + ')'
}

function Hub({ diagram }: { diagram: Diagram }) {
  const simulated = diagram.left.items[0]?.cents !== undefined
  return (
    <div className="flow-hub">
      <Icon name="gouvernement" className="size-8" strokeWidth={1.5} />
      <span>À répartir</span>
      <strong>{simulated ? exact(1000) : amount(diagram.total)}</strong>
      <span>{simulated ? 'd’impôts nets' : 'sur l’année'}</span>
    </div>
  )
}

function Reading({ active, diagram }: { active: Highlight; diagram: Diagram }) {
  const { left, right, euros, cents } = active
  const node = left ?? right
  if (left && right && euros !== undefined) {
    return (
      <span>{left.label} → {right.label} · <strong>{display({ euros, cents }, true)}</strong>
        {cents !== undefined && ' · ' + exact(euros) + ' sur l’année'} · {share(euros, left.euros)} du poste de départ
      </span>
    )
  }
  if (node) {
    const total = sum((left ? diagram.left : diagram.right).items)
    return <span>{description(node)}{total > 0 && !node.unpriced && ' · ' + share(node.euros, total)}</span>
  }
  if (diagram.total === 0) {
    return <span>Aucun crédit de paiement sur ce compte. Les lignes restent consultables, sans ruban.</span>
  }
  if (diagram.levies && diagram.left.items[0]?.cents === undefined) {
    return (
      <span>
        <strong>{amount(diagram.total - diagram.levies)}</strong> de dépenses nettes
        et <strong>{amount(diagram.levies)}</strong> reversés aux collectivités et à l’Union européenne.
        Cliquez sur un poste pour le détailler.
      </span>
    )
  }
  return <span>Sélectionnez un poste ou un ruban pour l’explorer. Plus le ruban est large, plus le montant est élevé.</span>
}

/** Deux éventails indépendants pour le budget commun. Après sélection, les
 * croisements entre destinations et catégories viennent du classeur de crédits. */
export function BudgetSankey({ diagram, pooled, onPick }: Props) {
  const narrow = useMediaQuery('(max-width: 760px)')
  const [active, setActive] = useState<Highlight>({})
  const id = useId()
  const tooltip = useRef<HTMLDivElement>(null)
  function point(event: PointerEvent<HTMLDivElement>) {
    const tip = tooltip.current
    if (!tip || event.pointerType !== 'mouse') return
    const { clientX: x, clientY: y } = event
    const right = x > window.innerWidth / 2
    const above = y > window.innerHeight / 2
    tip.style.left = (right ? x - 14 : x + 14) + 'px'
    tip.style.top = (above ? y - 14 : y + 14) + 'px'
    tip.style.transform = 'translate(' + (right ? '-100%' : '0') + ', ' + (above ? '-100%' : '0') + ')'
  }
  const { sources, uses, scale, height } = useMemo(() => layout(
    compactBank(diagram.left.items), compactBank(diagram.right.items), narrow,
  ), [diagram, narrow])
  const paths = useMemo(() => diagram.links ? crossPaths(sources, uses, diagram.links, scale) : [],
    [diagram.links, sources, uses, scale])
  const half = !pooled ? 0 : narrow ? 24 : 155
  const pathBank = (bank: Slot[], left: boolean) => {
    const selected = left ? active.left : active.right
    return poolPaths(bank, height, scale, left, half).map(({ slot, path }) => (
      <path key={slot.index} d={path} fill={color(slot, left)}
        opacity={selected ? selected === slot.node ? 0.96 : 0.13 : 0.67}
        onMouseEnter={() => setActive(left ? { left: slot.node } : { right: slot.node })}
        onMouseLeave={() => setActive({})} onClick={() => onPick(slot.node)}
      />
    ))
  }
  const bank = (slots: Slot[], left: boolean) => (
    <div className={'flow-bank ' + (left ? 'is-left' : 'is-right')}>
      {slots.map(slot => {
        const { node, index } = slot
        const mark = () => setActive(left ? { left: node } : { right: node })
        const selected = node === active.left || node === active.right
        const hint = node.kind === 'more' ? 'Voir les autres postes' :
          node.kind === 'total' ? 'Revenir au niveau précédent' : node.children?.length ? 'Explorer' : 'Détail'
        return (
          <button type="button" className="flow-target" key={index}
            style={{ top: slot.y, height: slot.height - 2 }}
            onFocus={mark} onBlur={() => setActive({})} onMouseEnter={mark}
            onClick={() => onPick(node)} data-active={selected || undefined}
            onMouseLeave={() => setActive({})} aria-label={hint + ' · ' + description(node)}>
            <span className="flow-cap" style={{ backgroundColor: color(slot, left), height: slot.size }} />
            <span className="flow-label">
              <span>{node.short ?? node.label}</span>
              <strong>{display(node)}</strong>
            </span>
            <Icon name={node.kind === 'more' ? 'list' : node.kind === 'total' || node.children?.length ? 'chevron' : 'info'}
              className={'size-4 ' + (node.kind === 'total' ? 'rotate-180' : '')} />
          </button>
        )
      })}
    </div>
  )

  return (
    <div onMouseLeave={() => setActive({})}>
      <div className="flow-headings">
        <h3>{diagram.left.title}</h3>
        {pooled && narrow && <strong>{diagram.left.items[0]?.cents === undefined ? amount(diagram.total) : exact(1000)}</strong>}
        <h3>{diagram.right.title}</h3>
      </div>
      <div className="flow-canvas" style={{ height }} onPointerMove={point}>
        {bank(sources, true)}
        <div className="flow-streams">
          <svg width="100%" height={height} viewBox={'0 0 1000 ' + height}
            preserveAspectRatio="none" aria-hidden="true" focusable="false">
            {diagram.links ? paths.map(({ from, to, euros, cents, path }) => {
              const lit = (!active.left || active.left === from.node) && (!active.right || active.right === to.node)
              const key = id + '-' + from.index + '-' + to.index
              return (
                <g key={key}>
                  <linearGradient id={key}>
                    <stop stopColor={color(from, true)} />
                    <stop offset="1" stopColor={color(to, false)} />
                  </linearGradient>
                  <path d={path} fill={'url(#' + key + ')'} opacity={lit ? 0.76 : 0.09}
                    onMouseEnter={() => setActive({ left: from.node, right: to.node, euros, cents })}
                    onMouseLeave={() => setActive({})} onClick={() => onPick(from.node, to.node)} />
                </g>
              )
            }) : (
              <>
                {pathBank(sources, true)}
                {pathBank(uses, false)}
              </>
            )}
          </svg>
          {pooled && <div className="flow-bridge" style={{ height: scale, width: half / 5 + '%' }}>
            {!narrow && <Hub diagram={diagram} />}
          </div>}
        </div>
        {bank(uses, false)}
        {!narrow && (
          <div className="flow-tooltip" ref={tooltip} aria-hidden="true">
            {(active.left || active.right) && <Reading active={active} diagram={diagram} />}
          </div>
        )}
      </div>
      <div className="flow-reading">
        <Icon name="info" className="mt-0.5 size-4" />
        <Reading active={active} diagram={diagram} />
      </div>
    </div>
  )
}
