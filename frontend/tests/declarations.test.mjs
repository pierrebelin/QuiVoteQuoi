// node --experimental-strip-types --test frontend/tests/declarations.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import { pendingNotice, sectionRow, shownRecords, splitWithheld, stateTitle, withUnit } from '../src/lib/declarations.ts'

const record = (state, pending_since = null) => ({ capacity: 'deputy', state, pending_since, declaration: null })
const section = (kind, state, entries = []) => ({ kind, state, notice: null, entries })

test('declarations.should_split_a_text_around_the_withheld_marker', () => {
  assert.deepEqual(splitWithheld('Gérant de [Données non publiées] depuis 2019'), [
    { text: 'Gérant de ', withheld: false },
    { text: 'Donnée non publiée par la HATVP', withheld: true },
    { text: ' depuis 2019', withheld: false },
  ])
  assert.deepEqual(splitWithheld('[Données non publiées]'), [{ text: 'Donnée non publiée par la HATVP', withheld: true }])
  assert.deepEqual(splitWithheld('Avocate'), [{ text: 'Avocate', withheld: false }])
})

test('declarations.should_add_the_unit_only_to_a_bare_number', () => {
  assert.equal(withUnit('163200', '€'), '163200\u00a0€')
  assert.equal(withUnit('12 500,50', '€'), '12 500,50\u00a0€')
  assert.equal(withUnit('60', '%'), '60\u00a0%')
  for (const written of ['60 %', '5 000 € net', 'environ 400', '[Données non publiées]']) {
    assert.equal(withUnit(written, '€'), written)
  }
})

test('declarations.should_title_each_state_with_the_words_of_the_spec', () => {
  assert.equal(stateTitle(record('published')), 'Déclaré à la HATVP')
  assert.equal(stateTitle(record('nothing_published')), 'Aucune déclaration d\'intérêts publiée par la HATVP à ce jour.')
  assert.equal(stateTitle(record('not_carried')), 'Déclarations non reprises par ce site')
  assert.equal(pendingNotice(record('published', '2025-03-04')), 'Une déclaration déposée le 4 mars 2025 n\'est pas encore publiée.')
  assert.equal(pendingNotice(record('published')), null)
})

test('declarations.should_mark_empty_and_blank_sections_without_a_way_to_open_them', () => {
  const rows = [
    section('governing_bodies', 'declared_nothing'),
    section('consulting_activities', 'left_blank'),
    section('professional_activities', 'entries', [{ title: 'Avocate' }]),
  ].map(sectionRow)

  assert.deepEqual(rows, [
    { label: 'Organes dirigeants', mark: 'Néant déclaré', openable: false },
    { label: 'Activités de consultant', mark: 'Rubrique laissée vide', openable: false },
    { label: 'Activités professionnelles', mark: null, openable: true },
  ])
})

test('declarations.should_treat_an_empty_answer_as_not_carried', () => {
  assert.deepEqual(shownRecords({ declarations: [] }, 'deputy'), [record('not_carried')])
  const both = [record('published'), { ...record('nothing_published'), capacity: 'government_member' }]
  assert.deepEqual(shownRecords({ declarations: both }, 'deputy'), both)
})
