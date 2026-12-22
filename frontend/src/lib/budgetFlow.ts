import type { BudgetExerciseDto } from '../types/budget.ts'

// État A. Une case non chiffrée reste distincte d'un zéro explicite.
interface Receipt {
  code: string
  label: string
  euros: number | null
  children?: Receipt[]
}

interface Programme {
  number: number
  label: string
  mission: string
  ministry: string
  account: string
  lines: [action: string, label: string, sub: string, subLabel: string, amounts: Record<string, number>][]
}

export interface BudgetBook {
  year: number
  law: string
  balances: { general: number; commerce: number; monetary: number; state: number }
  taxTotal: number
  taxes: Receipt[]
  other: Receipt[]
  levies: Receipt[]
  funds: number
  funding: Receipt[]
  overdrafts: { commerce: Receipt[]; monetary: Receipt[] }
  accounts: { kind: 'BA' | 'CAS' | 'CCF'; code: string; label: string; receipts: Receipt[]; funds: number }[]
  programmes: Programme[]
}

export type Grouping = 'mission' | 'ministry' | 'title'
type Dimension = Grouping | 'programme' | 'action' | 'sub' | 'category'
type Kind = Dimension | 'income' | 'transfer' | 'balance' | 'total' | 'more'

interface Credit {
  p: Programme
  action: string
  label: string
  sub: string
  subLabel: string
  category: number
  euros: number
  cents?: number
}

export interface FlowNode {
  label: string
  short?: string
  kind: Kind
  euros: number
  cents?: number
  ref?: string
  note?: string
  unpriced?: boolean
  children?: FlowNode[]
  // Axes non consommés. Permet de croiser une action avec sa vraie nature comptable.
  credits?: Credit[]
  remaining?: Dimension[]
}

export interface Ribbon {
  from: FlowNode
  to: FlowNode
  euros: number
  cents?: number
}

export interface Diagram {
  left: { title: string; items: FlowNode[] }
  right: { title: string; items: FlowNode[] }
  total: number
  levies?: number
  // Au premier niveau, aucune liaison directe impôt → service n'est justifiable.
  links?: Ribbon[]
}

export const dimensions: Record<Dimension, string> = {
  ministry: 'Ministères',
  mission: 'Missions',
  programme: 'Programmes',
  action: 'Actions',
  sub: 'Sous-actions',
  title: 'Nature des dépenses',
  category: 'Catégories',
}

const titles = ['', 'Pouvoirs publics', 'Personnel', 'Fonctionnement', 'Charges de la dette',
  'Investissement', 'Intervention', 'Opérations financières']

// Nomenclature LOLF, identique à CATEGORIES dans src/domain/budget.rs.
const categories: Record<number, string> = {
  10: 'Dotations des pouvoirs publics',
  21: 'Rémunérations d’activité',
  22: 'Cotisations et contributions sociales',
  23: 'Prestations sociales et allocations diverses',
  31: 'Dépenses de fonctionnement autres que celles de personnel',
  32: 'Subventions pour charges de service public',
  41: 'Intérêts de la dette financière négociable',
  42: 'Intérêts de la dette financière non négociable',
  43: 'Charges financières diverses',
  51: 'Dépenses pour immobilisations corporelles de l’État',
  52: 'Dépenses pour immobilisations incorporelles de l’État',
  53: 'Subventions pour charges d’investissement',
  61: 'Transferts aux ménages',
  62: 'Transferts aux entreprises',
  63: 'Transferts aux collectivités territoriales',
  64: 'Transferts aux autres collectivités',
  65: 'Appels en garantie',
  71: 'Prêts et avances',
  72: 'Dotations en fonds propres',
  73: 'Dépenses de participations financières',
}

// Raccourcis pour les rives du graphique. Les libellés complets restent dans
// les fiches, dans le tableau et dans la recherche.
const shortCategories: Record<number, string> = {
  22: 'Cotisations et contributions',
  23: 'Prestations et allocations',
  31: 'Fonctionnement hors personnel',
  32: 'Subventions de service public',
  41: 'Intérêts de la dette négociable',
  42: 'Intérêts de la dette non négociable',
  51: 'Immobilisations corporelles',
  52: 'Immobilisations incorporelles',
  53: 'Subventions d’investissement',
}

const refundActions: Record<string, string> = {
  '11': 'Mécanique de l’impôt', '12': 'Politiques publiques', '13': 'Gestion des produits de l’État',
}

export function sum(items: { euros: number | null }[]) {
  return items.reduce((s, item) => s + (item.euros ?? 0), 0)
}

/** Les vues croisées reprennent les centimes des mêmes lignes, même si on
 * ouvre un ruban dans l'autre sens. Un second arrondi modifierait les marges. */
export function sumCents(rows: { cents?: number }[]) {
  return rows[0]?.cents === undefined ? undefined : rows.reduce((s, row) => s + (row.cents ?? 0), 0)
}

function byAmount(a: FlowNode, b: FlowNode) {
  return b.euros - a.euros || a.label.localeCompare(b.label, 'fr')
}

function creditTotal(programme: Programme) {
  return programme.lines.reduce((s, line) => s + Object.values(line[4]).reduce((a, b) => a + b, 0), 0)
}

/** Ne jamais rapprocher une autre version du budget des données chargées par l'API. */
export function validateBook(book: BudgetBook, exercise: BudgetExerciseDto) {
  const bg = exercise.general_budget
  const api = new Map(bg.missions.flatMap(m => m.programmes.map(p => [p.number, p.cp_euros] as const)))
  const credits = book.programmes.filter(p => p.account === 'BG')
  const gross = credits.reduce((s, p) => s + creditTotal(p), 0)
  const refunds = credits.find(p => p.number === 200)
  const netIncome = book.taxTotal + sum(book.other) - sum(book.levies)
  if (book.year !== exercise.year || book.law !== exercise.law.number ||
      book.funds !== sum(book.funding) ||
      api.size !== credits.length || gross !== bg.cp_euros || !refunds ||
      Math.round((netIncome - gross + creditTotal(refunds)) / 1e6) !== book.balances.general ||
      credits.some(p => api.get(p.number) !== creditTotal(p))) {
    throw new Error('Données de flux incompatibles avec les crédits de cet exercice.')
  }
}

/** Méthode des plus forts restes. Les arrondis portent sur les seuls centimes
 * de la simulation, jamais sur les euros de la loi ni sur la largeur des rubans.
 * La ligne fiscale 18 négative garde son signe. */
function apportion(nodes: FlowNode[], cents: number) {
  const total = sum(nodes)
  const parts = nodes.map(node => {
    const exact = total === 0 ? 0 : (node.euros / total) * cents
    const base = Math.floor(exact)
    return { node, base, remainder: exact - base }
  })
  const left = cents - parts.reduce((s, p) => s + p.base, 0)
  parts.sort((a, b) => b.remainder - a.remainder).forEach(({ node, base }, i) => {
    node.cents = base + (i < left ? 1 : 0)
    if (node.children?.length) apportion(node.children, node.cents)
    else if (node.credits?.length === 1) node.credits[0].cents = node.cents
  })
}

function receipt(item: Receipt, kind: 'income' | 'transfer' = 'income'): FlowNode {
  return {
    kind, label: item.label, euros: item.euros ?? 0, unpriced: item.euros === null,
    short: item.label.startsWith('Remboursements des appels en garantie de convertibilité concernant')
      ? item.label.replace(/^.*concernant l['’]/, '') : undefined,
    ref: item.code ? 'État A · ligne ' + item.code : 'État A',
    children: item.children?.map(child => receipt(child, kind)).sort(byAmount),
  }
}

function generalIncome(book: BudgetBook, simulation: boolean): FlowNode[] {
  const named: Record<string, string> = {
    '11': 'Impôt sur le revenu', '13': 'Impôt sur les sociétés', '16': 'TVA',
  }
  const main: FlowNode[] = []
  const other: FlowNode[] = []
  for (const line of book.taxes) {
    const single = line.children?.length === 1 ? line.children[0] : line
    const node = receipt(single)
    if (named[line.code]) main.push({ ...node, short: named[line.code] })
    else other.push(node)
  }
  main.push({
    kind: 'income', label: 'Autres impôts et taxes', euros: book.taxTotal - sum(main),
    children: other.sort(byAmount), ref: 'État A · recettes fiscales',
    note: 'Les autres remboursements d’impôts d’État (rubrique 18) sont déduits ici.',
  })
  if (!simulation) {
    main.push({ kind: 'income', label: 'Recettes non fiscales', ref: 'État A · 2',
      euros: sum(book.other), children: book.other.map(r => receipt(r)).sort(byAmount) })
  }
  return main.sort(byAmount)
}

function expand(p: Programme): Credit[] {
  // La nomenclature inclut des programmes sans dotation. Aucune catégorie inventée.
  if (!p.lines.length) return [{ p, action: '', label: '', sub: '', subLabel: '', category: 0, euros: 0 }]
  return p.lines.flatMap(([action, label, sub, subLabel, amounts]) =>
    Object.entries(amounts).map(([code, euros]) => ({
      p, action, label, sub, subLabel, category: Number(code), euros,
    })))
}

function describe(row: Credit, kind: Dimension) {
  const { p, category } = row
  const title = Math.floor(category / 10)
  switch (kind) {
    case 'ministry': return { label: p.ministry, ref: 'Ministère' }
    case 'mission': return {
      label: p.number === 201 ? 'Remboursements d’impôts locaux' : p.mission,
      ref: 'Mission',
      note: p.number === 201 ? 'Part de la mission « Remboursements et dégrèvements » restant dans les dépenses nettes.' : undefined,
    }
    case 'programme': return {
      label: p.label, ref: 'Programme ' + p.number, note: p.ministry,
      short: p.account === 'ZA' ? p.label.replace(/^Relations avec l['’]/, '') : undefined,
    }
    case 'action': return {
      label: row.label, ref: 'Action ' + row.action, short: p.number === 200 ? refundActions[row.action] : undefined,
    }
    case 'sub': return { label: row.subLabel, ref: 'Sous-action ' + row.sub }
    case 'title': return { label: titles[title], ref: 'Titre ' + title }
    case 'category': return {
      label: categories[category], ref: 'Catégorie ' + category, note: titles[title], short: shortCategories[category],
    }
  }
}

function groupKey(row: Credit, kind: Dimension) {
  switch (kind) {
    case 'mission': return row.p.mission
    case 'ministry': return row.p.ministry
    case 'programme': return row.p.number
    case 'category': return row.category
    case 'title': return Math.floor(row.category / 10)
    case 'action': return row.action
    case 'sub': return row.sub
  }
}

/** Chaque agrégation est une partition des lignes de CP. Une rubrique peut
 * être ventilée par destination OU par nature, jamais ajoutée aux deux. */
function partition(rows: Credit[], axes: Dimension[]): FlowNode[] {
  if (!axes.length) return []
  const [kind, ...remaining] = axes
  const groups = new Map<string | number, Credit[]>()
  for (const row of rows) {
    const key = groupKey(row, kind)
    if (!key) continue
    const list = groups.get(key)
    if (list) list.push(row)
    else groups.set(key, [row])
  }
  if (kind === 'sub' && !groups.size) return partition(rows, remaining)
  return Array.from(groups.values(), credits => {
    const children = partition(credits, remaining)
    return { kind, ...describe(credits[0], kind), euros: sum(credits), cents: sumCents(credits), credits, remaining, children }
  }).sort(byAmount)
}

function axesFor(grouping: Grouping, general: boolean): Dimension[] {
  const destination: Dimension[] = general ? ['mission', 'programme'] : ['programme']
  const actions: Dimension[] = ['action', 'sub']
  if (grouping === 'title') return ['title', 'category', ...destination, ...actions]
  if (grouping === 'ministry') destination.unshift('ministry')
  return [...destination, ...actions, 'category']
}

function balanceNode(gap: number, general: boolean): FlowNode {
  const label = gap > 0 ? (general ? 'Déficit du budget général' : 'Déficit du compte') : 'Excédent'
  return { kind: 'balance', label, euros: Math.abs(gap), ref: 'Solde prévisionnel',
    note: gap > 0
      ? 'Écart à financer entre les ressources et les dépenses. Ce montant ne constitue pas une recette fiscale.'
      : 'Part des recettes qui excède les crédits de paiement.' }
}

/** Pour le BG, les deux rives incluent les prélèvements sur recettes.
 * Comme dans l'article d'équilibre, seul le P200 est déduit des CP bruts. */
export function budgetFlow(book: BudgetBook, code: string, group: Grouping, perThousand: boolean) {
  if (code === 'FDC') {
    // Ces sommes sont estimées, affectées et présentées hors CP par l'article d'équilibre.
    const source: FlowNode = { kind: 'income', label: 'Fonds de concours et attributions de produits',
      ref: 'État A · 4', euros: book.funds }
    const items: FlowNode[] = book.funding.map((line): FlowNode => ({
      kind: 'mission', label: line.label, ref: 'État F · estimation', euros: line.euros ?? 0,
      unpriced: line.euros === null,
    })).sort(byAmount)
    return { code, left: { title: 'Ressources affectées', items: [source] },
      right: { title: 'Missions', items }, total: book.funds, receipts: book.funds,
      spending: book.funds, levies: 0, gap: 0, funds: book.funds, simulated: false, account: undefined,
      links: items.map(to => ({ from: source, to, euros: to.euros })) }
  }
  const account = book.accounts.find(a => a.code === code)
  const general = code === 'BG'
  const refund = code === '200'
  const simulated = general && perThousand
  if (!general && !refund && !account) throw new Error('Compte inconnu')
  const programmes = book.programmes.filter(p =>
    refund ? p.number === 200 : p.account === code && p.number !== 200)
  const credits = programmes.flatMap(expand)
  const spending = sum(credits)
  const levies = general ? sum(book.levies) : 0
  const receipts = general ? book.taxTotal + sum(book.other) : sum(account?.receipts ?? [])
  const gap = refund ? 0 : spending + levies - receipts
  const funds = general ? book.funds : account?.funds ?? 0
  const sources = general ? generalIncome(book, simulated)
    : refund ? partition(credits, ['action', 'sub', 'category'])
    : (account?.receipts ?? []).map(r => receipt(r)).sort(byAmount)
  const uses = partition(credits, refund ? ['category', 'action', 'sub'] : axesFor(group, general))
  if (general) {
    for (const line of book.levies) {
      const single = line.children?.length === 1 ? line.children[0] : line
      uses.push({ ...receipt(single, 'transfer'), short: line.code === '31' ? 'Collectivités territoriales' : 'Union européenne',
        note: 'Prélèvement sur recettes, distinct des crédits des missions.' })
    }
  }
  uses.sort(byAmount)
  if (gap > 0 && !simulated) sources.push(balanceNode(gap, general))
  if (gap < 0) uses.push(balanceNode(gap, general))
  if (simulated) {
    apportion(sources, 100000)
    apportion(uses, 100000)
  }
  const left = { title: refund ? 'Actions' : simulated ? 'Impôts nets' : gap > 0 ? 'Recettes et déficit' : 'Recettes', items: sources }
  const right = { title: refund ? 'Catégories' : general ? 'Dépenses et transferts' : 'Emplois', items: uses }
  return { code, left, right, total: sum(uses), receipts, spending, levies, gap, funds, simulated, account,
    links: refund ? cross(sources, uses) : undefined }
}

export type FlowModel = ReturnType<typeof budgetFlow>

/** Une liaison ne représente que les crédits communs aux deux nœuds. */
function cross(destinations: FlowNode[], natures: FlowNode[]): Ribbon[] {
  const links: Ribbon[] = []
  for (const from of destinations) {
    const rows = new Set(from.credits)
    for (const to of natures) {
      const common = to.credits?.filter(row => rows.has(row)) ?? []
      const euros = sum(common)
      if (euros) links.push({ from, to, euros, cents: sumCents(common) })
    }
  }
  return links
}

/** Sur une mission, croiser les programmes avec la catégorie réelle de chaque
 * dépense. Choisir une colonne de droite donne le sous-ensemble correspondant. */
export function breakdown(node: FlowNode): Diagram {
  const children = node.children ?? []
  const total = node.euros
  const whole: FlowNode = { ...node, kind: 'total', children: undefined }
  const first = children[0]?.kind
  const heading = first && first in dimensions ? dimensions[first as Dimension] : 'Détail'
  if (node.credits && node.remaining?.includes('category') && first !== 'category') {
    const costs = partition(node.credits, ['category', ...node.remaining.filter(k => k !== 'category')])
    return { left: { title: heading, items: children }, right: { title: 'Catégories', items: costs },
      total, links: cross(children, costs) }
  }
  if (node.kind === 'income') {
    // Une déduction sort du flux. Une épaisseur négative n'a pas de sens.
    const positive = children.filter(n => n.euros >= 0)
    const deductions = children.filter(n => n.euros < 0).map(n => ({
      ...n, euros: -n.euros, cents: n.cents === undefined ? undefined : -n.cents,
      note: 'Montant à déduire du produit des impôts.', short: 'Autres remboursements',
    }))
    return { left: { title: 'Origine', items: positive },
      right: { title: deductions.length ? 'Net et déduction' : 'Total', items: [whole, ...deductions] },
      total: sum(positive) }
  }
  return { left: { title: 'Sélection', items: [whole] }, right: { title: heading, items: children }, total }
}
