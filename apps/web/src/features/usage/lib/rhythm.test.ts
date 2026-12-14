import { describe, expect, it } from 'vitest'
import type { SessionRecord } from '@ccm/shared'
import { cellKey, cellLabel, rhythmGrid, rhythmLevel, toRhythmSession } from './rhythm'

const at = (y: number, mo: number, d: number, h: number, mi = 0) => new Date(y, mo - 1, d, h, mi).toISOString()
const rec = (id: string, start: string | undefined, mins: number, extra: Partial<SessionRecord> = {}): SessionRecord => ({
  id,
  title: id,
  startedAt: start,
  endedAt: start && Number.isFinite(Date.parse(start)) ? new Date(Date.parse(start) + mins * 60_000).toISOString() : at(2026, 12, 1, 0),
  inputTokens: 0,
  outputTokens: 0,
  cacheReadTokens: 0,
  subagents: 0,
  ...extra,
})

describe('rhythm grid', () => {
  const monday23 = at(2026, 12, 14, 23)
  const sunday0 = at(2026, 12, 13, 0, 10)

  it('buckets by Monday-first weekday and local hour', () => {
    const g = rhythmGrid([rec('a', monday23, 30), rec('b', monday23, 10), rec('c', sunday0, 5)], false)
    expect(g.counts[0]![23]).toBe(2)
    expect(g.counts[6]![0]).toBe(1)
    expect(g.total).toBe(3)
    expect(g.max).toBe(2)
    expect(g.peakHour).toBe(23)
    expect(g.peakCell).toEqual({ weekday: 0, hour: 23 })
    expect(g.cells[cellKey(0, 23)]!.map((s) => s.id).sort()).toEqual(['a', 'b'])
  })

  it('hides sessions under 2 minutes only when asked and counts them', () => {
    const list = [rec('short', monday23, 1), rec('edge', monday23, 2), rec('long', monday23, 40)]
    expect(rhythmGrid(list, false).total).toBe(3)
    const g = rhythmGrid(list, true)
    expect(g.total).toBe(2)
    expect(g.hidden).toBe(1)
  })

  it('skips records without a usable start and never invents numbers', () => {
    const g = rhythmGrid([rec('x', undefined, 5), rec('y', 'nope', 5)], false)
    expect(g.total).toBe(0)
    expect(g.skipped).toBe(2)
    expect(g.peakHour).toBeNull()
    expect(g.peakCell).toBeNull()
  })

  it('keeps cost only when finite', () => {
    expect(toRhythmSession(rec('a', monday23, 5, { costUsd: 1.5 }))!.costUsd).toBe(1.5)
    expect(toRhythmSession(rec('a', monday23, 5))!.costUsd).toBeUndefined()
    expect(toRhythmSession(rec('a', monday23, 5, { costUsd: Number.NaN }))!.costUsd).toBeUndefined()
  })

  it('levels and labels', () => {
    expect(rhythmLevel(0, 10)).toBe(0)
    expect(rhythmLevel(1, 10)).toBe(1)
    expect(rhythmLevel(10, 10)).toBe(4)
    expect(cellLabel(0)).toBe('')
    expect(cellLabel(150)).toBe('99+')
  })
})
