import { describe, expect, it } from 'vitest'
import { jobSuggestions, matchSuggestions, parseJob } from './jobLabel'

describe('parseJob', () => {
  it('shortens GitHub PR and issue links', () => {
    expect(parseJob('https://github.com/acme/app/pull/123')).toBe('acme/app#123')
    expect(parseJob(' https://github.com/acme/app/issues/7?x=1#c ')).toBe('acme/app#7')
    expect(parseJob('https://github.com/acme/app/pull/12/files')).toBe('acme/app#12')
  })
  it('keeps short refs', () => {
    expect(parseJob('#123')).toBe('#123')
    expect(parseJob('acme/app#9')).toBe('acme/app#9')
  })
  it('keeps plain names, collapses spaces and caps length', () => {
    expect(parseJob('  login   bug ')).toBe('login bug')
    expect(parseJob('x'.repeat(200))).toHaveLength(60)
    expect(parseJob('https://example.com/a')).toBe('https://example.com/a')
  })
  it('rejects empty and non strings', () => {
    expect(parseJob('   ')).toBeUndefined()
    expect(parseJob(5)).toBeUndefined()
    expect(parseJob(undefined)).toBeUndefined()
  })
})

describe('suggestions', () => {
  it('ranks by use, then first seen, ignoring case', () => {
    expect(jobSuggestions(['b', 'A', 'a', undefined, 'c', 'B', 'a'])).toEqual(['A', 'b', 'c'])
  })
  it('respects the limit', () => {
    expect(jobSuggestions(['a', 'b', 'c'], 2)).toEqual(['a', 'b'])
  })
  it('filters by query and hides the exact match', () => {
    expect(matchSuggestions(['login bug', 'logout', 'x'], 'log')).toEqual(['login bug', 'logout'])
    expect(matchSuggestions(['login bug'], 'LOGIN BUG')).toEqual([])
    expect(matchSuggestions(['a', 'b'], '')).toEqual(['a', 'b'])
  })
})
