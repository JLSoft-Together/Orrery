import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
import { gateRank, parseArgs, resolvePlatform } from './args.mjs'
import { ExpectError, expect, expectRejects } from './assert.mjs'
import { applyRun, emptyLedger, quarantinedIds } from './flaky.mjs'
import { createIdleGuard, parseMacIdle } from './idle.mjs'
import { COLUMNS, renderTable, summarize } from './report.mjs'
import { SANDBOX_MARKER, createSandbox, isInsideTemp } from './sandbox.mjs'
import { selectScenarios } from './scenarios.mjs'

test('parseArgs', () => {
  const a = parseArgs(['--group', 'monitor', '--jobs=9', '--retry', '1', '--stub', 'a', '--only', 'b,c'])
  assert.equal(a.group, 'monitor')
  assert.equal(a.jobs, 4)
  assert.equal(a.retry, 1)
  assert.equal(a.stub, true)
  assert.deepEqual(a.only, ['b', 'c', 'a'])
  assert.equal(a.platform, 'auto')
  assert.throws(() => parseArgs(['--nope']))
  assert.throws(() => parseArgs(['--group']))
  assert.equal(parseArgs(['--retry', '5']).retry, 1)
})

test('platform and gate', () => {
  assert.equal(resolvePlatform('auto', 'win32'), 'win')
  assert.equal(resolvePlatform('auto', 'darwin'), 'mac')
  assert.equal(resolvePlatform('win', 'darwin'), 'win')
  assert.ok(gateRank('G2') < gateRank('G10'))
  assert.equal(gateRank('x'), Infinity)
})

test('sandbox creates marker, env, token and disposes', () => {
  const sb = createSandbox({ allowOsInput: true })
  assert.ok(existsSync(join(sb.dataDir, SANDBOX_MARKER)))
  assert.ok(isInsideTemp(sb.dataDir))
  assert.equal(sb.token.length, 64)
  assert.equal(sb.env.ORRERY_E2E_PORT, '0')
  assert.equal(sb.env.CCM_DATA_DIR, sb.dataDir)
  assert.equal(sb.env.ORRERY_E2E_ALLOW_OS_INPUT, '1')
  const sb2 = createSandbox()
  assert.equal(sb2.token === sb.token, false)
  sb2.dispose()
  sb.dispose()
  assert.equal(existsSync(sb.base), false)
  assert.equal(isInsideTemp(tmpdir()), false)
})

test('mac sandbox keeps secrets, home and the old profile inside the temp dir', () => {
  const mac = createSandbox({ platform: 'darwin' })
  for (const k of ['HOME', 'CFFIXED_USER_HOME', 'CCM_SHELL_WEBVIEW_DIR', 'CCM_ELECTRON_USER_DATA']) assert.ok(isInsideTemp(mac.env[k], mac.base), k)
  assert.notEqual(mac.env.CCM_KEYRING_SERVICE, 'Orrery')
  assert.ok(Number(mac.env.CCM_PORT) > 0)
  assert.equal(mac.env.CCM_E2E_DEVTOOLS, '1')
  assert.ok(mac.env.CCM_E2E_CDP_PORT)
  mac.dispose()
  const win = createSandbox({ platform: 'win32' })
  assert.equal(win.env.HOME, undefined)
  assert.equal(win.env.CCM_PORT, '0')
  win.dispose()
})

test('expect', async () => {
  expect(1).toBe(1)
  expect({ a: [1] }).toEqual({ a: [1] })
  expect('abc').toContain('b')
  expect(1).not.toBe(2)
  assert.throws(() => expect(1).toBe(2), ExpectError)
  assert.throws(() => expect(1).not.toBe(1), ExpectError)
  assert.throws(() => expect([1]).toHaveLength(2), ExpectError)
  const e = await expectRejects(Promise.reject(Object.assign(new Error('x'), { code: 'timeout' })), 'timeout')
  assert.equal(e.code, 'timeout')
  await assert.rejects(expectRejects(Promise.resolve(1)), ExpectError)
})

test('selectScenarios filters and skip reasons', () => {
  const all = [
    { id: 'a', group: 'g1', gate: 'G2', platforms: ['win', 'mac'] },
    { id: 'b', group: 'g1', gate: 'G4', platforms: ['mac'] },
    { id: 'c', group: 'g2', gate: 'G2', platforms: ['win', 'mac'] },
    { id: 'd', group: 'g1', gate: 'G2', platforms: ['win', 'mac'] },
  ]
  const r = selectScenarios(all, { group: 'g1', gate: 'G3', platform: 'win', quarantined: new Set(['d']) })
  assert.deepEqual(r.run.map((s) => s.id), ['a'])
  assert.equal(r.skipped.length, 1)
  assert.match(r.skipped[0].reason, /quarantine/)
  const r2 = selectScenarios(all, { group: 'g1', platform: 'win' })
  assert.match(r2.skipped.find((s) => s.id === 'b').reason, /platform win/)
  assert.deepEqual(selectScenarios(all, { only: ['c'], platform: 'mac' }).run.map((s) => s.id), ['c'])
  assert.equal(selectScenarios(all, { platform: 'win', stub: true }).run.length, 4)
})

test('flaky ledger: quarantine after 2 consecutive, rate gate, ratchet', () => {
  const t = Date.parse('2026-12-09T00:00:00Z')
  const flakyRes = [{ id: 'x', group: 'g', status: 'flaky' }, ...Array.from({ length: 9 }, (_, i) => ({ id: `p${i}`, group: 'g', status: 'pass' }))]
  const r1 = applyRun(emptyLedger(), flakyRes, t)
  assert.equal(r1.ledger.entries.x.consecutive, 1)
  assert.deepEqual(r1.overRate, ['g'])
  assert.equal(r1.blocked, true)
  assert.equal(quarantinedIds(r1.ledger, t).size, 0)
  const r2 = applyRun(r1.ledger, flakyRes, t + 1000)
  assert.ok(quarantinedIds(r2.ledger, t + 2000).has('x'))
  assert.equal(quarantinedIds(r2.ledger, t + 15 * 86400000).size, 0)
  const clean = Array.from({ length: 100 }, (_, i) => ({ id: `q${i}`, group: 'g', status: 'pass' }))
  const r3 = applyRun({ max: 0, entries: {} }, [...clean, { id: 'y', group: 'g', status: 'flaky' }], t)
  assert.equal(r3.rates.g < 0.02, true)
  assert.equal(r3.ratchetBroken, true)
  const r4 = applyRun(r1.ledger, [{ id: 'x', group: 'g', status: 'pass' }], t)
  assert.equal(r4.ledger.entries.x, undefined)
  assert.equal(r4.ledger.max, 0)
})

test('idle guard', () => {
  assert.equal(parseMacIdle('"HIDIdleTime" = 61000000000'), 61)
  assert.equal(createIdleGuard({ probe: () => 61 }).ok(), true)
  assert.equal(createIdleGuard({ probe: () => 5 }).ok(), false)
  assert.equal(createIdleGuard({ probe: () => null }).ok(), false)
})

test('report table has all columns and summary', () => {
  const rows = [
    { id: 'a', group: 'g', gate: 'G2', status: 'pass', ms: 5, budgetMs: 100, attempts: 1 },
    { id: 'b', group: 'g', gate: 'G2', status: 'skip', ms: 0, budgetMs: 100, attempts: 1, reason: 'why' },
  ]
  const t = renderTable(rows)
  for (const c of COLUMNS) assert.ok(t.split('\n')[0].includes(c))
  assert.deepEqual(summarize(rows), { pass: 1, fail: 0, flaky: 0, skip: 1 })
  assert.ok(readFileSync(new URL('./report.mjs', import.meta.url), 'utf8').length > 0)
})
