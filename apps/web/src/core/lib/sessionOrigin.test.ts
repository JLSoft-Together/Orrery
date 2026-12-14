import { describe, expect, it } from 'vitest'
import { countByOrigin, filterByOrigin, isMachineCwd, originOf, purgeCutoff, purgedMachine } from './sessionOrigin'

const rec = (id: string, extra: Record<string, unknown> = {}) => ({ id, endedAt: '2026-12-01T00:00:00.000Z', ...extra })

describe('sessionOrigin', () => {
  it('detects temp working dirs on every OS', () => {
    for (const c of ['/tmp/a', '/private/var/folders/x/T/ccm-e2e-1', 'C:\\Users\\me\\AppData\\Local\\Temp\\x', '/var/tmp'])
      expect(isMachineCwd(c)).toBe(true)
    for (const c of ['/Users/jin/work/web/Orrery', 'F:\\work\\Orrery', '/Users/jin/tmpfiles', undefined, ''])
      expect(isMachineCwd(c)).toBe(false)
  })

  it('trusts the core label and falls back to cwd', () => {
    expect(originOf({ origin: 'machine', cwd: '/Users/jin/x' })).toBe('machine')
    expect(originOf({ origin: 'mine', cwd: '/tmp/x' })).toBe('mine')
    expect(originOf({ cwd: '/tmp/x' })).toBe('machine')
    expect(originOf({ cwd: '/Users/jin/x' })).toBe('mine')
  })

  it('filters and counts', () => {
    const list = [rec('a', { origin: 'mine' }), rec('b', { origin: 'machine' }), rec('c')]
    expect(filterByOrigin(list, 'mine', null).map((r) => r.id)).toEqual(['a', 'c'])
    expect(filterByOrigin(list, 'machine', null).map((r) => r.id)).toEqual(['b'])
    expect(filterByOrigin(list, 'all', null)).toHaveLength(3)
    expect(countByOrigin(list, null)).toEqual({ all: 3, mine: 2, machine: 1 })
  })

  it('purge hides only old machine rows and never real ones', () => {
    const now = Date.parse('2026-12-15T00:00:00.000Z')
    const cut = purgeCutoff(now)
    const old = rec('o', { origin: 'machine' })
    const fresh = rec('f', { origin: 'machine', endedAt: '2026-12-14T00:00:00.000Z' })
    const mineOld = rec('m', { origin: 'mine' })
    expect(purgedMachine(old, cut)).toBe(true)
    expect(purgedMachine(fresh, cut)).toBe(false)
    expect(purgedMachine(mineOld, cut)).toBe(false)
    expect(purgedMachine(old, null)).toBe(false)
    expect(countByOrigin([old, fresh, mineOld], cut)).toEqual({ all: 2, mine: 1, machine: 1 })
  })
})
