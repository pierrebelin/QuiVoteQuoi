// node --experimental-strip-types --test frontend/tests/budget-flow.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { budgetFlow, breakdown, sum, validateBook } from '../src/lib/budgetFlow.ts'
import { compactBank, layout, crossPaths, poolPaths } from '../src/lib/flowLayout.ts'
import { findNodes, follow, pathFor } from '../src/lib/flowNavigation.ts'

const specs = [
  // Année, impôts nets, hors impôts, prélèvements, CP bruts, CP nets, déficit du BG.
  [2025, 349609365207, 20967548212, 68329995925, 582396983244, 438820187244, 136573269750],
  [2026, 363603010919, 28900104103, 73263965953, 593890071649, 452715708907, 133476559838],
]

function verifyCents(nodes, expected) {
  assert.equal(nodes.reduce((n, node) => n + node.cents, 0), expected)
  for (const node of nodes) {
    assert.ok(Number.isInteger(node.cents))
    if (node.euros === 0) assert.equal(node.cents, 0)
    if (node.children?.length) verifyCents(node.children, node.cents)
  }
}

for (const [year, tax, other, transfers, gross, net, gap] of specs) {
  const book = JSON.parse(readFileSync(new URL('../src/data/budget/' + year + '.json', import.meta.url), 'utf8'))
  test(year + ' · toutes les lignes chiffrées et les postes sans dotation de la loi sont conservés', () => {
    const n = book.programmes.flatMap(p => p.lines).flatMap(line => Object.values(line[4]))
    assert.equal(n.length, year === 2026 ? 2340 : 2427)
    assert.ok(n.every(v => Number.isSafeInteger(v) && v >= 0))
    assert.equal(book.programmes.length, year === 2026 ? 182 : 190)
    assert.equal(book.programmes.some(p => p.number === 834), year === 2026)
    const rows = [...book.taxes, ...book.other, ...book.levies].flatMap(h => h.children ?? [])
    assert.equal(rows.length, year === 2026 ? 173 : 169)
    assert.equal(sum(book.taxes) - book.taxTotal, year === 2026 ? 0 : 1)
    assert.ok(rows.some(r => r.euros === 0))
    assert.ok(book.accounts.flatMap(a => a.receipts).some(r => r.euros === null))
  })

  test(year + ' · l’état A rejoint les crédits sans recompter le programme 200', () => {
    const model = budgetFlow(book, 'BG', 'mission', false)
    assert.equal(model.spending, net)
    assert.equal(model.receipts, tax + other)
    assert.equal(model.levies, transfers)
    assert.equal(model.gap, gap)
    assert.equal(model.total, net + transfers)
    assert.equal(sum(model.left.items), model.total)
    assert.equal(sum(model.right.items), model.total)
    assert.equal(budgetFlow(book, '200', 'mission', false).total, gross - net)
    assert.equal(model.right.items.filter(n => n.kind === 'mission').length, year === 2026 ? 32 : 34)
    assert.ok(model.right.items.some(n => n.children?.some(p => p.ref === 'Programme 201')))
  })

  test(year + ' · 1 000 € exactement sur chaque rive, jusqu’au dernier centime', () => {
    for (const axis of ['mission', 'ministry', 'title']) {
      const flow = budgetFlow(book, 'BG', axis, true)
      assert.equal(sum(flow.left.items), tax)
      assert.equal(sum(flow.right.items), net + transfers)
      verifyCents(flow.left.items, 100000)
      verifyCents(flow.right.items, 100000)
      assert.ok(flow.left.items.some(n => n.children?.some(c => c.euros < 0 && c.cents < 0)))
    }
  })

  test(year + ' · les rubans programme → catégorie respectent les deux ventilations', () => {
    const model = budgetFlow(book, 'BG', 'mission', true)
    const mission = model.right.items.find(n => n.label === 'Enseignement scolaire')
    const view = breakdown(mission)
    assert.ok(view.left.items.length > 1)
    assert.ok(view.right.items.length > 1)
    verifyCents(view.right.items, mission.cents)
    for (const node of view.left.items) {
      const links = view.links.filter(l => l.from === node)
      assert.equal(sum(links), node.euros)
      assert.equal(links.reduce((n, l) => n + l.cents, 0), node.cents)
    }
    for (const node of view.right.items) {
      const links = view.links.filter(l => l.to === node)
      assert.equal(sum(links), node.euros)
      assert.equal(links.reduce((n, l) => n + l.cents, 0), node.cents)
    }
  })

  test(year + ' · chaque compte reste indépendant, y compris les comptes sans crédits', () => {
    assert.equal(book.accounts.length, 14)
    for (const { code } of book.accounts) {
      const model = budgetFlow(book, code, 'mission', false)
      assert.equal(sum(model.left.items), model.total)
      assert.equal(sum(model.right.items), model.total)
      assert.equal(model.gap, model.spending - model.receipts)
      assert.ok(model.right.items.length)
    }
    assert.equal(budgetFlow(book, 'ZA', 'mission', false).total, 0)
  })

  test(year + ' · les fonds affectés et les plafonds de découvert restent séparés', () => {
    const funds = budgetFlow(book, 'FDC', 'mission', false)
    assert.equal(funds.total, year === 2026 ? 6142822550 : 6150298778)
    assert.equal(sum(funds.left.items), funds.total)
    assert.equal(sum(funds.right.items), funds.total)
    assert.equal(sum(funds.links), funds.total)
    assert.equal(sum(book.overdrafts.commerce), year === 2026 ? 21876609800 : 19829609800)
    assert.equal(sum(book.overdrafts.monetary), 175000000)
  })

  test(year + ' · les partitions de CP ne perdent ni ne dupliquent de ligne', () => {
    function verify(node) {
      assert.ok(node.label && node.ref)
      if (!node.children?.length) return
      assert.equal(sum(node.children), node.euros)
      const view = breakdown(node)
      assert.equal(sum(view.left.items), node.euros)
      assert.equal(sum(view.right.items), node.euros)
      if (view.links) assert.equal(sum(view.links), node.euros)
      node.children.forEach(verify)
    }
    for (const code of ['BG', '200', ...book.accounts.map(a => a.code)]) {
      for (const group of ['mission', 'ministry', 'title']) {
        const flow = budgetFlow(book, code, group, false)
        flow.right.items.forEach(verify)
      }
    }
  })

  test(year + ' · les regroupements graphiques gardent tout le budget et restent cliquables', () => {
    const model = budgetFlow(book, 'BG', 'mission', true)
    const right = compactBank(model.right.items)
    assert.equal(right.length, 8)
    assert.equal(right.filter(n => n.kind === 'transfer').length, 2)
    assert.equal(right.at(-1).kind, 'more')
    assert.equal(sum(right), model.total)
    verifyCents(right, 100000)
    for (const narrow of [false, true]) {
      const view = breakdown(model.right.items.find(n => n.label === 'Enseignement scolaire'))
      const { sources, uses, scale } = layout(compactBank(view.left.items), compactBank(view.right.items), narrow)
      const paths = crossPaths(sources, uses, view.links, scale)
      assert.equal(sum(paths), view.total)
      assert.ok(paths.every(p => !/NaN|Infinity/.test(p.path)))
      const empty = budgetFlow(book, 'ZA', 'mission', false)
      const zero = layout(empty.left.items, empty.right.items, narrow)
      assert.equal(poolPaths(zero.sources, zero.height, zero.scale, true, 0).length, 0)
    }
  })

  test(year + ' · liens et recherche, des impôts aux sous-actions', () => {
    const annual = budgetFlow(book, 'BG', 'mission', false)
    const simulated = budgetFlow(book, 'BG', 'mission', true)
    assert.equal(findNodes(annual, 'TVA')[0].node.short, 'TVA')
    assert.ok(findNodes(annual, 'securites').length)
    const program = findNodes(annual, 'programme 140')[0]
    const path = pathFor([...program.parents, program.node])
    assert.equal(follow(annual, path).trail.at(-1), program.node)
    const drill = follow(simulated, path)
    assert.equal(drill.trail.at(-1).ref, 'Programme 140')
    assert.ok(drill.trail.at(-1).cents > 0)
    const hit = findNodes(annual, 'sous-action')[0]
    assert.equal(hit.node.kind, 'sub')
    const route = pathFor([...hit.parents, hit.node])
    const selected = follow(annual, route)
    assert.equal(selected.leaf ?? selected.trail.at(-1), hit.node)
    const link = drill.diagram.links[0]
    const selectedCost = follow(simulated, pathFor([...drill.trail, link.from, link.to]))
    const cost = selectedCost.leaf ?? selectedCost.trail.at(-1)
    assert.equal(cost.euros, link.euros)
    assert.equal(cost.cents, link.cents)
    assert.deepEqual(follow(annual, 'invalide').trail, [])
  })

  test(year + ' · un exercice ou un montant discordant ne doit pas produire de graphique', () => {
    const api = { year, law: { number: book.law }, general_budget: { cp_euros: gross,
      missions: Array.from({ length: 1 }, () => ({ programmes: book.programmes
        .filter(p => p.account === 'BG')
        .map(p => ({ number: p.number, cp_euros: p.lines.flatMap(l => Object.values(l[4])).reduce((a,b) => a+b, 0) })) })) } }
    validateBook(book, api)
    assert.throws(() => validateBook(book, { ...api, year: year - 1 }))
    api.general_budget.missions[0].programmes[0].cp_euros += 1
    assert.throws(() => validateBook(book, api))
  })
}
