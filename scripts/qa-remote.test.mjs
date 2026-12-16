import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { parseCargo, raiseMin, selftest, verdictHost, verdictRust } from './qa-remote.mjs'

const SCRIPT = fileURLToPath(new URL('./qa-remote.mjs', import.meta.url))

test('selftest cases all pass', () => {
  const bad = selftest().filter((r) => !r.ok)
  assert.deepEqual(bad, [])
})

test('0 matched tests is FAIL even with exit 0', () => {
  const tail = 'test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out'
  const v = verdictRust({ code: 0, tail, pkg: 'host-core', filter: 'remote::' })
  assert.equal(v.ok, false)
  assert.match(v.note, /0 test matched/)
})

test('parseCargo sums suites', () => {
  assert.deepEqual(parseCargo('test result: ok. 3 passed; 1 failed\ntest result: ok. 4 passed; 0 failed'), { suites: 2, pass: 7, fail: 1 })
})

test('host verdict: skip only is FAIL, real pass is OK', () => {
  assert.equal(verdictHost('pass 0  fail 0  flaky 0  skip 2', 0).ok, false)
  assert.equal(verdictHost('pass 2  fail 0  flaky 0  skip 0', 0).ok, true)
})

test('raiseMin never lowers', () => {
  assert.equal(raiseMin({ a: 9 }, { a: 1 }).changed, false)
  assert.deepEqual(raiseMin({ a: 9 }, { a: 12 }).next, { a: 12 })
})

test('cli --selftest exits 0, --help exits 0 and lists flags', () => {
  const a = spawnSync(process.execPath, [SCRIPT, '--selftest'], { encoding: 'utf8' })
  assert.equal(a.status, 0)
  assert.match(a.stdout, /qa-remote selftest: \d+ ok, 0 fail/)
  const h = spawnSync(process.execPath, [SCRIPT, '--help'], { encoding: 'utf8' })
  assert.equal(h.status, 0)
  for (const f of ['--only=', '--no-mobile', '--gradle', '--browsers=', '--no-build', '--rust-filter=', '--selftest']) assert.ok(h.stdout.includes(f), f)
})
