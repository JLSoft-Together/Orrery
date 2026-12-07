import { describe, expect, it } from 'vitest'
import { loginExpiry, parseExpiresAt } from './loginExpiry'

const NOW = 1_790_000_000_000
const H = 3_600_000

describe('loginExpiry', () => {
  it('returns null without a value', () => {
    expect(loginExpiry(null, NOW)).toBeNull()
    expect(loginExpiry(undefined, NOW)).toBeNull()
    expect(loginExpiry(Number.NaN, NOW)).toBeNull()
  })

  it('returns null when already expired or expiring right now', () => {
    expect(loginExpiry(NOW - 1, NOW)).toBeNull()
    expect(loginExpiry(NOW, NOW)).toBeNull()
  })

  it('uses minutes under one hour, rounded up', () => {
    expect(loginExpiry(NOW + 1_000, NOW)).toEqual({ unit: 'm', value: 1 })
    expect(loginExpiry(NOW + 40 * 60_000, NOW)).toEqual({ unit: 'm', value: 40 })
    expect(loginExpiry(NOW + H - 1, NOW)).toEqual({ unit: 'm', value: 60 })
  })

  it('uses whole hours from one hour up to just under 24h', () => {
    expect(loginExpiry(NOW + H, NOW)).toEqual({ unit: 'h', value: 1 })
    expect(loginExpiry(NOW + 5 * H + 59 * 60_000, NOW)).toEqual({ unit: 'h', value: 5 })
    expect(loginExpiry(NOW + 24 * H - 1, NOW)).toEqual({ unit: 'h', value: 23 })
  })

  it('hides the chip at exactly 24h and beyond', () => {
    expect(loginExpiry(NOW + 24 * H, NOW)).toBeNull()
    expect(loginExpiry(NOW + 48 * H, NOW)).toBeNull()
  })
})

describe('parseExpiresAt', () => {
  it('accepts ms numbers, numeric strings and ISO strings', () => {
    expect(parseExpiresAt(NOW)).toBe(NOW)
    expect(parseExpiresAt(String(NOW))).toBe(NOW)
    expect(parseExpiresAt('2026-12-07T10:00:00Z')).toBe(Date.parse('2026-12-07T10:00:00Z'))
  })

  it('rejects garbage', () => {
    expect(parseExpiresAt(null)).toBeNull()
    expect(parseExpiresAt('')).toBeNull()
    expect(parseExpiresAt('soon')).toBeNull()
    expect(parseExpiresAt(0)).toBeNull()
    expect(parseExpiresAt({})).toBeNull()
  })
})
