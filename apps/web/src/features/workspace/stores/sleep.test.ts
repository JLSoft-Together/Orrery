import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useSleepStore } from './sleep'

describe('pane sleep store', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('never sleeps on its own, only what it is told', () => {
    const s = useSleepStore()
    expect(s.count).toBe(0)
    expect(s.isAsleep('a')).toBe(false)
  })

  it('sleep records the freed estimate once and wake clears it', () => {
    const s = useSleepStore()
    s.sleep(['a', 'b'], (k) => (k === 'a' ? 12 : 20))
    expect(s.count).toBe(2)
    expect(s.freedMb('a')).toBe(12)
    s.sleep(['a'], () => 99)
    expect(s.freedMb('a')).toBe(12)
    s.wake(['a', 'zzz'])
    expect(s.isAsleep('a')).toBe(false)
    expect(s.isAsleep('b')).toBe(true)
    expect(s.freedMb('a')).toBe(0)
  })

  it('wake of an awake pane keeps the same state object', () => {
    const s = useSleepStore()
    s.sleep(['a'], () => 1)
    const before = s.asleep
    s.wake(['x'])
    expect(s.asleep).toBe(before)
  })

  it('trim marks panes lean', () => {
    const s = useSleepStore()
    s.trim(['a'])
    expect(s.isLean('a')).toBe(true)
    expect(s.isLean('b')).toBe(false)
  })

  it('prune drops state of panes that no longer exist', () => {
    const s = useSleepStore()
    s.sleep(['a', 'b'], () => 1)
    s.trim(['a', 'b'])
    s.prune(new Set(['b']))
    expect(s.isAsleep('a')).toBe(false)
    expect(s.isLean('a')).toBe(false)
    expect(s.isAsleep('b')).toBe(true)
    expect(s.isLean('b')).toBe(true)
  })
})
