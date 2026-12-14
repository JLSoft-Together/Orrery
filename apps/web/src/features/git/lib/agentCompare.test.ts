import { describe, expect, it } from 'vitest'
import {
  buildRows,
  comparable,
  elapsedOf,
  pickWinner,
  readTestPref,
  sideStat,
  spanText,
  sumTokens,
  testOutcome,
  trimLog,
  worktreeOf,
  writeTestPref,
  TEST_STORE_KEY,
  TEST_STORE_MAX,
  type SideFacts,
  type TestOutcome,
} from './agentCompare'

const stat = (added: number, removed: number, ahead = 1, uncommitted: number | null = 0) => ({ files: 2, added, removed, ahead, merged: false, uncommitted })
const pass: TestOutcome = { state: 'pass', code: 0, ms: 10, log: '' }
const fail: TestOutcome = { state: 'fail', code: 1, ms: 10, log: '' }
const side = (key: string, over: Partial<SideFacts> = {}): SideFacts => ({ key, stat: stat(10, 2), elapsedMs: 1000, tokens: null, costUsd: null, test: null, ...over })

describe('comparable', () => {
  const agent = (key: string, preset = 'claude') => ({ key, preset })
  it('needs 2 or 3 Claude / Codex terminal panes', () => {
    expect(comparable([agent('a')])).toBe(false)
    expect(comparable([agent('a'), agent('b', 'codex')])).toBe(true)
    expect(comparable([agent('a'), agent('b'), agent('c'), agent('d')])).toBe(false)
    expect(comparable([agent('a'), agent('b', 'shell')])).toBe(false)
    expect(comparable([agent('a'), { key: 'b', preset: 'shell', agent: 'codex' }])).toBe(true)
    expect(comparable([agent('a'), { key: 'b', preset: 'claude', kind: 'browser' }])).toBe(false)
  })
})

describe('worktreeOf', () => {
  const list = [
    { path: '/r/app', branch: 'main', main: true, prunable: false },
    { path: '/r/app-wt/feat', branch: 'feat', main: false, prunable: false },
    { path: '/r/app-wt/gone', branch: 'gone', main: false, prunable: true },
  ]
  it('picks the longest linked worktree holding the folder', () => {
    expect(worktreeOf('/r/app-wt/feat/src', list)?.branch).toBe('feat')
  })
  it('main checkout, prunable or outside give null', () => {
    expect(worktreeOf('/r/app/src', list)).toBeNull()
    expect(worktreeOf('/r/app-wt/gone', list)).toBeNull()
    expect(worktreeOf('/elsewhere', list)).toBeNull()
    expect(worktreeOf(undefined, list)).toBeNull()
  })
})

describe('sideStat', () => {
  it('reads the compare reply and clamps bad numbers', () => {
    expect(sideStat({ ok: true, files: 3, added: 40, removed: 5, ahead: 2, merged: false }, 1)).toEqual({ files: 3, added: 40, removed: 5, ahead: 2, merged: false, uncommitted: 1 })
    expect(sideStat({ ok: true, files: -1, added: Number.NaN, ahead: 1.7 }, null)).toEqual({ files: 0, added: 0, removed: 0, ahead: 1, merged: false, uncommitted: null })
  })
  it('a failed compare has no stat', () => {
    expect(sideStat({ ok: false }, 3)).toBeNull()
    expect(sideStat(null, 3)).toBeNull()
  })
})

describe('elapsedOf / sumTokens', () => {
  it('elapsed needs both ends in order', () => {
    expect(elapsedOf('2026-12-15T10:00:00Z', '2026-12-15T10:05:00Z')).toBe(300_000)
    expect(elapsedOf(undefined, '2026-12-15T10:05:00Z')).toBeNull()
    expect(elapsedOf('2026-12-15T10:05:00Z', '2026-12-15T10:00:00Z')).toBeNull()
  })
  it('tokens only from agents that report them', () => {
    expect(sumTokens([])).toBeNull()
    expect(sumTokens([{ inputTokens: 5 }])).toBeNull()
    expect(sumTokens([{ totalTokens: 9, inputTokens: 5, outputTokens: 4 }, { inputTokens: 100 }])).toBe(9)
  })
})

describe('buildRows', () => {
  it('marks the single lowest time / tokens / cost and the only pass', () => {
    const rows = buildRows([side('a', { elapsedMs: 500, costUsd: 0.4, test: pass }), side('b', { elapsedMs: 900, costUsd: null, test: fail })])
    const row = (id: string) => rows.find((r) => r.id === id)!.cells
    expect(row('time').map((c) => c.best)).toEqual([true, false])
    expect(row('cost').map((c) => c.best)).toEqual([false, false])
    expect(row('tokens').map((c) => c.value)).toEqual([null, null])
    expect(row('test').map((c) => [c.value, c.best])).toEqual([[1, true], [0, false]])
    expect(row('lines').map((c) => c.value)).toEqual([12, 12])
  })
  it('ties are not best', () => {
    const rows = buildRows([side('a'), side('b')])
    expect(rows.find((r) => r.id === 'time')!.cells.every((c) => !c.best)).toBe(true)
  })
})

describe('pickWinner', () => {
  it('only the passing side wins when tests ran', () => {
    expect(pickWinner([side('a', { test: fail }), side('b', { test: pass })])).toEqual({ key: 'b', reason: 'onlyPass' })
  })
  it('no winner when every test failed', () => {
    expect(pickWinner([side('a', { test: fail }), side('b', { test: fail })])).toBeNull()
  })
  it('a side without changes never wins', () => {
    expect(pickWinner([side('a', { stat: stat(0, 0, 0, 0) }), side('b')])).toEqual({ key: 'b', reason: 'onlyChanges' })
    expect(pickWinner([side('a', { stat: null }), side('b', { stat: stat(0, 0, 0, null) })])).toBeNull()
  })
  it('uncommitted work counts as changes', () => {
    expect(pickWinner([side('a', { stat: stat(0, 0, 0, 3) }), side('b', { stat: stat(0, 0, 0, 0) })])).toEqual({ key: 'a', reason: 'onlyChanges' })
  })
  it('smaller diff, then faster, then cheaper', () => {
    expect(pickWinner([side('a', { stat: stat(50, 0) }), side('b', { stat: stat(5, 1) })])).toEqual({ key: 'b', reason: 'smaller' })
    expect(pickWinner([side('a', { elapsedMs: 10 }), side('b', { elapsedMs: 5 })])).toEqual({ key: 'b', reason: 'faster' })
    expect(pickWinner([side('a', { costUsd: 1 }), side('b', { costUsd: 0.5 })])).toEqual({ key: 'b', reason: 'cheaper' })
  })
  it('missing numbers skip that metric; a full tie has no winner', () => {
    expect(pickWinner([side('a', { elapsedMs: null, costUsd: 2 }), side('b', { elapsedMs: 1, costUsd: 1 })])).toEqual({ key: 'b', reason: 'cheaper' })
    expect(pickWinner([side('a'), side('b')])).toBeNull()
  })
  it('three sides: passing pool narrows first', () => {
    const w = pickWinner([side('a', { test: pass, stat: stat(30, 0) }), side('b', { test: fail, stat: stat(1, 0) }), side('c', { test: pass, stat: stat(10, 0) })])
    expect(w).toEqual({ key: 'c', reason: 'smaller' })
  })
})

describe('trimLog', () => {
  it('keeps the last lines, drops trailing blanks and control chars, cuts width', () => {
    const text = ['l1', 'l2', 'l3\u0007', '', '  '].join('\r\n')
    expect(trimLog(text, 2)).toBe('l2\nl3')
    expect(trimLog('x'.repeat(300), 5, 10)).toBe('x'.repeat(10))
  })
  it('masks secrets and user paths', () => {
    const out = trimLog('API_KEY=abcd1234secretvalue\nat /Users/jin/app/test.ts\ntoken ghp_abcdefghijklmnopqrstuvwxyz0123')
    expect(out).not.toContain('abcd1234secretvalue')
    expect(out).not.toContain('/Users/jin/')
    expect(out).not.toContain('ghp_abcdefghijklmnopqrstuvwxyz0123')
  })
})

describe('testOutcome', () => {
  it('maps exit code, timeout, stop and a lost pane', () => {
    expect(testOutcome({ code: 0, ms: 42 }, 'done', 0, 100, '')).toMatchObject({ state: 'pass', code: 0, ms: 42 })
    expect(testOutcome({ code: 2 }, 'done', 0, 100, 'log')).toEqual({ state: 'fail', code: 2, ms: 100, log: 'log' })
    expect(testOutcome(null, 'timeout', 0, 600, '')).toMatchObject({ state: 'timeout', code: null, ms: 600 })
    expect(testOutcome(null, 'stopped', 0, 5, '')).toMatchObject({ state: 'stopped', code: null })
    expect(testOutcome(null, 'done', 0, 5, '')).toMatchObject({ state: 'lost', code: null })
  })
})

describe('spanText', () => {
  it('formats seconds, minutes and hours', () => {
    expect(spanText(12_400)).toBe('12s')
    expect(spanText(187_000)).toBe('3m 07s')
    expect(spanText(3_900_000)).toBe('1h 05m')
    expect(spanText(-5)).toBe('0s')
  })
})

describe('test command per project', () => {
  it('round-trips by repo key and keeps a valid timeout', () => {
    const raw = writeTestPref(null, 'C:\\Repo\\App\\', { cmd: 'npm test\n-- --run', timeoutMin: 30 }, 1)
    expect(readTestPref(raw, 'c:/repo/app')).toEqual({ cmd: 'npm test -- --run', timeoutMin: 30 })
    expect(readTestPref(raw, '/other')).toEqual({ cmd: '', timeoutMin: 10 })
  })
  it('bad data, old version or odd timeout fall back to defaults', () => {
    expect(readTestPref('not json', '/a')).toEqual({ cmd: '', timeoutMin: 10 })
    expect(readTestPref(JSON.stringify({ v: 0, map: { '\\a': { cmd: 'x', timeoutMin: 5 } } }), '/a').cmd).toBe('')
    const raw = writeTestPref(null, '/a', { cmd: 'x', timeoutMin: 7 }, 1)
    expect(readTestPref(raw, '/a').timeoutMin).toBe(10)
  })
  it('keeps at most the newest entries', () => {
    let raw: string | null = null
    for (let i = 0; i < TEST_STORE_MAX + 5; i++) raw = writeTestPref(raw, `/p${i}`, { cmd: `t${i}`, timeoutMin: 5 }, i)
    const map = JSON.parse(raw!).map as Record<string, unknown>
    expect(Object.keys(map)).toHaveLength(TEST_STORE_MAX)
    expect(readTestPref(raw, '/p0').cmd).toBe('')
    expect(readTestPref(raw, `/p${TEST_STORE_MAX + 4}`).cmd).toBe(`t${TEST_STORE_MAX + 4}`)
    expect(TEST_STORE_KEY).toMatch(/\.v1$/)
  })
})
