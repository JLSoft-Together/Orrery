import { describe, expect, it } from 'vitest'
import { burnLabel, etaSummaryOf, summarizeEta, windowEta } from './quotaEta'

const NOW = Date.parse('2026-12-07T10:00:00Z')
const MIN = 60_000
const at = (minAgo: number, pct: number) => ({ at: NOW - minAgo * MIN, pct })

describe('windowEta', () => {
  it('has no data with fewer than 2 samples or under the minimum span', () => {
    expect(windowEta([], NOW, null).reason).toBe('nodata')
    expect(windowEta([at(0, 50)], NOW, null).reason).toBe('nodata')
    expect(windowEta([at(10, 40), at(0, 50)], NOW, null).reason).toBe('nodata')
  })

  it('ignores samples older than 60 minutes', () => {
    expect(windowEta([at(90, 10), at(80, 20), at(5, 50)], NOW, null).reason).toBe('nodata')
  })

  it('projects the time to 100 percent from the last 60 minutes', () => {
    const r = windowEta([at(60, 40), at(0, 70)], NOW, null)
    expect(r.reason).toBe('ok')
    expect(r.perHour).toBeCloseTo(30)
    expect(r.etaMs).toBeCloseTo(60 * MIN)
  })

  it('counts the time since the last sample', () => {
    const r = windowEta([at(50, 40), at(20, 70)], NOW, null)
    expect(r.perHour).toBeCloseTo(60)
    expect(r.etaMs).toBeCloseTo(10 * MIN)
  })

  it('reports zero speed without an ETA', () => {
    const r = windowEta([at(40, 30), at(0, 30)], NOW, null)
    expect(r).toEqual({ perHour: 0, etaMs: null, reason: 'idle' })
  })

  it('treats a small drop as zero speed, never negative', () => {
    expect(windowEta([at(40, 31), at(0, 30)], NOW, null).perHour).toBe(0)
  })

  it('reports a window already at the limit', () => {
    const r = windowEta([at(40, 80), at(0, 100)], NOW, NOW + 3_600_000)
    expect(r.reason).toBe('limit')
    expect(r.etaMs).toBeNull()
  })

  it('hides the ETA when the window resets first', () => {
    const r = windowEta([at(60, 40), at(0, 50)], NOW, NOW + 60 * MIN)
    expect(r.reason).toBe('reset')
    expect(r.etaMs).toBeNull()
    expect(r.perHour).toBeCloseTo(10)
  })

  it('accepts a clock that lags the newest sample', () => {
    const r = windowEta([at(50, 40), at(-0.5, 70)], NOW, null)
    expect(r.reason).toBe('ok')
  })

  it('keeps the ETA when no reset time is known', () => {
    expect(windowEta([at(60, 40), at(0, 50)], NOW, null).reason).toBe('ok')
  })
})

describe('summarizeEta', () => {
  it('is no data when every window lacks data', () => {
    expect(summarizeEta([null, { perHour: null, etaMs: null, reason: 'nodata' }])).toEqual({ perHour: null, etaMs: null, noData: true })
  })

  it('takes the earliest ETA', () => {
    const s = summarizeEta([
      { perHour: 5, etaMs: 5 * 3_600_000, reason: 'ok' },
      { perHour: 20, etaMs: 2 * 3_600_000, reason: 'ok' },
    ])
    expect(s).toEqual({ perHour: 20, etaMs: 2 * 3_600_000, noData: false })
  })

  it('keeps the burn rate when no window will hit the limit', () => {
    expect(summarizeEta([{ perHour: 0, etaMs: null, reason: 'idle' }])).toEqual({ perHour: 0, etaMs: null, noData: false })
  })

  it('combines two windows from samples', () => {
    const s = etaSummaryOf({ samples: [at(60, 10), at(0, 40)], resetsAt: null }, null, NOW)
    expect(s.noData).toBe(false)
    expect(s.perHour).toBeCloseTo(30)
  })
})

describe('burnLabel', () => {
  it('keeps one decimal under 10 percent an hour', () => {
    expect(burnLabel(9.04)).toBe('9%')
    expect(burnLabel(2.46)).toBe('2.5%')
    expect(burnLabel(31.4)).toBe('31%')
  })
})
