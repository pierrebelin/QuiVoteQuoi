import type { Diagram, FlowNode } from './budgetFlow.ts'
import { breakdown } from './budgetFlow.ts'

function plain(label: string) {
  return label.toLowerCase().normalize('NFD').replace(/\p{Diacritic}/gu, '')
    .replace(/[^a-z0-9]+/g, ' ').trim()
}

// Clés sémantiques pour les liens partagés. Ni les montants ni le rang d'un
// poste dans le classement ne doivent déterminer son identité.
function key(node: FlowNode) {
  const name = node.ref && /\d/.test(node.ref) ? node.ref : [node.ref, node.label].join(' ')
  return plain(name).replaceAll(' ', '-')
}

export function pathFor(nodes: FlowNode[]) {
  return nodes.map(key).join('/')
}

export function follow(root: Diagram, path: string) {
  const trail: FlowNode[] = []
  let diagram = root
  let leaf: FlowNode | undefined
  for (const part of path.split('/').filter(Boolean)) {
    const found = [...diagram.left.items, ...diagram.right.items]
      .find(node => node.kind !== 'total' && key(node) === part)
    if (!found) break
    if (!found.children?.length) {
      leaf = found
      break
    }
    trail.push(found)
    diagram = breakdown(found)
  }
  return { trail, diagram, leaf }
}

export interface Hit {
  node: FlowNode
  parents: FlowNode[]
}

// Parcours de la hiérarchie intégrale, y compris les groupes repliés.
// Les ventilations croisées sont d'autres lectures des mêmes crédits.
export function findNodes(root: Diagram, query: string) {
  const term = plain(query)
  const words = term.split(' ').filter(Boolean)
  const hits: (Hit & { rank: number })[] = []
  function scan(nodes: FlowNode[], parents: FlowNode[]) {
    for (const node of nodes) {
      const label = plain([node.ref, node.label, node.short].join(' '))
      if (words.every(word => label.includes(word))) {
        // « sous-action » doit retrouver la référence avant une action dont le
        // nom contient fortuitement « sous ».
        const rank = plain(node.ref ?? '').startsWith(term) ? 0 : label.includes(term) ? 1 : 2
        hits.push({ node, parents, rank })
      }
      if (node.children?.length) scan(node.children, [...parents, node])
    }
  }
  if (words.length) {
    scan(root.left.items, [])
    scan(root.right.items, [])
  }
  return hits.sort((a, b) => a.rank - b.rank || a.parents.length - b.parents.length || b.node.euros - a.node.euros)
}
