import { describe, expect, it } from 'vitest'
import { followActive, openBeside, parseCount, parseMode, parsePair, segOf, sidePick, stageBoxes, stageKeys } from './stage'

const keys = ['a', 'b', 'c']
const base = { pair: { left: null, right: null }, count: 1 as const, active: 'a', keys, single: false }

describe('stage mode parsing', () => {
  it('defaults to stage, one pane, empty pair', () => {
    expect(parseMode(null)).toBe('stage')
    expect(parseMode('junk')).toBe('stage')
    expect(parseMode('grid')).toBe('grid')
    expect(parseCount(null)).toBe(1)
    expect(parseCount('2')).toBe(2)
    expect(parsePair('{bad')).toEqual({ left: null, right: null })
    expect(parsePair('{"left":"a","right":5}')).toEqual({ left: 'a', right: null })
  })
})

describe('stageKeys', () => {
  it('shows the active pane alone in one-pane mode', () => {
    expect(stageKeys(base)).toEqual(['a'])
    expect(stageKeys({ ...base, pair: { left: 'a', right: 'b' }, active: 'b' })).toEqual(['b'])
  })

  it('shows the pair in two-pane mode and keeps it when the right pane takes focus', () => {
    const pair = { left: 'a', right: 'b' }
    expect(stageKeys({ ...base, count: 2, pair })).toEqual(['a', 'b'])
    expect(stageKeys({ ...base, count: 2, pair, active: 'b' })).toEqual(['a', 'b'])
  })

  it('falls back to one pane when the right pane is gone or narrow', () => {
    expect(stageKeys({ ...base, count: 2, pair: { left: 'a', right: 'x' } })).toEqual(['a'])
    expect(stageKeys({ ...base, count: 2, pair: { left: 'a', right: 'b' }, single: true })).toEqual(['a'])
    expect(stageKeys({ ...base, count: 2, pair: { left: 'b', right: 'b' }, active: 'b' })).toEqual(['a', 'b'])
  })

  it('shows nothing with no panes and survives a missing active key', () => {
    expect(stageKeys({ ...base, keys: [], active: null })).toEqual([])
    expect(stageKeys({ ...base, active: 'gone' })).toEqual(['a'])
    expect(stageKeys({ ...base, active: null, pair: { left: 'c', right: null } })).toEqual(['c'])
  })
})

describe('pair updates', () => {
  it('follows the active pane into the left slot', () => {
    expect(followActive({ left: 'a', right: 'b' }, 'c')).toEqual({ left: 'c', right: 'b' })
    expect(followActive({ left: 'a', right: 'b' }, 'b')).toEqual({ left: 'a', right: 'b' })
    expect(followActive({ left: 'a', right: 'b' }, null)).toEqual({ left: 'a', right: 'b' })
  })

  it('opens beside the current pane', () => {
    expect(openBeside({ left: 'a', right: null }, 'c', 'a')).toEqual({ left: 'a', right: 'c' })
    expect(openBeside({ left: 'c', right: 'b' }, 'c', 'c')).toEqual({ left: 'b', right: 'c' })
  })

  it('picks the most recent other pane for the right slot', () => {
    const at: Record<string, number> = { a: 3, b: 1, c: 2 }
    expect(sidePick(keys, 'a', (k) => at[k]!)).toBe('c')
    expect(sidePick(['a'], 'a', () => 0)).toBeNull()
  })
})

describe('stage boxes and seg', () => {
  it('lays out one full or two halves', () => {
    expect([...stageBoxes(['a']).values()]).toEqual([{ x: 0, y: 0, w: 1, h: 1 }])
    expect(stageBoxes(['a', 'b']).get('b')).toEqual({ x: 0.5, y: 0, w: 0.5, h: 1 })
    expect(stageBoxes([]).size).toBe(0)
  })

  it('maps mode and shown count to the seg', () => {
    expect(segOf('grid', 2)).toBe('grid')
    expect(segOf('stage', 2)).toBe('2')
    expect(segOf('stage', 1)).toBe('1')
    expect(segOf('stage', 0)).toBe('1')
  })
})

describe('stage keys after the left pane closes', () => {
  it('falls back to another live pane when the left one is gone', () => {
    const keys = ['b', 'c']
    const r = stageKeys({ pair: { left: 'a', right: 'b' }, count: 2, active: 'b', keys, single: false })
    expect(r).toEqual(['c', 'b'])
  })

  it('prefers the most recent pane for the fallback', () => {
    const recent = (k: string): number => (k === 'd' ? 9 : 1)
    const r = stageKeys({ pair: { left: 'a', right: 'b' }, count: 2, active: 'b', keys: ['b', 'c', 'd'], single: false, recent })
    expect(r).toEqual(['d', 'b'])
  })

  it('stays single when no other pane exists', () => {
    expect(stageKeys({ pair: { left: 'a', right: 'b' }, count: 2, active: 'b', keys: ['b'], single: false })).toEqual(['b'])
  })
})
