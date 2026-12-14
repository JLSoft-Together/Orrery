import { describe, expect, it } from 'vitest'
import type { InboxItem } from './inbox'
import { WAIT_KEEP_DAYS, WAIT_TICK_MAX_MS, accrueWait, dayKey, dayTotals, formatWaitMs, oldestWait, parseWaitDays, pruneWaitDays, waitMinutes, waitQueue } from './waitQueue'

const item = (id: string, reason: InboxItem['reason'], since?: string): InboxItem => ({ id, reason, paneKey: `p-${id}`, ...(since ? { since } : {}), stamp: `${reason}|${id}` })
const src = (i: InboxItem) => ({ project: `proj-${i.id}`, question: `q-${i.id}` })

describe('waitQueue', () => {
  it('keeps only waiting reasons and sorts oldest first, unknown age last', () => {
    const rows = waitQueue(
      [item('b', 'question', '2026-12-15T10:05:00Z'), item('x', 'failed', '2026-12-15T09:00:00Z'), item('c', 'permission'), item('a', 'menu', '2026-12-15T10:00:00Z'), item('d', 'done', '2026-12-15T08:00:00Z')],
      src,
    )
    expect(rows.map((r) => r.id)).toEqual(['a', 'b', 'c'])
    expect(rows[2]!.since).toBeNull()
    expect(oldestWait(rows)?.id).toBe('a')
  })

  it('drops items the source cannot resolve', () => {
    expect(waitQueue([item('a', 'question', '2026-12-15T10:00:00Z')], () => null)).toEqual([])
    expect(oldestWait([])).toBeNull()
  })

  it('counts whole minutes waited', () => {
    expect(waitMinutes(1_000, 1_000 + 190_000)).toBe(3)
    expect(waitMinutes(5_000, 1_000)).toBe(0)
    expect(waitMinutes(null, 1_000)).toBeNull()
  })

  it('formats waited time', () => {
    expect(formatWaitMs(0)).toBe('0m')
    expect(formatWaitMs(7 * 60_000)).toBe('7m')
    expect(formatWaitMs(83 * 60_000)).toBe('1h 23m')
  })
})

describe('accrueWait', () => {
  const t0 = new Date(2026, 11, 15, 10, 0, 0).getTime()

  it('adds the elapsed time once per project even with several panes', () => {
    const next = accrueWait({}, t0, t0 + 10_000, ['app', 'app', 'web', ''])
    expect(next[dayKey(t0)]).toEqual({ app: 10_000, web: 10_000 })
  })

  it('ignores gaps longer than the tick max and idle ticks', () => {
    expect(accrueWait({}, t0, t0 + 3_600_000, ['app'])[dayKey(t0)]).toEqual({ app: WAIT_TICK_MAX_MS })
    const days = { '2026-12-15': { app: 1 } }
    expect(accrueWait(days, t0, t0, ['app'])).toBe(days)
    expect(accrueWait(days, t0, t0 + 1000, [])).toBe(days)
    expect(accrueWait(days, t0 + 1000, t0, ['app'])).toBe(days)
  })

  it('keeps 14 days', () => {
    const days: Record<string, Record<string, number>> = {}
    for (let i = 0; i < 20; i++) days[dayKey(t0 - i * 86_400_000)] = { app: 1 }
    expect(Object.keys(pruneWaitDays(days, t0))).toHaveLength(WAIT_KEEP_DAYS)
    expect(Object.keys(accrueWait(days, t0, t0 + 1000, ['app']))).toHaveLength(WAIT_KEEP_DAYS)
  })

  it('totals a day by project, biggest first, hiding under a minute', () => {
    const days = { '2026-12-15': { a: 120_000, b: 600_000, c: 30_000 } }
    expect(dayTotals(days, '2026-12-15')).toEqual([
      { project: 'b', ms: 600_000 },
      { project: 'a', ms: 120_000 },
    ])
    expect(dayTotals(days, '2026-12-14')).toEqual([])
  })
})

describe('parseWaitDays', () => {
  const now = new Date(2026, 11, 15, 12).getTime()

  it('rejects junk and keeps valid recent days', () => {
    expect(parseWaitDays(null, now)).toEqual({})
    expect(parseWaitDays([], now)).toEqual({})
    expect(parseWaitDays({ bad: { a: 1 }, '2026-12-15': { a: 5, b: -1, c: 'x', d: Infinity }, '2020-01-01': { a: 5 } }, now)).toEqual({ '2026-12-15': { a: 5 } })
  })
})
