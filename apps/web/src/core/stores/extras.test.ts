import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import type { MonitorSnapshot, PlanLimits } from '@ccm/shared'
import { useExtrasStore } from './extras'

const limits: PlanLimits = {
  updatedAt: '2026-12-01T10:00:00.000Z',
  fiveHour: { usedPct: 10 },
  byHome: {
    aaaaaaaaaaaa: { updatedAt: '2026-12-01T10:00:00.000Z', fiveHour: { usedPct: 10 } },
    bbbbbbbbbbbb: { updatedAt: '2026-12-01T09:00:00.000Z', fiveHour: { usedPct: 80 } },
  },
}

describe('extras limits per home', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('keeps byHome from the snapshot and from live updates', () => {
    const store = useExtrasStore()
    store.hydrate({ limits } as MonitorSnapshot)
    expect(Object.keys(store.limits?.byHome ?? {})).toEqual(['aaaaaaaaaaaa', 'bbbbbbbbbbbb'])
    store.setLimits({ updatedAt: 'x', fiveHour: { usedPct: 1 } })
    expect(store.limits?.byHome).toBeUndefined()
    store.setLimits(limits)
    expect(store.limits?.byHome?.bbbbbbbbbbbb?.fiveHour?.usedPct).toBe(80)
  })

  it('still reads a snapshot without byHome', () => {
    const store = useExtrasStore()
    store.hydrate({ limits: { updatedAt: 'x', sevenDay: { usedPct: 3 } } } as MonitorSnapshot)
    expect(store.limits?.sevenDay?.usedPct).toBe(3)
    expect(store.limits?.byHome).toBeUndefined()
  })
})
