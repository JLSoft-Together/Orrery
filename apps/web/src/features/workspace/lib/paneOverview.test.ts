import { describe, expect, it } from 'vitest'
import { matchCards, moveGrid, nextQuery, overviewState, settle, sortCards, startIndex, stepMatch, tailLines, type OverviewState } from './paneOverview'

const card = (key: string, state: OverviewState) => ({ key, state })

describe('overview order', () => {
  it('puts waiting before running before done before idle and keeps tab order inside a group', () => {
    const sorted = sortCards([card('a', 'idle'), card('b', 'done'), card('c', 'working'), card('d', 'asked'), card('e', 'working'), card('f', 'failed')])
    expect(sorted.map((c) => c.key)).toEqual(['d', 'f', 'c', 'e', 'b', 'a'])
  })

  it('maps rail states to overview states', () => {
    expect(overviewState('asked')).toBe('asked')
    expect(overviewState('failed')).toBe('failed')
    expect(overviewState('subagents')).toBe('working')
    expect(overviewState('starting')).toBe('working')
    expect(overviewState('done')).toBe('done')
    expect(overviewState('parked')).toBe('idle')
    expect(overviewState('ended')).toBe('idle')
  })
})

describe('tail lines', () => {
  it('keeps the last 3 non-empty rows', () => {
    expect(tailLines('a\nb\n\nc\nd\n\n')).toEqual(['b', 'c', 'd'])
    expect(tailLines('')).toEqual([])
  })

  it('trims trailing spaces and long rows', () => {
    expect(tailLines('x   ')).toEqual(['x'])
    expect(tailLines('y'.repeat(500))[0]!.length).toBe(120)
  })
})

describe('filter', () => {
  const cards = [
    { project: 'Dumpling-5', title: 'Dumpling-5 Claude', kind: 'Claude' },
    { project: 'idol-clicker', title: 'idol-clicker Codex', kind: 'Codex' },
    { project: 'docs', title: 'docs Browser', kind: 'Browser' },
  ]

  it('matches every typed term, ignoring case and diacritics', () => {
    expect(matchCards(cards, '')).toEqual([true, true, true])
    expect(matchCards(cards, 'DUMP')).toEqual([true, false, false])
    expect(matchCards(cards, 'idol codex')).toEqual([false, true, false])
    expect(matchCards(cards, 'zzz')).toEqual([false, false, false])
    expect(matchCards([{ project: 'Đồ án', title: 'x', kind: 'y' }], 'do an')).toEqual([true])
  })

  it('skips cards that do not match when stepping', () => {
    const m = [true, false, true, false]
    expect(stepMatch(m, 0, 1)).toBe(2)
    expect(stepMatch(m, 2, 1)).toBe(0)
    expect(stepMatch(m, 0, -1)).toBe(2)
    expect(stepMatch([false, false], 1, 1)).toBe(1)
  })

  it('moves a lost selection to the first match', () => {
    expect(settle([false, true, true], 0)).toBe(1)
    expect(settle([true, true], 1)).toBe(1)
    expect(settle([false, false], 1)).toBe(1)
  })
})

describe('grid movement', () => {
  const all = Array.from({ length: 7 }, () => true)

  it('moves left and right with wrap', () => {
    expect(moveGrid(all, 0, 'left', 3)).toBe(6)
    expect(moveGrid(all, 6, 'right', 3)).toBe(0)
  })

  it('moves a row up or down and stays at the edge', () => {
    expect(moveGrid(all, 1, 'down', 3)).toBe(4)
    expect(moveGrid(all, 4, 'down', 3)).toBe(4)
    expect(moveGrid(all, 4, 'up', 3)).toBe(1)
    expect(moveGrid(all, 1, 'up', 3)).toBe(1)
  })

  it('skips cards that do not match', () => {
    const m = [true, true, true, false, true, true, true]
    expect(moveGrid(m, 0, 'down', 3)).toBe(6)
    expect(moveGrid(m, 1, 'down', 3)).toBe(4)
  })
})

describe('start index', () => {
  const keys = ['a', 'b', 'c', 'd']

  it('lands on the previous pane so a quick tap still goes back', () => {
    expect(startIndex(keys, 'a', 'c', 1)).toBe(2)
    expect(startIndex(keys, 'a', 'c', -1)).toBe(2)
  })

  it('steps from the current pane when there is no previous one', () => {
    expect(startIndex(keys, 'b', null, 1)).toBe(2)
    expect(startIndex(keys, 'a', null, -1)).toBe(3)
    expect(startIndex(keys, null, null, 1)).toBe(0)
    expect(startIndex(keys, null, null, -1)).toBe(3)
    expect(startIndex([], 'a', null, 1)).toBe(0)
  })
})

describe('typing', () => {
  const e = (key: string, extra: { altKey?: boolean; metaKey?: boolean } = {}) => ({ key, altKey: false, metaKey: false, ...extra })

  it('appends letters, handles backspace, ignores named keys', () => {
    expect(nextQuery('du', e('m'))).toBe('dum')
    expect(nextQuery('dum', e('Backspace'))).toBe('du')
    expect(nextQuery('', e('Backspace'))).toBe('')
    expect(nextQuery('du', e('ArrowDown'))).toBeNull()
    expect(nextQuery('du', e('x', { altKey: true }))).toBeNull()
  })

  it('accepts a single space between words only', () => {
    expect(nextQuery('', e(' '))).toBeNull()
    expect(nextQuery('a', e(' '))).toBe('a ')
    expect(nextQuery('a ', e(' '))).toBeNull()
  })
})
