import test from 'node:test'
import assert from 'node:assert/strict'
import { computeNext, currentPhase, isDone, parseTouches, parseCriticalPath, extractPaths, parseArgs, formatText } from './wp-next.mjs'

const wp = (id, o = {}) => ({ id, phase: 'P1', machine: 'any', platform: 'rust', size: 'M', deps: [], refs_from: [], title: id, ...o })

test('extractPaths expands braces and drops non-paths', () => {
  const p = extractPaths('`a/b/{x,y}.rs`, `core-vm::motion`, `apps/mac/Theme/*`')
  assert.deepEqual(p.sort(), ['a/b/x.rs', 'a/b/y.rs', 'apps/mac/Theme'].sort())
})

test('parseTouches reads table and bullet rows', () => {
  const spec = [
    '| id | phase | máy | tên | file chạm | bước |',
    '|---|---|---|---|---|---|',
    '| WP-01.1 | P1 | any | a | `apps/core/x.rs` | s |',
    '',
    '**WP-04.9 Tên** (P3, win)',
    '- Chạm: `apps/win/y.rs`'
  ].join('\n')
  const { touches } = parseTouches({ 'SPEC-01-x.md': spec })
  assert.deepEqual(touches.get('WP-01.1'), ['apps/core/x.rs'])
  assert.deepEqual(touches.get('WP-04.9'), ['apps/win/y.rs'])
})

test('parseCriticalPath', () => {
  const md = '## Đường găng\n\n- x\n  01.0(S,P1) -> 01.1(M,P1) -> 08.P5.15(L,P5)\n\n## Lỗi'
  assert.deepEqual(parseCriticalPath(md), ['WP-01.0', 'WP-01.1', 'WP-08.P5.15'])
})

test('ready needs todo and done deps, orders by critical then refs then size', () => {
  const wps = [
    wp('WP-1', { size: 'S' }),
    wp('WP-2', { deps: ['WP-1'] }),
    wp('WP-3', { refs_from: ['a', 'b'] }),
    wp('WP-4', { size: 'S' }),
    wp('WP-5', { deps: ['WP-9'] }),
    wp('WP-6')
  ]
  const status = { 'WP-1': { s: 'done' }, 'WP-6': { s: 'doing' }, 'WP-9': { s: 'review' } }
  const r = computeNext({ wps, status, critical: ['WP-4'], machine: 'mac' })
  assert.deepEqual(r.ready.map((x) => x.id), ['WP-4', 'WP-3', 'WP-2'])
})

test('machine mapping and both halves', () => {
  const wps = [
    wp('W', { machine: 'win', platform: 'win', phase: 'P0' }),
    wp('M', { machine: 'mac', platform: 'mac', phase: 'P0' }),
    wp('B', { machine: 'both', platform: 'both', phase: 'P0' })
  ]
  const status = { B: { win: { s: 'done' }, mac: { s: 'todo' } } }
  const mac = computeNext({ wps, status, machine: 'mac' })
  assert.deepEqual(mac.ready.map((x) => x.id).sort(), ['B', 'M'])
  const win = computeNext({ wps, status, machine: 'win' })
  assert.deepEqual(win.ready.map((x) => x.id), ['W'])
})

test('keyed halves id@win', () => {
  const wps = [wp('B', { machine: 'both', platform: 'both', phase: 'P0' })]
  const r = computeNext({ wps, status: { 'B@win': { s: 'doing' } }, machine: 'win' })
  assert.equal(r.ready.length, 0)
  assert.equal(computeNext({ wps, status: { 'B@win': { s: 'doing' } }, machine: 'mac' }).ready.length, 1)
})

test('both dep only needs same-machine half for machine-specific WP', () => {
  const wps = [
    wp('B', { machine: 'both', platform: 'both', phase: 'P0' }),
    wp('M', { machine: 'mac', platform: 'mac', phase: 'P0', deps: ['B'] })
  ]
  const status = { B: { win: { s: 'todo' }, mac: { s: 'done' } } }
  assert.deepEqual(computeNext({ wps, status, machine: 'mac' }).ready.map((x) => x.id), ['M'])
})

test('doing overlap warning and exclusion', () => {
  const wps = [wp('A'), wp('B'), wp('C')]
  const touches = new Map([['A', ['apps/x/a.rs']], ['B', ['apps/x']], ['C', ['apps/y/c.rs']]])
  const r = computeNext({ wps, status: { A: { s: 'doing' }, B: { s: 'doing' } }, touches, machine: 'mac' })
  assert.equal(r.warnings.filter((w) => w.kind === 'doing-overlap').length, 1)
  assert.deepEqual(r.ready.map((x) => x.id), ['C'])
  const r2 = computeNext({ wps, status: { A: { s: 'doing' } }, touches, machine: 'mac' })
  assert.equal(r2.excluded[0].id, 'B')
})

test('cross warning for done any WP touching cfg', () => {
  const wps = [wp('A'), wp('B')]
  const raw = new Map([['A', '`x.rs` (`#[cfg(windows)]`)'], ['B', '`y.rs`']])
  const r = computeNext({ wps, status: { A: { s: 'done' }, B: { s: 'done' } }, raw, machine: 'mac' })
  assert.deepEqual(r.warnings.map((w) => w.ids[0]), ['A'])
  const ok = computeNext({ wps, status: { A: { s: 'done', cross: 'ok' } }, raw, machine: 'mac' })
  assert.equal(ok.warnings.filter((w) => w.kind === 'cross-missing').length, 0)
})

test('phase lag max 1 blocks specific WPs, not any', () => {
  const wps = [
    wp('W0', { machine: 'win', platform: 'win', phase: 'P0' }),
    wp('M2', { machine: 'mac', platform: 'mac', phase: 'P2' }),
    wp('A2', { phase: 'P2' })
  ]
  const r = computeNext({ wps, status: {}, machine: 'mac' })
  assert.deepEqual(r.ready.map((x) => x.id), ['A2'])
  assert.equal(r.excluded[0].reason, 'phase-lag')
  const ok = computeNext({ wps: [wps[0], wp('M1', { machine: 'mac', platform: 'mac', phase: 'P1' })], status: {}, machine: 'mac' })
  assert.deepEqual(ok.ready.map((x) => x.id), ['M1'])
})

test('win takes any only when win queue empty', () => {
  const wps = [wp('A', { phase: 'P0' }), wp('W', { machine: 'win', platform: 'win', phase: 'P0' })]
  assert.deepEqual(computeNext({ wps, status: {}, machine: 'win' }).ready.map((x) => x.id), ['W'])
  assert.deepEqual(computeNext({ wps, status: { W: { s: 'done' } }, machine: 'win' }).ready.map((x) => x.id), ['A'])
})

test('limit and args and text', () => {
  const wps = [wp('A'), wp('B'), wp('C')]
  const r = computeNext({ wps, status: {}, machine: 'mac', limit: 2 })
  assert.equal(r.ready.length, 2)
  assert.equal(r.total, 3)
  assert.match(formatText(r), /sẵn sàng 3 \(hiện 2\)/)
  assert.deepEqual(parseArgs(['--machine', 'win', '--json', '--limit=5']), { machine: 'win', json: true, limit: 5 })
})

test('skip closes a WP for phase and done checks', () => {
  const wps = [wp('A', { phase: 'P0', machine: 'both' }), wp('B', { phase: 'P1', machine: 'any' }), wp('C', { phase: 'P2', machine: 'mac' })]
  const status = { A: { win: { s: 'skip' }, mac: { s: 'skip' } }, B: { s: 'skip' } }
  assert.equal(isDone(status, wps[0]), true)
  assert.equal(isDone(status, wps[1]), true)
  assert.equal(currentPhase(wps, status, 'mac'), 2)
  assert.equal(currentPhase(wps, { ...status, A: { win: { s: 'skip' }, mac: { s: 'review' } } }, 'mac'), 0)
})
