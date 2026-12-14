import { describe, expect, it } from 'vitest'
import {
  canSleepPane,
  estimateXtermMb,
  HEAVY_PANES,
  HEAVY_RAM_PCT,
  HEAVY_SESSION_BYTES,
  heavyReasons,
  idleFor,
  LEAN_SCROLLBACK,
  rankSleepRows,
  sleepSavedMb,
  suggestKeys,
  SUGGEST_IDLE_MS,
  termScrollback,
  type SleepRow,
} from './heavyLoad'
import { TERM_SCROLLBACK } from './termBuffer'

const row = (key: string, over: Partial<SleepRow> = {}): SleepRow => ({ key, ramBytes: null, idleSinceMs: null, asleep: false, lean: false, sleepable: true, ...over })

describe('heavyReasons', () => {
  it('stays quiet below every threshold', () => {
    expect(heavyReasons({ ramPct: HEAVY_RAM_PCT - 1, ptyCount: HEAVY_PANES, sessionBytes: HEAVY_SESSION_BYTES - 1 })).toEqual([])
    expect(heavyReasons({ ramPct: null, ptyCount: 0, sessionBytes: null })).toEqual([])
  })

  it('names each reason that applies', () => {
    expect(heavyReasons({ ramPct: HEAVY_RAM_PCT, ptyCount: 1, sessionBytes: null })).toEqual(['ram'])
    expect(heavyReasons({ ramPct: null, ptyCount: HEAVY_PANES + 1, sessionBytes: null })).toEqual(['panes'])
    expect(heavyReasons({ ramPct: 90, ptyCount: 20, sessionBytes: HEAVY_SESSION_BYTES })).toEqual(['ram', 'panes', 'sessions'])
  })
})

describe('scrollback and estimates', () => {
  it('lean scrollback is smaller than the default', () => {
    expect(termScrollback(false)).toBe(TERM_SCROLLBACK)
    expect(termScrollback(true)).toBe(LEAN_SCROLLBACK)
    expect(LEAN_SCROLLBACK).toBeLessThan(TERM_SCROLLBACK)
  })

  it('a renderer and a longer scrollback both cost more', () => {
    expect(estimateXtermMb(false, true)).toBeGreaterThan(estimateXtermMb(false, false))
    expect(estimateXtermMb(false, false)).toBeGreaterThan(estimateXtermMb(true, false))
    expect(estimateXtermMb(true, false)).toBeGreaterThanOrEqual(1)
  })
})

describe('canSleepPane', () => {
  it('only running panes with nothing queued', () => {
    expect(canSleepPane({ state: 'running' })).toBe(true)
    expect(canSleepPane({ state: 'exited' })).toBe(false)
    expect(canSleepPane({ state: 'parked' })).toBe(false)
    expect(canSleepPane({ state: 'running', prefill: 'x' })).toBe(false)
    expect(canSleepPane({ state: 'running', pendingCommand: 'ls' })).toBe(false)
    expect(canSleepPane({ state: 'running', openTicket: 't' })).toBe(false)
    expect(canSleepPane({ state: 'running', typeKeys: '1' })).toBe(false)
  })
})

describe('rankSleepRows', () => {
  it('RAM first, then longest idle, asleep rows last, input untouched', () => {
    const rows = [row('a', { ramBytes: 100, idleSinceMs: 5 }), row('b', { ramBytes: 900, idleSinceMs: 9 }), row('c', { ramBytes: 100, idleSinceMs: 1 }), row('d', { ramBytes: 5000, asleep: true }), row('e', { ramBytes: null })]
    const out = rankSleepRows(rows).map((r) => r.key)
    expect(out).toEqual(['b', 'c', 'a', 'e', 'd'])
    expect(rows.map((r) => r.key)).toEqual(['a', 'b', 'c', 'd', 'e'])
  })

  it('a busy pane (no idle time) ranks after an idle one of equal RAM', () => {
    const out = rankSleepRows([row('busy', { ramBytes: 10 }), row('idle', { ramBytes: 10, idleSinceMs: 1 })]).map((r) => r.key)
    expect(out).toEqual(['idle', 'busy'])
  })
})

describe('suggestions and savings', () => {
  const NOW = 10_000_000
  it('suggests only sleepable panes idle long enough', () => {
    const rows = [
      row('long', { idleSinceMs: NOW - SUGGEST_IDLE_MS }),
      row('short', { idleSinceMs: NOW - SUGGEST_IDLE_MS + 1 }),
      row('busy'),
      row('asleep', { idleSinceMs: 0, asleep: true }),
      row('locked', { idleSinceMs: 0, sleepable: false }),
    ]
    expect(suggestKeys(rows, NOW)).toEqual(['long'])
  })

  it('idleFor never goes negative and keeps null for busy', () => {
    expect(idleFor({ idleSinceMs: null }, NOW)).toBeNull()
    expect(idleFor({ idleSinceMs: NOW + 5 }, NOW)).toBe(0)
  })

  it('sums the estimate for picked sleepable awake rows only', () => {
    const rows = [row('a'), row('b', { lean: true }), row('c', { asleep: true }), row('d', { sleepable: false })]
    const all = new Set(['a', 'b', 'c', 'd'])
    expect(sleepSavedMb(rows, all)).toBe(estimateXtermMb(false, true) + estimateXtermMb(true, true))
    expect(sleepSavedMb(rows, new Set())).toBe(0)
  })
})
