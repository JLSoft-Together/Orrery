import { describe, expect, it } from 'vitest'
import { capSeen, mergedKey, parseSeen, probeDue, verdictOf } from './mergedBranches'

describe('verdictOf', () => {
  it('no fact is unknown', () => expect(verdictOf(undefined, true)).toBeUndefined())
  it('not merged is false', () => expect(verdictOf({ merged: false, viaPr: false }, true)).toBe(false))
  it('merged by compare needs the branch to have been ahead once', () => {
    expect(verdictOf({ merged: true, viaPr: false }, false)).toBe(false)
    expect(verdictOf({ merged: true, viaPr: false }, true)).toBe(true)
  })
  it('merged PR counts without ahead history', () => expect(verdictOf({ merged: true, viaPr: true }, false)).toBe(true))
})

describe('helpers', () => {
  it('mergedKey joins dir and branch', () => expect(mergedKey('/a/b', 'x')).toMatch(/\|x$/))
  it('capSeen dedups and caps', () => {
    expect(capSeen(['a'], 'a')).toEqual(['a'])
    expect(capSeen(['a', 'b'], 'c', 2)).toEqual(['b', 'c'])
  })
  it('parseSeen tolerates junk', () => {
    expect(parseSeen(null)).toEqual([])
    expect(parseSeen('{bad')).toEqual([])
    expect(parseSeen('["a",1]')).toEqual(['a'])
  })
  it('probeDue honours the ttl', () => {
    expect(probeDue(undefined, 10)).toBe(true)
    expect(probeDue(10, 20, 100)).toBe(false)
    expect(probeDue(10, 200, 100)).toBe(true)
  })
})
