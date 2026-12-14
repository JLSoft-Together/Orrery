import { describe, expect, it } from 'vitest'
import { chipState, clampCostWarn, levelOf, reportedDayCost } from './sessionChip'

describe('session chip', () => {
  it('levels by threshold: yellow at 70%, red at the limit, off at 0', () => {
    expect(levelOf(100, 500)).toBe('ok')
    expect(levelOf(349_999, 500_000)).toBe('ok')
    expect(levelOf(350_000, 500_000)).toBe('warn')
    expect(levelOf(500_000, 500_000)).toBe('over')
    expect(levelOf(9e9, 0)).toBe('ok')
    expect(levelOf(5, Number.NaN)).toBe('ok')
  })

  it('shows nothing without a reliable number', () => {
    expect(chipState({ contextTokens: undefined, contextWarn: 500_000, costUsd: undefined, costWarn: 5 })).toBeNull()
    expect(chipState({ contextTokens: 0, contextWarn: 500_000, costUsd: Number.NaN, costWarn: 5 })).toBeNull()
    expect(chipState({ contextTokens: -1, contextWarn: 500_000, costUsd: -3, costWarn: 5 })).toBeNull()
  })

  it('takes the worst of context and cost and omits the missing part', () => {
    const a = chipState({ contextTokens: 100_000, contextWarn: 500_000, costUsd: 4, costWarn: 5 })!
    expect(a.level).toBe('warn')
    expect(a.context!.level).toBe('ok')
    expect(a.cost!.level).toBe('warn')
    const b = chipState({ contextTokens: 600_000, contextWarn: 500_000, costUsd: undefined, costWarn: 5 })!
    expect(b.level).toBe('over')
    expect(b.cost).toBeNull()
    const c = chipState({ contextTokens: undefined, contextWarn: 500_000, costUsd: 1.9, costWarn: 5 })!
    expect(c.level).toBe('ok')
    expect(c.context).toBeNull()
  })

  it('clamps the cost setting', () => {
    expect(clampCostWarn(Number.NaN)).toBe(5)
    expect(clampCostWarn(-2)).toBe(0)
    expect(clampCostWarn(1e9)).toBe(10_000)
    expect(clampCostWarn(2.555)).toBe(2.56)
  })

  it('sums only reported costs of the given local day', () => {
    const d = new Date(2026, 11, 14, 12).toISOString()
    const other = new Date(2026, 11, 13, 12).toISOString()
    const r = reportedDayCost([{ endedAt: d, costUsd: 1.5 }, { endedAt: d }, { endedAt: d, costUsd: 2 }, { endedAt: other, costUsd: 99 }, { endedAt: 'bad', costUsd: 5 }], '2026-12-14')
    expect(r).toEqual({ usd: 3.5, priced: 2, total: 3 })
  })
})
