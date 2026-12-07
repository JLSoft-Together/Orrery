import { describe, expect, it } from 'vitest'
import { AUTO_PICK, autoTarget, canAuto, chipLabel, emptyGroup, nearLimit, normalizeGroup, rowTags, selectedId, showSwitcher } from './accountView'
import type { AccountGroup, AccountInfo } from './bridge'

const acc = (id: string, email: string | null, loggedIn = true): AccountInfo => ({ id, email, plan: null, loggedIn, homeKey: id })
const group = (pick: string, list: AccountInfo[]): AccountGroup => ({ pick, list })
const two = (pick = 'system'): AccountGroup => group(pick, [acc('system', 'a@x.io'), acc('b1', 'b@x.io')])

describe('normalizeGroup', () => {
  it('falls back to this machine only for missing or garbage data', () => {
    expect(normalizeGroup(undefined)).toEqual(emptyGroup())
    expect(normalizeGroup('x')).toEqual(emptyGroup())
    expect(normalizeGroup({ pick: 5, list: 'no' })).toEqual(emptyGroup())
  })

  it('keeps the system account first, drops duplicates and rows without id', () => {
    const g = normalizeGroup({ pick: 'auto', list: [{ id: 'b1', email: 'b@x.io', loggedIn: true }, { id: 'b1' }, { email: 'x' }, null] })
    expect(g.pick).toBe('auto')
    expect(g.list.map((a) => a.id)).toEqual(['system', 'b1'])
    expect(g.list[1]).toMatchObject({ email: 'b@x.io', loggedIn: true, homeKey: 'b1', plan: null })
  })

  it('treats loggedIn false as a row needing sign in', () => {
    expect(normalizeGroup({ pick: 'system', list: [{ id: 'system', loggedIn: false }] }).list[0]!.loggedIn).toBe(false)
  })
})

describe('switcher rules', () => {
  it('hides the chip with one account and shows it from two', () => {
    expect(showSwitcher(emptyGroup())).toBe(false)
    expect(showSwitcher(two())).toBe(true)
  })

  it('offers auto only with two signed in accounts', () => {
    expect(canAuto(two())).toBe(true)
    expect(canAuto(group('system', [acc('system', 'a'), acc('b1', 'b', false)]))).toBe(false)
  })

  it('falls back to system when auto is picked but not possible, or the pick vanished', () => {
    expect(selectedId(group('auto', [acc('system', 'a'), acc('b1', 'b', false)]))).toBe('system')
    expect(selectedId(two('auto'))).toBe(AUTO_PICK)
    expect(selectedId(two('gone'))).toBe('system')
    expect(selectedId(two('b1'))).toBe('b1')
  })
})

describe('chipLabel', () => {
  it('names the account with the full email', () => {
    const long = 'a.very.long.address.that.must.not.be.cut@some-company.example.com'
    const g = group('b1', [acc('system', 'a@x.io'), acc('b1', long)])
    expect(chipLabel(g, {})).toEqual({ kind: 'account', email: long })
  })

  it('shows auto without email until quota data names a target', () => {
    expect(chipLabel(two('auto'), {})).toEqual({ kind: 'auto', email: null })
    expect(chipLabel(two('auto'), { system: { usedPct: 40, resetsAt: null }, b1: { usedPct: 10, resetsAt: null } })).toEqual({ kind: 'auto', email: 'b@x.io' })
  })

  it('skips accounts that are out of quota', () => {
    const now = 1_000
    const limits = { system: { usedPct: 100, resetsAt: now + 10 }, b1: { usedPct: 90, resetsAt: null } }
    expect(autoTarget(two('auto'), limits, now)?.id).toBe('b1')
    expect(autoTarget(two('auto'), { system: { usedPct: 100, resetsAt: now - 1 }, b1: { usedPct: 90, resetsAt: null } }, now)?.id).toBe('b1')
    expect(autoTarget(two('auto'), { system: { usedPct: 100, resetsAt: now - 1 }, b1: { usedPct: 100, resetsAt: now + 5 } }, now)?.id).toBe('system')
  })
})

describe('nearLimit', () => {
  it('needs real numbers and the 80 percent threshold', () => {
    expect(nearLimit(two(), {})).toBe(false)
    expect(nearLimit(two(), { system: { usedPct: 79, resetsAt: null } })).toBe(false)
    expect(nearLimit(two(), { system: { usedPct: 80, resetsAt: null } })).toBe(true)
    expect(nearLimit(two(), { system: { usedPct: 95, resetsAt: 5 } }, 10)).toBe(false)
    expect(nearLimit(two('b1'), { system: { usedPct: 99, resetsAt: null } })).toBe(false)
    expect(nearLimit(two('auto'), { system: { usedPct: 85, resetsAt: null }, b1: { usedPct: 90, resetsAt: null } })).toBe(true)
  })
})

describe('rowTags', () => {
  it('marks this machine, pane count, limit and relogin', () => {
    expect(rowTags(acc('system', 'a'), 3, {})).toEqual({ system: true, relogin: false, panes: 3, limit: null, expiry: null })
    expect(rowTags(acc('b1', 'b', false), 2, { b1: { usedPct: 5, resetsAt: null } })).toEqual({ system: false, relogin: true, panes: 2, limit: null, expiry: null })
    expect(rowTags(acc('b1', 'b'), -1, { b1: { usedPct: 5, resetsAt: null } }).limit).toEqual({ usedPct: 5, resetsAt: null })
  })
})

describe('login expiry on rows', () => {
  const NOW = 1_790_000_000_000
  it('keeps loginExpiresAt only when parseable', () => {
    const g = normalizeGroup({ pick: 'system', list: [{ id: 'system', loginExpiresAt: String(NOW) }, { id: 'b1', loginExpiresAt: 'x' }] })
    expect(g.list[0]!.loginExpiresAt).toBe(NOW)
    expect('loginExpiresAt' in g.list[1]!).toBe(false)
  })

  it('shows expiry only for signed-in accounts within 24h', () => {
    const soon = { ...acc('system', 'a@x.io'), loginExpiresAt: NOW + 5 * 3_600_000 }
    expect(rowTags(soon, 0, {}, NOW).expiry).toEqual({ unit: 'h', value: 5 })
    expect(rowTags({ ...soon, loggedIn: false }, 0, {}, NOW).expiry).toBeNull()
    expect(rowTags({ ...soon, loginExpiresAt: NOW - 1 }, 0, {}, NOW).expiry).toBeNull()
    expect(rowTags(acc('system', 'a@x.io'), 0, {}, NOW).expiry).toBeNull()
  })
})
