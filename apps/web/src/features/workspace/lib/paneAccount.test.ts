import { describe, expect, it } from 'vitest'
import { accountProviderOf, launchAccountId, pickedAccountId, sanitizeAccount } from './paneAccount'

const acc = (id: string, email: string | null = null) => ({ id, email, plan: null, loggedIn: true, homeKey: id })
const group = (pick: string, ids: string[]) => ({ pick, list: [acc('system'), ...ids.map((i) => acc(i, `${i}@x.dev`))] })

describe('paneAccount', () => {
  it('only claude and codex have accounts', () => {
    expect(accountProviderOf('claude')).toBe('claude')
    expect(accountProviderOf('codex')).toBe('codex')
    expect(accountProviderOf('shell')).toBeNull()
    expect(accountProviderOf('deepseek')).toBeNull()
  })

  it('system pick leaves the pane without account', () => {
    expect(launchAccountId(group('system', ['a']), {}, null)).toBeUndefined()
  })

  it('explicit account id is used, a removed one falls back to the pick', () => {
    expect(launchAccountId(group('system', ['a', 'b']), {}, 'b')).toBe('b')
    expect(launchAccountId(group('a', ['a']), {}, 'gone')).toBe('a')
    expect(launchAccountId(group('gone', ['a']), {}, null)).toBeUndefined()
  })

  it('auto picks the account with the most quota left', () => {
    const limits = { a: { usedPct: 90, resetsAt: null }, b: { usedPct: 10, resetsAt: null } }
    expect(launchAccountId(group('auto', ['a', 'b']), limits, null)).toBe('b')
    expect(launchAccountId(group('system', ['a', 'b']), limits, 'auto')).toBe('b')
    expect(launchAccountId(group('auto', ['a', 'b']), {}, null)).toBeUndefined()
  })

  it('auto with fewer than 2 signed-in accounts collapses to system', () => {
    expect(pickedAccountId(group('auto', []))).toBe('system')
  })

  it('sanitizes stored values', () => {
    expect(sanitizeAccount('abc')).toBe('abc')
    expect(sanitizeAccount('')).toBeUndefined()
    expect(sanitizeAccount(5)).toBeUndefined()
    expect(sanitizeAccount('x'.repeat(65))).toBeUndefined()
  })
})
