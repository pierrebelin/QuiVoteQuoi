import type { FlowNode, Ribbon } from './budgetFlow.ts'
import { sum, sumCents } from './budgetFlow.ts'

/** Le dernier nœud donne accès au tableau entier. Garder les soldes et les
 * prélèvements visibles même s'ils ne font pas partie des plus gros postes. */
export function compactBank(items: FlowNode[], max = 8): FlowNode[] {
  if (items.length <= max) return items
  const fixed = items.filter(n => n.kind === 'balance' || (n.kind === 'transfer' && n.short))
  const visible = new Set([...fixed, ...items.filter(n => !fixed.includes(n)).slice(0, max - fixed.length - 1)])
  const tail = items.filter(n => !visible.has(n))
  return [...items.filter(n => visible.has(n)), {
    label: tail.length + ' autres postes', kind: 'more', euros: sum(tail), cents: sumCents(tail),
    unpriced: tail.every(n => n.unpriced), children: tail,
  }]
}

export interface Slot {
  node: FlowNode
  index: number
  y: number
  size: number
  height: number
}

/** Les libellés gardent une cible tactile, même à zéro. Seule la hauteur
 * du ruban représente un montant. Un zéro n'a donc jamais de ruban. */
export function layout(left: FlowNode[], right: FlowNode[], narrow: boolean) {
  const scale = narrow ? 144 : 202
  const row = narrow ? 72 : 64
  function slots(nodes: FlowNode[]) {
    const total = sum(nodes)
    return nodes.map((node, index) => {
      const size = total ? node.euros * scale / total : 0
      return { node, index, size, height: Math.max(row, size + 8), y: 0 }
    })
  }
  function length(slots: Slot[]) {
    return slots.reduce((n, slot) => n + slot.height, 0)
  }
  const sources = slots(left)
  const uses = slots(right)
  const height = Math.max(length(sources), length(uses), scale + 70)
  for (const bank of [sources, uses]) {
    const slack = (height - length(bank)) / Math.max(bank.length, 1)
    let top = 0
    for (const slot of bank) {
      slot.y = top + (slot.height + slack) / 2
      top += slot.height + slack
    }
  }
  return { sources, uses, scale, height }
}

// Les coordonnées horizontales sont relatives à la largeur du dessin (0 à 1000).
function curve(x1: number, x2: number, y1: number, y2: number, width: number) {
  const mid = (x1 + x2) / 2
  return 'M' + x1 + ',' + y1 + ' C' + mid + ',' + y1 + ' ' + mid + ',' + y2 + ' ' + x2 + ',' + y2 +
    ' v' + width + ' C' + mid + ',' + (y2 + width) + ' ' + mid + ',' + (y1 + width) + ' ' + x1 + ',' + (y1 + width) + ' Z'
}

export function poolPaths(bank: Slot[], height: number, scale: number, left: boolean, half: number) {
  let offset = (height - scale) / 2
  return bank.map(slot => {
    const edge = slot.y - slot.size / 2
    const path = left ? curve(0, 500 - half, edge, offset, slot.size)
      : curve(500 + half, 1000, offset, edge, slot.size)
    offset += slot.size
    return { slot, path }
  }).filter(({ slot }) => slot.size > 0)
}

/** Recomposer les intersections avant de tracer, y compris les groupes
 * « autres ». L'ordre des deux boucles évite les croisements superflus. */
export function crossPaths(left: Slot[], right: Slot[], links: Ribbon[], scale: number) {
  const total = sum(links)
  const paths = []
  if (total <= 0) return []
  const contains = (slot: Slot, node: FlowNode) => slot.node === node ||
    (slot.node.kind === 'more' && slot.node.children?.includes(node))
  const offsets = right.map(slot => slot.y - slot.size / 2)
  for (const from of left) {
    let start = from.y - from.size / 2
    for (const to of right) {
      const intersections = links.filter(l => contains(from, l.from) && contains(to, l.to))
      const euros = sum(intersections)
      if (!euros) continue
      const size = euros * scale / total
      const path = curve(0, 1000, start, offsets[to.index], size)
      paths.push({ from, to, euros, cents: sumCents(intersections), path })
      start += size
      offsets[to.index] += size
    }
  }
  return paths
}
