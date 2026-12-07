import { describe, expect, it } from 'vitest'
import { cleanSessionName, isSessionName } from './sessionName'

describe('isSessionName', () => {
  it('matches the host rule', () => {
    expect(isSessionName('quota-fix')).toBe(true)
    expect(isSessionName('Đức 1 (fork)')).toBe(true)
    expect(isSessionName('')).toBe(false)
    expect(isSessionName(' a')).toBe(false)
    expect(isSessionName('-a')).toBe(false)
    expect(isSessionName("a'b")).toBe(false)
    expect(isSessionName('a;b')).toBe(false)
    expect(isSessionName('a'.repeat(41))).toBe(false)
    expect(isSessionName('a'.repeat(40))).toBe(true)
  })
  it('cleanSessionName trims and drops invalid input', () => {
    expect(cleanSessionName('  x y ')).toBe('x y')
    expect(cleanSessionName('   ')).toBeUndefined()
    expect(cleanSessionName('a$b')).toBeUndefined()
  })
})
