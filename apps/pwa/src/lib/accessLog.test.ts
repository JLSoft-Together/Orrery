import { describe, expect, it } from 'vitest'
import { ACCESS_MINE_MAX, accessRows } from './accessLog'

describe('accessRows', () => {
  it('keeps valid rows, masked ips only, and at most 20', () => {
    const good = { at: 1_900_000_000, ip: '203.0.x.x', via: 'relay', country: 'VN', result: 'ok', why: 'session', n: 3 }
    const rows = accessRows({
      rows: [
        good,
        { ...good, ip: '203.0.113.77.example.full.address.long' },
        { ...good, via: 'ws' },
        { ...good, result: 'maybe' },
        { ...good, country: 'vn', n: 0, result: 'closed', ip: '2001:db8::x' },
        ...Array.from({ length: 30 }, (_, i) => ({ ...good, at: i })),
      ],
    })
    expect(rows).toHaveLength(ACCESS_MINE_MAX)
    expect(rows[0]).toEqual({ at: 1_900_000_000, ip: '203.0.x.x', via: 'relay', country: 'VN', result: 'ok', why: 'session', n: 3 })
    expect(rows[1]).toMatchObject({ ip: '2001:db8::x', country: null, n: 1, result: 'closed' })
  })

  it('returns nothing for a missing or broken reply', () => {
    expect(accessRows(null)).toEqual([])
    expect(accessRows({ rows: 'x' })).toEqual([])
  })
})
