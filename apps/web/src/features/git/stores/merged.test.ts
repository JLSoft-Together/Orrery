import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

const compare = vi.fn()
vi.mock('../../../core/lib/preview', () => ({ hasWtMerge: true, wtCompare: (...a: unknown[]) => compare(...a) }))

import { useMergedStore } from './merged'

beforeEach(() => {
  setActivePinia(createPinia())
  compare.mockReset()
  vi.useFakeTimers()
  vi.setSystemTime(0)
})

const ok = (ahead: number, merged: boolean) => ({ ok: true, base: 'main', branch: 'b', ahead, behind: 0, files: 0, added: 0, removed: 0, merged })

describe('merged store probe', () => {
  it('viaPr verdict survives until the branch gains commits, then resets', async () => {
    const s = useMergedStore()
    s.set('/w/app', 'b', true, true)
    compare.mockResolvedValue(ok(2, false))
    await s.probe('/w/app', 'b')
    expect(s.isMerged('/w/app', 'b')).toBe(true)
    vi.setSystemTime(200_000)
    compare.mockResolvedValue(ok(3, false))
    await s.probe('/w/app', 'b')
    expect(s.isMerged('/w/app', 'b')).toBe(false)
  })
  it('a rejected compare does not throw', async () => {
    const s = useMergedStore()
    compare.mockRejectedValue(new Error('x'))
    await expect(s.probe('/w/app', 'b')).resolves.toBeUndefined()
  })
  it('equivalent dir spellings share one key', () => {
    const s = useMergedStore()
    s.set('/w/app/', 'b', false)
    expect(s.isMerged('/w/app', 'b')).toBe(false)
  })
})
