import { test } from 'node:test'
import assert from 'node:assert/strict'
import { analyze, collect, format, parseEmbed, parseMap, parityNames } from './e2e-coverage.mjs'

const MAP = [
  '## 1. Bảng script cũ',
  '| Script cũ | Nhóm | Quyết định | Kịch bản mới | Cổng | Ghi chú |',
  '|---|---|---|---|---|---|',
  '| `a` | Khung | Giữ | `shell-x` | G3 | - |',
  '| `b` | Khung | Bỏ | - | G3 | - |',
  '## 2. Kịch bản gộp',
  '| Kịch bản | Phủ tên parity | Ghi chú |',
  '|---|---|---|',
  '| `big` | `p-one`, `p-two` | x |',
].join('\n')

const base = () => ({ old: ['a', 'b'], map: parseMap(MAP), scenarios: [], names: [] })

test('parseMap reads scripts and merged scenarios', () => {
  const m = parseMap(MAP)
  assert.equal(m.scripts.size, 2)
  assert.deepEqual(m.scripts.get('a').scenarios, ['shell-x'])
  assert.deepEqual(m.merged.get('big'), ['p-one', 'p-two'])
})

test('parityNames extracts E: names and globs', () => {
  assert.deepEqual(parityNames(['`E:foo-bar`, E:dialog-*-esc, G:x']), ['dialog-*-esc', 'foo-bar'])
})

test('missing and extra rows are errors', () => {
  const r = analyze({ ...base(), old: ['a', 'b', 'c'] })
  assert.deepEqual(r.errors.map((e) => `${e.rule}:${e.id}`), ['script-no-row:c'])
  const r2 = analyze({ ...base(), old: ['a'] })
  assert.deepEqual(r2.errors.map((e) => `${e.rule}:${e.id}`), ['row-no-script:b'])
})

test('Giữ row without scenario fails', () => {
  const map = parseMap(MAP.replace('`shell-x`', '-'))
  const r = analyze({ ...base(), map })
  assert.deepEqual(r.errors.map((e) => e.rule), ['keep-without-scenario'])
})

test('scenario names map to parity, merged and treo', () => {
  const scenarios = [
    { id: 'p-one-real', group: 'agent', file: 'f1' },
    { id: 'big', group: 'agent', file: 'f2' },
    { id: 'orphan', group: 'agent', file: 'f3' },
    { id: 'smoke-x', group: 'smoke', file: 'f4' },
  ]
  const r = analyze({ ...base(), scenarios, names: ['p-one-real', 'p-one', 'p-two', 'p-three', 'dialog-*'] })
  assert.deepEqual(r.errors.map((e) => `${e.rule}:${e.id}`), ['scenario-no-parity:orphan'])
  assert.deepEqual(r.treo, ['p-three', 'dialog-*'])
})

test('glob parity name matches scenario file', () => {
  const r = analyze({ ...base(), scenarios: [{ id: 'dialog-run-esc', group: 'dialog', file: 'f' }], names: ['dialog-*-esc'] })
  assert.deepEqual(r.treo, [])
  assert.equal(r.errors.length, 0)
})

test('strict fails on treo, default does not', () => {
  const r = analyze({ ...base(), names: ['nothing-yet'] })
  assert.equal(r.errors.length, 0)
  assert.match(format(r, true), /ERROR scenario-missing nothing-yet/)
})

test('real repo: map has a row for every old script and no errors', () => {
  const r = analyze(collect())
  assert.deepEqual(r.errors, [])
  assert.ok(r.totals.scripts >= 129)
})

test('parseEmbed reads applies_embed column, null without it', () => {
  const rows = parseEmbed('script,run1,run2,run3,result,applies_embed,reason\na,pass,pass,pass,pass,yes,\nb,fail,fail,fail,fail,no,Tauri\n')
  assert.equal(rows.get('a'), 'yes')
  assert.equal(rows.get('b'), 'no')
  assert.equal(parseEmbed('script,result\na,pass\n'), null)
})

test('embed CSV drift is a warning, bad value is an error, absent CSV is treo', () => {
  const b = base()
  const ok = analyze({ ...b, embed: [['f.csv', new Map([['a', 'yes'], ['b', 'no'], ['ghost', 'yes']])]] })
  assert.ok(ok.warnings.some((w) => w.rule === 'embed-csv-unknown-script' && w.id === 'ghost'))
  assert.equal(ok.totals.embed, 'applies_embed yes 2, no 1')
  const bad = analyze({ ...b, embed: [['f.csv', new Map([['a', 'maybe']])]] })
  assert.ok(bad.errors.some((e) => e.rule === 'embed-csv-bad-value'))
  assert.match(analyze(b).totals.embed, /^treo/)
})
