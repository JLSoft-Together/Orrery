import test from 'node:test'
import assert from 'node:assert/strict'
import { COLUMNS, analyze, classify, descendants, e2eOwned, groupOf, isDone, jobsFor, listScripts, parseArgs, parseCsv, resultOf, toCsv } from './e2e-baseline.mjs'
import { inDirWin, isOrreryWin, parseCim, winLeakPids } from './lib/e2e-baseline-win.mjs'

test('list excludes helpers', () => {
  const l = listScripts()
  for (const h of ['cdp', 'run', 'ui-gen']) assert.ok(!l.includes(h))
  assert.ok(l.includes('v103-polish'))
})

test('classify marks Tauri-only as no', () => {
  for (const n of ['desktop-only', 'csp', 'window-restore', 'v111q-launch-argv']) assert.equal(classify(n).applies, 'no', n)
  for (const n of ['split', 'v25', 'tier2', 'extensions', 'push', 'split-diff', 'v70-tools']) assert.equal(classify(n).applies, 'yes', n)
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

test('parseCim handles array, single object, null command line and empty', () => {
  assert.deepEqual(parseCim(''), [])
  const one = parseCim('{"pid":5,"ppid":1,"name":"Orrery.exe","cmd":null,"created":1700}')
  assert.deepEqual(one, [{ pid: 5, ppid: 1, name: 'Orrery.exe', cmd: '', exe: '', created: 1700 }])
  assert.equal(parseCim('[{"pid":1,"ppid":0,"name":"a","cmd":"x","created":0},{"pid":2,"ppid":1,"name":"b","cmd":"y","created":1}]').length, 2)
})

test('winLeakPids picks only run-owned processes and never kept pids', () => {
  const out = 'C:\\Temp\\ccm-e2e-baseline\\slot0'
  const procs = [
    { pid: 100, ppid: 1, name: 'Orrery.exe', cmd: '', created: 10 },
    { pid: 101, ppid: 100, name: 'orrery-core.exe', cmd: '', created: 11 },
    { pid: 200, ppid: 50, name: 'node.exe', cmd: 'node v1.cjs', created: 1000 },
    { pid: 201, ppid: 200, name: 'Orrery.exe', cmd: '', created: 1001 },
    { pid: 202, ppid: 201, name: 'orrery-core.exe', cmd: '', created: 1002 },
    { pid: 300, ppid: 9999, name: 'orrery-core.exe', cmd: '', exe: 'C:/Apps/Orrery/orrery-core.exe', created: 1500 },
    { pid: 301, ppid: 300, name: 'msedgewebview2.exe', cmd: '--user-data-dir=C:/Temp/ccm-e2e-baseline/slot0/run/ud', created: 1501 },
    { pid: 400, ppid: 9999, name: 'orrery-core.exe', cmd: '', created: 5 },
    { pid: 401, ppid: 50, name: 'msedgewebview2.exe', cmd: '--user-data-dir=C:\\Users\\a\\AppData\\Orrery', created: 1000 },
  ]
  const keep = new Set([100, 101])
  const got = winLeakPids(procs, { keep, rootPid: 200, out, self: 999, startMs: 900, exeDir: 'C:/Apps/Orrery' }).sort((a, b) => a - b)
  assert.deepEqual(got, [200, 201, 202, 300, 301])
  const noRoot = winLeakPids(procs, { keep, rootPid: 0, out, self: 999, startMs: 900, exeDir: 'C:/Apps/Orrery' }).sort((a, b) => a - b)
  assert.deepEqual(noRoot, [300, 301])
})

test('winLeakPids spares descendants of kept pids and foreign orphans outside the install dir', () => {
  const dir = 'C:\\Users\\a\\AppData\\Local\\Orrery'
  const procs = [
    { pid: 100, ppid: 1, name: 'Orrery.exe', cmd: '', exe: `${dir}\\Orrery.exe`, created: 10 },
    { pid: 150, ppid: 100, name: 'orrery-core.exe', cmd: '', exe: `${dir}\\orrery-core.exe`, created: 5000 },
    { pid: 500, ppid: 9999, name: 'orrery-core.exe', cmd: '', exe: 'F:\\work\\web\\Orrery\\apps\\core\\target\\debug\\orrery-core.exe', created: 5000 },
    { pid: 600, ppid: 9999, name: 'orrery-core.exe', cmd: '', exe: `${dir}\\orrery-core.exe`, created: 5000 },
  ]
  const got = winLeakPids(procs, { keep: new Set([100]), rootPid: 0, out: 'C:\\T\\ccm-e2e-baseline\\slot0', self: 1, startMs: 900, exeDir: dir })
  assert.deepEqual(got, [600])
  assert.equal(inDirWin(`${dir}\\x.exe`, dir), true)
  assert.equal(inDirWin(`${dir}2\\x.exe`, dir), false)
  assert.equal(inDirWin('', dir), false)
})

test('isOrreryWin matches orrery exes only', () => {
  for (const n of ['Orrery.exe', 'orrery-core.exe', 'orrery-shell.exe']) assert.equal(isOrreryWin(n), true, n)
  for (const n of ['node.exe', 'orrery.txt', 'myorrery.exe']) assert.equal(isOrreryWin(n), false, n)
})

test('e2eOwned matches only processes of an e2e run', () => {
  const out = '/tmp/x/ccm-e2e-baseline/slot0'
  assert.equal(e2eOwned(`/A/Orrery CCM_E2E_OUT=${out} HOME=/u`, out), true)
  assert.equal(e2eOwned('/A/Orrery CCM_DATA_DIR=/var/folders/a/T/ccm-e2e-v104g/run/data', out), true)
  assert.equal(e2eOwned('/A/Orrery CCM_DATA_DIR=/Users/jin/Library/ccm HOME=/u', out), false)
  assert.equal(e2eOwned('/A/Orrery HOME=/u', out), false)
})
