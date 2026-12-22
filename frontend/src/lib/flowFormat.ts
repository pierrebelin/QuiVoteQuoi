import type { FlowNode } from './budgetFlow'

const integer = new Intl.NumberFormat('fr-FR')
const pair = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 })
const compact = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 })

export function exact(euros: number) {
  return integer.format(euros) + ' €'
}

export function amount(euros: number) {
  if (Math.abs(euros) >= 1e9) return compact.format(euros / 1e9) + ' Md€'
  if (Math.abs(euros) >= 1e6) return compact.format(euros / 1e6) + ' M€'
  if (Math.abs(euros) >= 10000) return compact.format(euros / 1000) + ' k€'
  return exact(euros)
}

export function share(part: number, total: number) {
  if (total <= 0) return '—'
  const percent = 100 * Math.abs(part) / total
  return (percent > 0 && percent < 0.01 ? '< 0,01' : compact.format(percent)) + ' %'
}

export function display(node: Pick<FlowNode, 'euros' | 'cents' | 'unpriced'>, precise = false) {
  if (node.unpriced) return 'Non chiffré'
  if (node.cents === undefined) return precise ? exact(node.euros) : amount(node.euros)
  if (node.cents === 0 && node.euros !== 0) return '< 0,01 €'
  return pair.format(node.cents / 100) + ' €'
}

export function description(node: FlowNode) {
  return [node.ref, node.label, display(node, true), !node.unpriced && node.cents !== undefined && exact(node.euros)]
    .filter(Boolean).join(' · ')
}
