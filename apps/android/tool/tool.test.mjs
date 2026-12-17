import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { convert, convertEntry, escapeXml, formatText, readArb, snakeName } from './arb2xml.mjs'
import { parseArgs } from './build-rust.mjs'
import { plan } from './build.mjs'
import { syncVersion, versionProperties } from './sync-version.mjs'

test('versionProperties follows maj*10000+min*100+pat', () => {
  assert.equal(versionProperties('4.1.1'), 'versionName=4.1.1\nversionCode=40101\n')
  assert.equal(versionProperties('4.12.3'), 'versionName=4.12.3\nversionCode=41203\n')
  assert.equal(versionProperties('4.1'), null)
  assert.equal(versionProperties('4.100.0'), null)
})

test('syncVersion writes only when the text changes', () => {
  const file = path.join(mkdtempSync(path.join(os.tmpdir(), 'orrery-ver-')), 'version.properties')
  assert.equal(syncVersion('5.0.2', file).changed, true)
  assert.equal(readFileSync(file, 'utf8'), 'versionName=5.0.2\nversionCode=50002\n')
  assert.equal(syncVersion('5.0.2', file).changed, false)
})

test('build plan maps steps and refuses release', () => {
  assert.deepEqual(plan(['test', '--skip-rust']).tasks, [':app:testDebugUnitTest'])
  assert.deepEqual(plan(['debug', '--same-id', '--abis=arm64-v8a']).props, ['-Porrery.sameId=true', '-Porrery.abis=arm64-v8a'])
  assert.throws(() => plan(['debug', '--release']))
  assert.throws(() => plan(['nope']))
})

test('build-rust args parse ABIs and reject unknown ones', () => {
  assert.deepEqual(parseArgs(['--abis', 'arm64-v8a', '--host']).abis, ['arm64-v8a'])
  assert.equal(parseArgs([]).testkit, true)
  assert.equal(parseArgs(['--no-testkit']).testkit, false)
  assert.throws(() => parseArgs(['--abis', 'mips']))
})

test('arb2xml maps names, placeholders and escapes', () => {
  assert.equal(snakeName('wsPaneHint'), 'ws_pane_hint')
  assert.equal(snakeName('vFilesChanged'), 'v_files_changed')
  assert.equal(snakeName('openQRCode'), 'open_qr_code')
  assert.equal(escapeXml("phone's <b> & \"x\"", false), "phone\\'s &lt;b&gt; &amp; \\\"x\\\"")
  assert.equal(formatText('@home', [], {}), '\\@home')
  assert.equal(escapeXml('50%', true), '50%%')
  const meta = { placeholders: { name: { type: 'String' }, count: { type: 'int' } } }
  assert.deepEqual(convertEntry('forgetTitle', 'Remove {name}? {count}', 'Xoá {count} {name}?', meta), [
    { kind: 'string', name: 'forget_title', value: 'Xoá %2$d %1$s?', formatted: true },
  ])
})

test('arb2xml turns ICU plurals into plurals plus a zero string', () => {
  const en = '{count, plural, =0{No panes} =1{1 pane} other{{count} panes}}, swipe'
  const meta = { placeholders: { count: { type: 'int' } } }
  const [plural, zero] = convertEntry('panesCount', en, en, meta)
  assert.deepEqual(plural.items, { one: '1 pane, swipe', other: '%1$d panes, swipe' })
  assert.equal(zero.name, 'panes_count_zero')
  assert.equal(zero.value, 'No panes, swipe')
  const [viPlural, viZero] = convertEntry('panesCount', en, '{count} pane', meta)
  assert.deepEqual(viPlural.items, { other: '%1$d pane' })
  assert.equal(viZero.value, '%1$d pane')
})

test('arb2xml converts the real arb with matching key sets', () => {
  const dir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../mobile/lib/l10n')
  const out = convert(readArb(path.join(dir, 'app_en.arb')), readArb(path.join(dir, 'app_vi.arb')))
  assert.deepEqual(out.en.map((e) => e.name), out.vi.map((e) => e.name))
  assert.equal(out.en.filter((e) => e.kind === 'plurals').length + out.en.filter((e) => e.kind === 'string' && !e.name.endsWith('_zero')).length >= 849, true)
  const spec = (e) => (e.kind === 'string' ? e.value : e.items.other).match(/%\d+\$[sd]/g)?.sort().join() ?? ''
  for (let i = 0; i < out.en.length; i++) if (!out.en[i].name.endsWith('_zero')) assert.equal(spec(out.vi[i]), spec(out.en[i]), out.en[i].name)
})
