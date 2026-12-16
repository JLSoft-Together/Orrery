import test from 'node:test'
import assert from 'node:assert/strict'
import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { analyze, collect, exitCode, featureOf, idMatches, normSeg, parseAllow, scanRust, scanScenario, scanSwift } from './lint-test-ids.mjs'

test('scanRust reads e2e_id and e2e_part', () => {
  const src = [
    'div().id(e2e_id("button", &self.name))',
    'div().id(e2e_part("tabstrip", &self.name, &format!("{}.close", item.id)))',
    'div().id(e2e_part("chart", &self.name, "plot"))',
    '.id("kit.tooltip")',
    'assert_eq!(e2e_id("button", "save"), "kit.button.save");',
  ].join('\n')
  const r = scanRust(src, 'a.rs')
  assert.deepEqual(r.map((e) => e.id), ['kit.button.*', 'kit.tabstrip.*.close', 'kit.chart.*.plot', 'kit.tooltip'])
})

test('scanSwift reads kitID with and without part', () => {
  const src = [
    '.kitID("pane", "card")',
    '.kitID("markdown", name, part: "\\(i).heading")',
    '.kitID("qr", name, part: "label") }',
    'if let part { content.kitID(kind, name) }',
  ].join('\n')
  const r = scanSwift(src, 'a.swift')
  assert.deepEqual(r.map((e) => e.id), ['kit.pane.card', 'kit.markdown.*.heading', 'kit.qr.*.label'])
  assert.equal(r.dynamic, 1)
})

test('normSeg', () => {
  assert.equal(normSeg('"save"'), 'save')
  assert.equal(normSeg('&self.name'), '*')
  assert.equal(normSeg('&format!("{i}.head")'), '*.head')
})

test('scanScenario ids, group, platforms', () => {
  const src = `export const meta = { id: 'x-y', group: 'g', platforms: ['mac'] }
export async function run({ app }) {
  await app.click('a.b')
  await app.waitFor({ id: 'c.d.*', hidden: true })
  await app.type('hello', 'e.f')
  await app.screenshot('shot')
}`
  const s = scanScenario(src)
  assert.deepEqual(s.ids.sort(), ['a.b', 'c.d.*', 'e.f'])
  assert.deepEqual(s.platforms, ['mac'])
  assert.equal(s.group, 'g')
})

test('idMatches with wildcards both sides', () => {
  assert.ok(idMatches('kit.button.save', 'kit.button.*'))
  assert.ok(idMatches('kit.button.*', 'kit.button.save'))
  assert.ok(!idMatches('kit.chip.a', 'kit.button.*'))
  assert.ok(idMatches('rail.row.<id>', 'rail.row.*'))
})

test('featureOf', () => {
  assert.equal(featureOf('kit.button.x'), 'kit.button')
  assert.equal(featureOf('rail.row.1'), 'rail')
})

const e = (kind, name, part) => scanRust(part ? `e2e_part("${kind}", &n, "${part}")` : `e2e_id("${kind}", &n)`, 'w.rs').map((x) => ({ ...x, name }))[0]

test('analyze reports missing scenario id as error, parity as warning', () => {
  const win = [e('button', '*'), e('chip', '*')]
  const mac = scanSwift('.kitID("button", n)', 'm.swift')
  const scenarios = [{ file: 's.e2e.mjs', ids: ['kit.button.go', 'kit.chip.a'], group: 'g', platforms: ['win', 'mac'] }]
  const r = analyze({ win, mac, scenarios, stub: [] })
  assert.equal(r.errors.length, 1)
  assert.equal(r.errors[0].platform, 'mac')
  assert.equal(r.errors[0].id, 'kit.chip.a')
  assert.equal(r.warnings.filter((w) => w.rule === 'parity').length, 1)
  assert.equal(r.parity.both, 1)
  assert.equal(r.parity.kinds, 2)
  const kb = r.coverage.find((c) => c.feature === 'kit.chip')
  assert.equal(kb.pctWin, 100)
  assert.equal(kb.pctMac, 0)
  assert.equal(exitCode(r, false), 1)
})

test('sample group checks against stub only', () => {
  const sc = [{ file: 's', ids: ['rail.row.s-1', 'nope.x'], group: 'sample', platforms: ['win', 'mac'] }]
  const r = analyze({ win: [], mac: [], scenarios: sc, stub: ['rail.row.s-1'] })
  assert.deepEqual(r.errors.map((x) => x.id), ['nope.x'])
})

test('allow suppresses parity and scenario-id', () => {
  const allow = parseAllow('parity chip| ly do\nscenario-id kit.chip.a')
  const win = [e('chip', '*')]
  const sc = [{ file: 's', ids: ['kit.chip.a'], group: 'g', platforms: ['mac'] }]
  const r = analyze({ win, mac: [], scenarios: sc, stub: [], allow })
  assert.equal(r.errors.length, 0)
  assert.equal(r.warnings.length, 0)
})

test('strict turns warnings into failure', () => {
  const r = analyze({ win: [e('chip', '*')], mac: [], scenarios: [], stub: [] })
  assert.equal(exitCode(r, false), 0)
  assert.equal(exitCode(r, true), 1)
})

test('collect on fixture tree', () => {
  const root = mkdtempSync(path.join(tmpdir(), 'ids-'))
  const w = (p, c) => {
    mkdirSync(path.dirname(path.join(root, p)), { recursive: true })
    writeFileSync(path.join(root, p), c)
  }
  w('apps/win/src/ui/kit/button.rs', 'impl RenderOnce for B { fn r() { div().id(e2e_id("button", &self.name)) } }')
  w('apps/win/src/ui/kit/plain.rs', 'impl RenderOnce for P {}')
  w('apps/mac/Sources/OrreryUI/Kit/Button.swift', 'struct B: View { var body: some View { Text("x").kitID("button", name) } }')
  w('apps/mac/Sources/OrreryUI/Kit/Chip.swift', 'struct C: View { var body: some View { Text("x") } }')
  w('apps/e2e-native/scenarios/g/a.e2e.mjs', "export const meta = { id: 'g-a', group: 'g', platforms: ['win'] }\nawait app.click('kit.button.go')")
  w('apps/e2e-native/lib/stub.mjs', "{ id: 'rail.x' }")
  const c = collect(root)
  assert.equal(c.win.length, 1)
  assert.equal(c.mac.length, 1)
  assert.deepEqual(c.winKitFiles, ['apps/win/src/ui/kit/plain.rs'])
  assert.deepEqual(c.macKitFiles, ['apps/mac/Sources/OrreryUI/Kit/Chip.swift'])
  assert.deepEqual(c.scenarios[0].ids, ['kit.button.go'])
  assert.deepEqual(c.stub, ['rail.x'])
})
