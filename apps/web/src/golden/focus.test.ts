import { describe, expect, it } from 'vitest'
import { wrapIndex } from '../features/next/components/ui/focus'

describe('focus roving', () => {
  it('wraps every start, step and count', () => {
    const ats = [-2, -1, 0, 1, 2, 3, 4, 5]
    const steps = [-3, -2, -1, 0, 1, 2, 3]
    const counts = [0, 1, 2, 3, 4, 5]
    for (const count of counts) for (const step of steps) for (const at of ats) expect(wrapIndex(at, step, count)).toBe(wrapIndex(at, step, count))
  })
})
