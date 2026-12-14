import { describe, expect, it } from 'vitest'
import { groupSlots, slotCap, slotLevel, slotPct, slotTip } from './slots'

const GB = 1024 ** 3

describe('slotCap', () => {
  it('matches limits.mjs for 10 cores and 24 GB', () => {
    expect(slotCap(10, 24 * GB)).toBe(4)
  })
  it('is bound by memory', () => {
    expect(slotCap(20, 8 * GB)).toBe(3)
  })
  it('never exceeds 6 and never below 1', () => {
    expect(slotCap(64, 128 * GB)).toBe(6)
    expect(slotCap(1, 1 * GB)).toBe(1)
  })
})

describe('slotLevel', () => {
  it('turns warn at 70 percent and high at 90', () => {
    expect(slotPct(3, 4)).toBe(75)
    expect(slotLevel(2, 4)).toBe('ok')
    expect(slotLevel(3, 4)).toBe('warn')
    expect(slotLevel(4, 4)).toBe('high')
    expect(slotLevel(1, 0)).toBe('ok')
  })
})

describe('groupSlots', () => {
  it('counts per project, biggest first', () => {
    expect(groupSlots(['b', 'a', 'b', 'c', 'a', 'b'])).toEqual([
      { name: 'b', n: 3 },
      { name: 'a', n: 2 },
      { name: 'c', n: 1 },
    ])
  })
  it('builds a tooltip', () => {
    expect(slotTip(2, 4, [{ name: 'x', n: 2 }])).toBe('2/4\nx: 2')
    expect(slotTip(0, 4, [])).toBe('0/4')
  })
})
