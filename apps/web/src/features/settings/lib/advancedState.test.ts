import { describe, expect, it } from 'vitest'
import { ADVANCED_KEY, parseAdvanced, readAdvanced, writeAdvanced } from './advancedState'

function memory(seed?: string): Pick<Storage, 'getItem' | 'setItem'> & { raw: () => string | null } {
  let v: string | null = seed ?? null
  return { getItem: () => v, setItem: (_k, val) => void (v = val), raw: () => v }
}

describe('advancedState', () => {
  it('ignores junk and keeps only boolean entries', () => {
    expect(parseAdvanced(null)).toEqual({})
    expect(parseAdvanced('nope')).toEqual({})
    expect(parseAdvanced('[1]')).toEqual({})
    expect(parseAdvanced('{"notify":true,"remote":"yes","general":false}')).toEqual({ notify: true, general: false })
  })

  it('remembers open and closed per page', () => {
    const s = memory()
    expect(readAdvanced('notify', s)).toBe(false)
    writeAdvanced('notify', true, s)
    writeAdvanced('remote', true, s)
    expect(readAdvanced('notify', s)).toBe(true)
    expect(readAdvanced('remote', s)).toBe(true)
    expect(readAdvanced('general', s)).toBe(false)
    writeAdvanced('notify', false, s)
    expect(readAdvanced('notify', s)).toBe(false)
    expect(readAdvanced('remote', s)).toBe(true)
  })

  it('survives a missing store', () => {
    expect(readAdvanced('notify', null)).toBe(false)
    expect(() => writeAdvanced('notify', true, null)).not.toThrow()
  })

  it('uses a versioned key', () => {
    const s = memory()
    writeAdvanced('x', true, s)
    expect(ADVANCED_KEY).toMatch(/\.v1$/)
    expect(JSON.parse(s.raw() as string)).toEqual({ x: true })
  })
})
