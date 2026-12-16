import { test } from 'node:test'
import assert from 'node:assert/strict'
import { analyze, collect, parseAllow, parseDIds, parseSpec } from './parity-ids-check.mjs'

const spec = (rows) => parseSpec(rows.join('\n'))
const none = { rows: [], qa: [] }

test('parseSpec counts only row-head ids', () => {
  const s = spec(['| MON-001 | tong | ref | G:x |', 'text MON-002 | khac', '| QA8A-MON-01 | kiem | ok |'])
  assert.equal(s.rows.length, 1)
  assert.equal(s.qa.length, 1)
})

test('duplicate id is an error', () => {
  const a = spec(['| MON-001 | a | r | G:x |', '| MON-001 | b | r | G:y |'])
  const r = analyze({ a, b: none })
  assert.equal(r.errors.filter((e) => e.rule === 'dup-id').length, 1)
})

test('same prefix in both files is an error', () => {
  const a = spec(['| MON-001 | a | r | G:x |'])
  const b = spec(['| MON-002 | a | r | E:x |'])
  assert.equal(analyze({ a, b }).errors.filter((e) => e.rule === 'shared-prefix').length, 1)
})

test('row without machine check fails, dropped row and Q-only pass', () => {
  const a = spec(['| MON-001 | a | r | nothing |', '| MON-002 | Bỏ hẳn x | - | - |', '| MON-003 | a | r | Q:QA8A-MON-01 |'])
  const r = analyze({ a, b: none })
  assert.deepEqual(r.errors.map((e) => e.id), ['MON-001'])
  assert.equal(r.totals.qaOnly, 1)
})

test('wrong QA prefix and duplicate QA id', () => {
  const a = spec(['| QA8B-MON-01 | a | b |'])
  const b = spec(['| QA8B-MON-01 | a | b |'])
  const rules = analyze({ a, b }).errors.map((e) => e.rule)
  assert.ok(rules.includes('qa-prefix-a'))
  assert.ok(rules.includes('dup-qa-id'))
})

test('D id needs an SVC row', () => {
  const a = spec(['| SVC-001 | a | r | D1 | E:x |'])
  const dIds = parseDIds('## 13. X\n| D1 | a |\n| D2 | b |\n## 14. Y\n| D3 | c |')
  assert.deepEqual(dIds, ['D1', 'D2'])
  const r = analyze({ a, b: none, dIds })
  assert.deepEqual(r.errors.map((e) => e.id), ['D2'])
})

test('allow list silences a matching error', () => {
  const a = spec(['| MON-001 | a | r | nothing |'])
  const allow = parseAllow('no-machine-check MON-001 why')
  const r = analyze({ a, b: none, allow })
  assert.equal(r.errors.length, 0)
  assert.equal(r.allowed.length, 1)
})

test('real specs have no unallowed error', () => {
  const allow = parseAllow(readAllow())
  const r = analyze({ ...collect(), allow })
  assert.deepEqual(r.errors, [])
})

import { readFileSync } from 'node:fs'
function readAllow() {
  return readFileSync(new URL('./parity-ids-check.allow', import.meta.url), 'utf8')
}
