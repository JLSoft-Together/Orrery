import { describe, expect, it } from 'vitest'
import { pickAccount } from './pickAccount'
import { switchBlock, openElsewhere, type SwitchInput } from './switchGate'
import type { AccountGroup, AccountInfo } from './bridge'

const acc = (id: string, loggedIn = true): AccountInfo => ({ id, email: `${id}@x.io`, plan: null, loggedIn, homeKey: id })
const group = (...ids: string[]): AccountGroup => ({ pick: 'system', list: ids.map((id) => acc(id)) })
const NOW = 1_000_000

describe('pickAccount', () => {
  it('skips the current account and returns null when nothing else exists', () => {
    expect(pickAccount({ group: group('system'), limits: {}, currentId: 'system', now: NOW })).toBeNull()
  })

  it('skips accounts that are not signed in', () => {
    const g: AccountGroup = { pick: 'system', list: [acc('system'), acc('a', false), acc('b')] }
    expect(pickAccount({ group: g, limits: {}, currentId: 'system', now: NOW })?.id).toBe('b')
  })

  it('without data takes the next one in list order and wraps around', () => {
    const g = group('system', 'a', 'b')
    expect(pickAccount({ group: g, limits: {}, currentId: 'system', now: NOW })?.id).toBe('a')
    expect(pickAccount({ group: g, limits: {}, currentId: 'a', now: NOW })?.id).toBe('b')
    expect(pickAccount({ group: g, limits: {}, currentId: 'b', now: NOW })?.id).toBe('system')
  })

  it('with 5h data takes the lowest usedPct', () => {
    const limits = { a: { usedPct: 60, resetsAt: null }, b: { usedPct: 12, resetsAt: null } }
    expect(pickAccount({ group: group('system', 'a', 'b'), limits, currentId: 'system', now: NOW })?.id).toBe('b')
  })

  it('breaks a tie by the lower 7d usage', () => {
    const limits = { a: { usedPct: 30, resetsAt: null, sevenDayPct: 70 }, b: { usedPct: 30, resetsAt: null, sevenDayPct: 20 } }
    expect(pickAccount({ group: group('system', 'a', 'b'), limits, currentId: 'system', now: NOW })?.id).toBe('b')
  })

  it('prefers an account with data over one without', () => {
    const limits = { b: { usedPct: 90, resetsAt: null } }
    expect(pickAccount({ group: group('system', 'a', 'b'), limits, currentId: 'system', now: NOW })?.id).toBe('b')
  })

  it('drops an account at 100% until its reset passes', () => {
    const g = group('system', 'a', 'b')
    const limits = { a: { usedPct: 100, resetsAt: NOW + 5 }, b: { usedPct: 99, resetsAt: null } }
    expect(pickAccount({ group: g, limits, currentId: 'system', now: NOW })?.id).toBe('b')
    expect(pickAccount({ group: g, limits: { a: { usedPct: 100, resetsAt: NOW - 1 } }, currentId: 'b', now: NOW })?.id).toBe('a')
  })

  it('drops an account with a live limitHit, and returns null when all are out', () => {
    const g = group('system', 'a')
    expect(pickAccount({ group: g, limits: {}, currentId: 'system', hits: { a: NOW + 10 }, now: NOW })).toBeNull()
    expect(pickAccount({ group: g, limits: {}, currentId: 'system', hits: { a: NOW - 10 }, now: NOW })?.id).toBe('a')
    expect(pickAccount({ group: g, limits: {}, currentId: 'system', hits: { a: null }, now: NOW })).toBeNull()
  })
})

const base: SwitchInput = {
  provider: 'claude',
  paneState: 'running',
  sessionId: 's1',
  status: 'idle',
  limitHit: false,
  elsewhere: false,
  currentId: 'system',
  target: acc('a'),
}

describe('switchBlock', () => {
  it('lets an idle or waiting agent switch', () => {
    expect(switchBlock(base)).toBeNull()
    expect(switchBlock({ ...base, status: 'waiting' })).toBeNull()
  })

  it('blocks each case with its reason', () => {
    expect(switchBlock({ ...base, provider: null })).toBe('provider')
    expect(switchBlock({ ...base, target: null })).toBe('login')
    expect(switchBlock({ ...base, target: acc('a', false) })).toBe('login')
    expect(switchBlock({ ...base, target: acc('system') })).toBe('same')
    expect(switchBlock({ ...base, paneState: 'starting' })).toBe('state')
    expect(switchBlock({ ...base, sessionId: undefined })).toBe('session')
    expect(switchBlock({ ...base, status: undefined })).toBe('session')
    expect(switchBlock({ ...base, status: 'working' })).toBe('busy')
    expect(switchBlock({ ...base, elsewhere: true })).toBe('elsewhere')
  })

  it('a limit hit allows switching even while the status is working', () => {
    expect(switchBlock({ ...base, status: 'working', limitHit: true })).toBeNull()
  })
})

describe('openElsewhere', () => {
  const term = (id: string, over: object = {}) => ({ id, status: 'idle', processId: 1, claudeSessionId: 's1', ...over })
  it('ignores the pane own terminal, stale terminals and terminals without a process', () => {
    expect(openElsewhere('s1', 't1', [term('t1')])).toBe(false)
    expect(openElsewhere('s1', 't1', [term('t2', { status: 'stale' })])).toBe(false)
    expect(openElsewhere('s1', 't1', [term('t2', { processId: undefined })])).toBe(false)
    expect(openElsewhere('s1', 't1', [term('t2', { claudeSessionId: 'other' })])).toBe(false)
  })
  it('sees another live process on the same session', () => {
    expect(openElsewhere('s1', 't1', [term('t2')])).toBe(true)
    expect(openElsewhere('c1', 't1', [term('t2', { claudeSessionId: undefined, codexSessionId: 'c1' })])).toBe(true)
  })
})
