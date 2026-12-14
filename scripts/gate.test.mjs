import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { countTests, executeSteps, globOne, loadGates, main, parseArgs, resolveCwd, selectSteps, signedLines, splitCmd, verdict } from './gate.mjs'

const REAL = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'docs', 'qa', 'native', 'gates.json')

function fixture(gates, files = {}) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-'))
  fs.mkdirSync(path.join(root, 'docs/qa/native'), { recursive: true })
  fs.writeFileSync(path.join(root, 'docs/qa/native/gates.json'), JSON.stringify({ gates }))
  for (const [rel, c] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true })
    fs.writeFileSync(path.join(root, rel), c)
  }
  return root
}

const gate = (parts) => ({ owner: 'o', machine: 'm', out: 'x', parts: { fast: [], night: [], manual: [], ...parts } })
const io = () => { const l = []; return { l, log: (s) => l.push(s), err: (s) => l.push(s) } }

test('gates.json that: G0 den G12, moi cong du 3 part', () => {
  const d = loadGates(REAL)
  for (let i = 0; i <= 12; i++) {
    const g = d.gates[`G${i}`]
    assert.ok(g, `G${i}`)
    for (const p of ['fast', 'night', 'manual']) assert.ok(Array.isArray(g.parts[p]))
  }
  assert.equal(d.gates.G0.spikes.length, 7)
})

test('loadGates bao loi schema', () => {
  const root = fixture({ G1: { owner: 'o' } })
  assert.throws(() => loadGates(path.join(root, 'docs/qa/native/gates.json')), /machine/)
})

test('parseArgs va validate G / part / os', () => {
  const a = parseArgs(['G3', '--part', 'night', '--os', 'win', '--dry'])
  assert.deepEqual([a.gate, a.part, a.os, a.dry], ['G3', 'night', 'win', true])
  assert.throws(() => parseArgs(['G13']))
  assert.throws(() => parseArgs(['G1', '--part', 'x']))
  assert.throws(() => parseArgs(['G1; rm -rf /']))
  assert.throws(() => parseArgs(['G1', '--os', 'bsd']))
})

test('selectSteps chon part va danh dau skip theo os', () => {
  const g = { gates: { G1: gate({ fast: [{ id: 'a', cmd: 'x', os: ['win'] }, { id: 'b', cmd: 'y' }] }) } }
  const s = selectSteps(g, 'G1', 'fast', 'mac')
  assert.deepEqual(s.map((x) => x.skipOs), [true, false])
  assert.equal(selectSteps(g, 'G1', 'night', 'mac').length, 0)
})

test('splitCmd, cwd khong thoat repo, glob', () => {
  assert.deepEqual(splitCmd('node a.mjs --x "b c" \'d\''), ['node', 'a.mjs', '--x', 'b c', 'd'])
  assert.throws(() => splitCmd('a "b'))
  assert.throws(() => resolveCwd('/tmp/r', '../x'))
  const root = fixture({}, { 'spikes/native/s1-a/REPORT.md': 'x' })
  assert.equal(globOne(root, 'spikes/native/s1*/REPORT.md').length, 1)
  assert.equal(globOne(root, 'spikes/native/s2*/REPORT.md').length, 0)
})

test('countTests cho cargo, node:test, vitest', () => {
  assert.equal(countTests('test result: ok. 12 passed; 0 failed\ntest result: ok. 3 passed'), 15)
  assert.equal(countTests('# pass 7\n# fail 0'), 7)
  assert.equal(countTests(' Tests  2 failed | 9 passed (11)'), 9)
})

test('script thieu thi MISSING khong crash, verdict INCOMPLETE', async () => {
  const root = fixture({})
  const r = await executeSteps([{ id: 'a', cmd: 'node scripts/nope.mjs' }], { root, osName: 'mac', runner: async () => { throw new Error('khong duoc chay') } })
  assert.equal(r[0].status, 'MISSING')
  assert.equal(verdict(r, 'fast'), 'INCOMPLETE')
})

test('runner gia: exit code, expectFail, ENOENT', async () => {
  const root = fixture({}, { 'scripts/ok.mjs': '' })
  const runner = async (argv) => (argv.includes('bad') ? { code: 3, output: 'boom', ms: 1 } : argv.includes('enoent') ? { code: 127, output: '', ms: 0, spawnError: true } : { code: 0, output: '# pass 4', ms: 2 })
  const r = await executeSteps([
    { id: 'ok', cmd: 'node scripts/ok.mjs' },
    { id: 'bad', cmd: 'node scripts/ok.mjs bad' },
    { id: 'neg', cmd: 'node scripts/ok.mjs bad', expectFail: true },
    { id: 'enoent', cmd: 'node scripts/ok.mjs enoent' },
  ], { root, osName: 'mac', runner })
  assert.deepEqual(r.map((x) => x.status), ['OK', 'FAIL', 'OK', 'MISSING'])
  assert.equal(r[0].tests, 4)
  assert.equal(r[1].code, 3)
  assert.equal(verdict(r, 'fast'), 'FAIL')
})

test('main: ghi md, json, csv; exit code OK = 0, FAIL = 1', async () => {
  const root = fixture({ G1: gate({ fast: [{ id: 'a', cmd: 'node scripts/ok.mjs', threshold: 't' }] }) }, { 'scripts/ok.mjs': '' })
  const out = io()
  const code = await main(['G1', '--root', root, '--os', 'mac', '--date', '20260101', '--force'], out, async () => ({ code: 0, output: '# pass 2', ms: 5 }))
  assert.equal(code, 0)
  assert.equal(out.l.at(-1), 'OK')
  const dir = path.join(root, 'docs/qa/native/gates')
  assert.deepEqual(fs.readdirSync(dir).sort(), ['G1-mac-20260101.csv', 'G1-mac-20260101.json', 'G1-mac-20260101.md'])
  assert.match(fs.readFileSync(path.join(dir, 'G1-mac-20260101.csv'), 'utf8'), /"fast","a","OK"/)
  const out2 = io()
  const code2 = await main(['G1', '--root', root, '--os', 'mac', '--date', '20260101', '--force'], out2, async () => ({ code: 1, output: 'x', ms: 5 }))
  assert.equal(code2, 1)
  assert.equal(out2.l.at(-1), 'FAIL')
})

test('main --dry khong chay lenh, khong ghi file', async () => {
  const root = fixture({ G1: gate({ fast: [{ id: 'a', cmd: 'node scripts/ok.mjs' }] }) }, { 'scripts/ok.mjs': '' })
  const code = await main(['G1', '--root', root, '--dry'], io(), async () => { throw new Error('khong duoc chay') })
  assert.equal(code, 0)
  assert.equal(fs.existsSync(path.join(root, 'docs/qa/native/gates')), false)
})

test('manual: PENDING den khi co dong OK <ten> <ngay>, ky giu qua lan chay lai', async () => {
  const root = fixture({ G4: gate({ manual: [{ id: 'q', checklist: 'qa/monitor.md' }] }) })
  const args = ['G4', '--part', 'manual', '--root', root, '--os', 'mac', '--date', '20260101', '--force']
  assert.equal(await main(args, io()), 2)
  const md = path.join(root, 'docs/qa/native/gates/G4-mac-20260101.md')
  fs.appendFileSync(md, 'OK jin 2026-01-01\n')
  assert.deepEqual(signedLines(fs.readFileSync(md, 'utf8')), ['OK jin 2026-01-01'])
  assert.equal(await main(args, io()), 2)
  assert.match(fs.readFileSync(md, 'utf8'), /OK jin 2026-01-01/)
})

test('G0 fast ghi bang spike', async () => {
  const gates = { G0: { ...gate({ fast: [{ id: 'r', files: ['spikes/native/s1*/REPORT.md'] }] }), spikes: [{ id: 'S1', glob: 'spikes/native/s1*/REPORT.md' }] } }
  const root = fixture(gates, { 'spikes/native/s1-x/REPORT.md': '' })
  assert.equal(await main(['G0', '--root', root, '--os', 'mac', '--date', '20260101', '--force'], io()), 0)
  const md = fs.readFileSync(path.join(root, 'docs/qa/native/gates/G0-mac-20260101.md'), 'utf8')
  assert.match(md, /\| S1 \| xem report \|.*spikes\/native\/s1-x\/REPORT.md/)
})
