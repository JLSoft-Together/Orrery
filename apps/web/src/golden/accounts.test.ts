import { describe, expect, it } from 'vitest'
import { accountOf, effectiveAccount, limitPct, normalizeGroup, rowTags, selectedId, signedIn } from '../features/accounts/lib/accountView'
import { loginExpiry, parseExpiresAt } from '../features/accounts/lib/loginExpiry'
import { outOfQuota, pickAccount, pickCandidates } from '../features/accounts/lib/pickAccount'
import { openElsewhere, switchBlock } from '../features/accounts/lib/switchGate'
import type { AccountGroup, AccountInfo } from '../features/accounts/lib/bridge'

const acc = (id: string, loggedIn = true, extra: Partial<AccountInfo> = {}): AccountInfo => ({ id, email: `${id}@x.io`, plan: null, loggedIn, homeKey: id, ...extra })
const group = (pick: string, ...list: AccountInfo[]): AccountGroup => ({ pick, list })
const NOW = 1_790_000_000_000

describe('golden accounts view extras', () => {
  it('drops unknown and secret fields while normalizing', () => {
    const g = normalizeGroup({
      pick: 'b1',
      token: 'sk-secret',
      list: [
        { id: 'system', email: 'a@x.io', plan: 'max', accessToken: 'sk-1', loggedIn: true, homeKey: 'home-a', loginExpiresAt: 1_790_000_000_000 },
        { id: 'b1', email: '', plan: '', refreshToken: 'sk-2', loggedIn: 0, homeKey: '', loginExpiresAt: 'bad' },
        { id: 'c1', homeKey: 'hk', loggedIn: false, loginExpiresAt: '2026-12-07T10:00:00Z' },
      ],
    })
    expect(g.list).toHaveLength(3)
    expect(JSON.stringify(g)).not.toContain('sk-')
  })

  it('puts a missing system account first and keeps an empty pick as system', () => {
    expect(normalizeGroup({ pick: '', list: [{ id: 'z' }] })).toEqual({ pick: 'system', list: [{ id: 'system', email: null, plan: null, loggedIn: true, homeKey: 'system' }, { id: 'z', email: null, plan: null, loggedIn: true, homeKey: 'z' }] })
    expect(normalizeGroup([])).toEqual(normalizeGroup({}))
    expect(normalizeGroup(null)).toEqual(normalizeGroup(7))
  })

  it('selects the first row when system is absent', () => {
    expect(selectedId(group('gone', acc('a'), acc('b')))).toBe('a')
    expect(selectedId(group('auto', acc('a'), acc('b', false)))).toBe('a')
    expect(selectedId(group('x'))).toBe('system')
  })

  it('lists signed in rows and finds rows by id', () => {
    const g = group('system', acc('system'), acc('b', false), acc('c'))
    expect(signedIn(g).map((a) => a.id)).toEqual(['system', 'c'])
    expect(accountOf(g, 'c')?.id).toBe('c')
    expect(accountOf(g, 'nope')).toBeNull()
  })

  it('resolves the effective account for auto and a fixed pick', () => {
    const g = group('auto', acc('system'), acc('b'))
    expect(effectiveAccount(g, { system: { usedPct: 30, resetsAt: null }, b: { usedPct: 20, resetsAt: null } }, NOW)?.id).toBe('b')
    expect(effectiveAccount(g, {}, NOW)).toBeNull()
    expect(effectiveAccount(group('b', acc('system'), acc('b')), {}, NOW)?.id).toBe('b')
    expect(effectiveAccount(group('b', acc('system'), acc('b')), {})?.id).toBe('b')
  })

  it('rounds and clamps the used percent', () => {
    expect(limitPct({ usedPct: 12.5, resetsAt: null })).toBe(13)
    expect(limitPct({ usedPct: 12.4, resetsAt: null })).toBe(12)
    expect(limitPct({ usedPct: -4, resetsAt: null })).toBe(0)
    expect(limitPct({ usedPct: 180, resetsAt: null })).toBe(100)
  })

  it('counts panes as a clamped int32 and expires within a day', () => {
    expect(rowTags(acc('b'), 2.9, {}, NOW).panes).toBe(2)
    expect(rowTags(acc('b'), -2.9, {}, NOW).panes).toBe(0)
    expect(rowTags(acc('b'), 4294967298, {}, NOW).panes).toBe(2)
    expect(rowTags(acc('b', true, { loginExpiresAt: NOW + 90 * 60_000 }), 0, { b: { usedPct: 70, resetsAt: NOW + 5 } }, NOW)).toMatchObject({ expiry: { unit: 'h', value: 1 } })
  })
})

describe('golden accounts expiry extras', () => {
  it('parses date strings with an explicit zone or none', () => {
    expect(parseExpiresAt('2026-12-07')).toBe(Date.UTC(2026, 11, 7))
    expect(parseExpiresAt('2026-12')).toBe(Date.UTC(2026, 11, 1))
    expect(parseExpiresAt('2026-12-07T10:00:00.5Z')).toBe(Date.UTC(2026, 11, 7, 10, 0, 0, 500))
    expect(parseExpiresAt('2026-12-07T10:00:00.123456Z')).toBe(Date.UTC(2026, 11, 7, 10, 0, 0, 123))
    expect(parseExpiresAt('2026-12-07T10:00:00+07:00')).toBe(Date.UTC(2026, 11, 7, 3))
    expect(parseExpiresAt('2026-12-07T10:00:00-02:30')).toBe(Date.UTC(2026, 11, 7, 12, 30))
    expect(parseExpiresAt('2026-12-07T10:00Z')).toBe(Date.UTC(2026, 11, 7, 10))
    expect(parseExpiresAt('2026-12-07T24:00:00Z')).toBe(Date.UTC(2026, 11, 8))
    expect(parseExpiresAt('2026-13-07')).toBeNull()
    expect(parseExpiresAt('2026-12-07T25:00:00Z')).toBeNull()
    expect(parseExpiresAt('1969-12-31T00:00:00Z')).toBeNull()
  })

  it('parses numbers and numeric strings', () => {
    expect(parseExpiresAt('  1790000000000  ')).toBe(1_790_000_000_000)
    expect(parseExpiresAt(-5)).toBeNull()
    expect(parseExpiresAt(true)).toBeNull()
    expect(parseExpiresAt(1.5)).toBe(1.5)
    expect(parseExpiresAt('0')).toBeNull()
    expect(parseExpiresAt('12x')).toBeNull()
  })

  it('uses the default now when none is given', () => {
    expect(loginExpiry(Date.now() + 90_000)).toEqual({ unit: 'm', value: 2 })
    expect(loginExpiry(Date.now() + 2 * 3_600_000 + 1)).toEqual({ unit: 'h', value: 2 })
    expect(loginExpiry(Number.POSITIVE_INFINITY, NOW)).toBeNull()
  })
})

describe('golden accounts pick extras', () => {
  const g = group('system', acc('system'), acc('a'), acc('b'), acc('c', false))
  it('lists candidates without the current, signed out and exhausted accounts', () => {
    expect(pickCandidates({ group: g, limits: { a: { usedPct: 100, resetsAt: NOW + 1 } }, currentId: 'system', now: NOW }).map((a) => a.id)).toEqual(['b'])
    expect(pickCandidates({ group: g, limits: {}, currentId: 'a', hits: { b: NOW + 1 }, now: NOW }).map((a) => a.id)).toEqual(['system'])
    expect(pickCandidates({ group: g, limits: {}, currentId: 'zzz', now: NOW }).map((a) => a.id)).toEqual(['system', 'a', 'b'])
  })

  it('reports quota exhaustion from limits and from remembered hits', () => {
    expect(outOfQuota(acc('a'), { limits: { a: { usedPct: 100, resetsAt: null } }, now: NOW })).toBe(true)
    expect(outOfQuota(acc('a'), { limits: { a: { usedPct: 99, resetsAt: null } }, now: NOW })).toBe(false)
    expect(outOfQuota(acc('a'), { limits: {}, hits: { a: null }, now: NOW })).toBe(true)
    expect(outOfQuota(acc('a'), { limits: {}, hits: { a: NOW }, now: NOW })).toBe(false)
    expect(outOfQuota(acc('a'), { limits: { a: { usedPct: 100, resetsAt: NOW - 1 } }, now: NOW })).toBe(false)
    expect(outOfQuota(acc('a'), { limits: { a: { usedPct: 100, resetsAt: NOW + 1 } } })).toBe(false)
  })

  it('uses the default now and ties on the weekly number', () => {
    const limits = { a: { usedPct: 10, resetsAt: null, sevenDayPct: 50 }, b: { usedPct: 10, resetsAt: null } }
    expect(pickAccount({ group: g, limits, currentId: 'system' })?.id).toBe('a')
    expect(pickAccount({ group: g, limits: { a: { usedPct: 10, resetsAt: null }, b: { usedPct: 10, resetsAt: null, sevenDayPct: 1 } }, currentId: 'system', now: NOW })?.id).toBe('b')
    expect(pickAccount({ group: g, limits: { a: { usedPct: 10, resetsAt: null }, b: { usedPct: 10, resetsAt: null } }, currentId: 'system', now: NOW })?.id).toBe('a')
    expect(pickAccount({ group: g, limits: {}, currentId: 'ghost', now: NOW })?.id).toBe('system')
    expect(pickAccount({ group: g, limits: { a: { usedPct: 100, resetsAt: null }, b: { usedPct: 100, resetsAt: null } }, currentId: 'system', now: NOW })).toBeNull()
  })
})

describe('golden accounts switch gate extras', () => {
  const base = { provider: 'codex' as const, paneState: 'running', sessionId: 's', status: 'waiting' as const, limitHit: false, elsewhere: false, currentId: 'system', target: acc('a') }
  it('checks the gates in order', () => {
    expect(switchBlock({ ...base, provider: 'codex', target: null, paneState: 'x' })).toBe('login')
    expect(switchBlock({ ...base, paneState: 'x', sessionId: undefined })).toBe('state')
    expect(switchBlock({ ...base, status: 'stale' as never })).toBe('session')
    expect(switchBlock({ ...base, status: 'stale' as never, limitHit: true })).toBeNull()
    expect(switchBlock({ ...base, status: 'stale' as never, limitHit: true, elsewhere: true })).toBe('elsewhere')
    expect(switchBlock({ ...base, sessionId: '' })).toBe('session')
    expect(switchBlock({ ...base, status: 'working', elsewhere: true })).toBe('busy')
  })

  it('finds another live owner of a session', () => {
    const term = (id: string, over: object = {}) => ({ id, status: 'working', processId: 9, codexSessionId: 'c', ...over })
    expect(openElsewhere('c', undefined, [term('t1')])).toBe(true)
    expect(openElsewhere('c', 't1', [term('t1'), term('t2', { codexSessionId: 'd' })])).toBe(false)
    expect(openElsewhere('c', 't1', [])).toBe(false)
  })
})
