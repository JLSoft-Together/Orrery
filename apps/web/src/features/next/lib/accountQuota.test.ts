import { describe, expect, it } from 'vitest'
import type { PlanLimits } from '@ccm/shared'
import type { AccountInfo } from '@features/accounts'
import { accountQuotaRows, showAccountRows, toLimitsByHome } from './accountQuota'

const NOW = new Date(2026, 11, 7, 10, 0, 0).getTime()
const acc = (id: string, email: string | null, loggedIn = true): AccountInfo => ({ id, email, plan: null, loggedIn, homeKey: id })
const lim = (over: Partial<PlanLimits>): PlanLimits => ({ updatedAt: new Date(NOW).toISOString(), ...over })

describe('accountQuotaRows', () => {
  it('maps homeKey to rows and never invents numbers', () => {
    const byHome = { a: lim({ fiveHour: { usedPct: 24.4 }, sevenDay: { usedPct: 41 } }) }
    const rows = accountQuotaRows(byHome, [acc('a', 'a@x.vn'), acc('b', 'b@x.vn'), acc('c', 'c@x.vn', false)], NOW)
    expect(rows.map((r) => r.id)).toEqual(['a', 'b'])
    expect(rows[0]!.five?.used).toBe(24)
    expect(rows[1]!.five).toBeNull()
    expect(rows[1]!.seven).toBeNull()
  })

  it('flags an exhausted window only while its reset is in the future', () => {
    const future = new Date(NOW + 3_600_000).toISOString()
    const past = new Date(NOW - 3_600_000).toISOString()
    const rows = accountQuotaRows({ a: lim({ fiveHour: { usedPct: 100, resetsAt: future } }), b: lim({ fiveHour: { usedPct: 100, resetsAt: past } }) }, [acc('a', null), acc('b', null)], NOW)
    expect(rows[0]!.exhaustedUntil).toBe(NOW + 3_600_000)
    expect(rows[0]!.tone).toBe('critical')
    expect(rows[1]!.exhaustedUntil).toBeNull()
  })

  it('shows rows only when two accounts have numbers', () => {
    const one = accountQuotaRows({ a: lim({ fiveHour: { usedPct: 5 } }) }, [acc('a', null), acc('b', null)], NOW)
    expect(showAccountRows(one)).toBe(false)
    const two = accountQuotaRows({ a: lim({ fiveHour: { usedPct: 5 } }), b: lim({ sevenDay: { usedPct: 9 } }) }, [acc('a', null), acc('b', null)], NOW)
    expect(showAccountRows(two)).toBe(true)
    expect(showAccountRows(accountQuotaRows(undefined, [acc('a', null)], NOW))).toBe(false)
  })
})

describe('toLimitsByHome', () => {
  it('keeps the worst window per home and skips homes without numbers', () => {
    const reset = new Date(NOW + 1000).toISOString()
    const out = toLimitsByHome({ a: lim({ fiveHour: { usedPct: 10 }, sevenDay: { usedPct: 70, resetsAt: reset } }), b: lim({}) })
    expect(out).toEqual({ a: { usedPct: 70, resetsAt: NOW + 1000 } })
    expect(toLimitsByHome(undefined)).toEqual({})
  })
})
