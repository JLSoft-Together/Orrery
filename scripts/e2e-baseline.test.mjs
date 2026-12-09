import test from 'node:test'
import assert from 'node:assert/strict'
import { COLUMNS, analyze, classify, descendants, e2eOwned, groupOf, isDone, jobsFor, listScripts, parseArgs, parseCsv, resultOf, toCsv } from './e2e-baseline.mjs'

test('list excludes helpers', () => {
  const l = listScripts()
  for (const h of ['cdp', 'run', 'ui-gen']) assert.ok(!l.includes(h))
  assert.ok(l.includes('v103-polish'))
})

test('classify marks Tauri-only and classic-only as no', () => {
  for (const n of ['desktop-only', 'csp', 'window-restore', 'v111q-launch-argv', 'v25', 'tier2', 'extensions', 'push', 'split-diff', 'v70-tools']) assert.equal(classify(n).applies, 'no', n)
  assert.equal(classify('split').applies, 'yes')
})

test('v103-polish is its own group, not disk', () => {
  assert.equal(groupOf('v103-polish'), 'polish')
  assert.equal(groupOf('v101-snap'), 'disk')
  assert.equal(groupOf('v103-explorer'), 'v103')
})

test('analyze', () => {
  assert.equal(analyze('PASS a\nPASS b\n', 0, false).status, 'pass')
  assert.equal(analyze('PASS a\nFAIL b detail\n', 0, false).status, 'fail')
  assert.equal(analyze('PASS a\n', 1, false).status, 'fail')
  assert.equal(analyze('', 0, false).note, 'no PASS line')
  assert.equal(analyze('PASS a\n', 0, true).note, 'timeout')
})

test('resultOf', () => {
  assert.equal(resultOf(['pass', 'pass', 'pass']), 'pass')
  assert.equal(resultOf(['fail', 'fail', 'fail']), 'fail')
  assert.equal(resultOf(['pass', 'fail', 'pass']), 'flaky')
  assert.equal(resultOf(['pass', 'pass', '']), '')
})

test('csv roundtrip keeps columns and quoting', () => {
  const rows = [{ script: 'split', runs: ['pass', 'fail', 'pass'], note: 'FAIL "x", y' }, { script: 'csp', runs: ['pass', 'pass', 'pass'], note: '' }]
  const text = toCsv(rows)
  assert.equal(text.split('\n')[0], COLUMNS.join(','))
  const back = parseCsv(text)
  assert.deepEqual(back.map((r) => r.script), ['split', 'csp'])
  assert.equal(back[0].note, 'FAIL "x", y')
  assert.equal(back[1].note, '')
  assert.ok(isDone(back[0]))
  assert.ok(text.includes('csp,pass,pass,pass,pass,no,'))
})

test('resume sees partial rows as not done', () => {
  assert.equal(isDone({ script: 'a', runs: ['pass', '', ''] }), false)
  assert.equal(isDone(undefined), false)
})

test('parseArgs and jobsFor', () => {
  const o = parseArgs(['--only', 'a,b', '--jobs=2', '--resume', '--dry'])
  assert.deepEqual(o.only, ['a', 'b'])
  assert.equal(o.jobs, 2)
  assert.ok(o.resume && o.dry)
  assert.throws(() => parseArgs(['--nope']))
  assert.equal(jobsFor(null, { JIN_MAX_THREADS: '9' }, 10), 3)
  assert.equal(jobsFor(null, { JIN_MAX_THREADS: '4' }, 10), 1)
  assert.equal(jobsFor(8, { JIN_MAX_THREADS: '2' }, 10), 2)
})

test('descendants walks the tree', () => {
  const procs = [{ pid: 2, ppid: 1 }, { pid: 3, ppid: 2 }, { pid: 4, ppid: 3 }, { pid: 5, ppid: 9 }]
  assert.deepEqual(descendants(procs, 2).sort(), [3, 4])
})

test('e2eOwned matches only processes of an e2e run', () => {
  const out = '/tmp/x/ccm-e2e-baseline/slot0'
  assert.equal(e2eOwned(`/A/Orrery CCM_E2E_OUT=${out} HOME=/u`, out), true)
  assert.equal(e2eOwned('/A/Orrery CCM_DATA_DIR=/var/folders/a/T/ccm-e2e-v104g/run/data', out), true)
  assert.equal(e2eOwned('/A/Orrery CCM_DATA_DIR=/Users/jin/Library/ccm HOME=/u', out), false)
  assert.equal(e2eOwned('/A/Orrery HOME=/u', out), false)
})
