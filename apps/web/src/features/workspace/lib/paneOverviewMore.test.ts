import { describe, expect, it } from 'vitest'
import { matchCards, moveGrid, nextQuery, settle, startIndex, stepMatch, tailLines, typedChar } from './paneOverview'

describe('pane overview more: text', () => {
  it('keeps lines by JS whitespace rules and cuts at 120 units', () => {
    expect(tailLines('a\r\nb\r\n\r\n  \nc  ', 2)).toEqual(['b', 'c'])
    expect(tailLines('1\n2\n3\n4', 0)).toEqual(['1', '2', '3', '4'])
    expect(tailLines('1\n2\n3\n4', 9)).toEqual(['1', '2', '3', '4'])
    expect(tailLines(`${'đ'.repeat(130)}\nok`)).toEqual(['đ'.repeat(120), 'ok'])
  })
  it('matches Vietnamese with decomposed and precomposed accents', () => {
    const cards = [{ project: 'Đồ án', title: 'Sửa lỗi', kind: 'Claude' }, { project: 'café', title: 'x', kind: 'y' }]
    expect(matchCards(cards, 'sua loi')).toEqual([true, false])
    expect(matchCards(cards, 'SỬA')).toEqual([true, false])
    expect(matchCards(cards, 'café')).toEqual([false, true])
    expect(matchCards(cards, '   ')).toEqual([true, true])
    expect(matchCards([], 'x')).toEqual([])
  })
})

describe('pane overview more: stepping', () => {
  it('wraps and handles empty and single lists', () => {
    expect(stepMatch([], 0, 1)).toBe(0)
    expect(stepMatch([true], 0, 1)).toBe(0)
    expect(stepMatch([true, true, true], 0, -1)).toBe(2)
    expect(stepMatch([false, true, false], 1, 1)).toBe(1)
    expect(settle([], 0)).toBe(0)
    expect(settle([false, true], -1)).toBe(1)
  })
  it('moves a grid with one column, zero columns and holes', () => {
    const all = [true, true, true, true]
    expect(moveGrid(all, 1, 'down', 1)).toBe(2)
    expect(moveGrid(all, 1, 'down', 0)).toBe(2)
    expect(moveGrid([true, false, false, false], 0, 'down', 2)).toBe(0)
    expect(moveGrid([true, true], 0, 'up', 2)).toBe(0)
  })
  it('starts from an unknown previous or current pane', () => {
    const keys = ['a', 'b', 'c']
    expect(startIndex(keys, 'a', 'zzz', 1)).toBe(1)
    expect(startIndex(keys, 'zzz', null, -1)).toBe(2)
    expect(startIndex(keys, 'c', '', 1)).toBe(0)
    expect(startIndex(keys, 'c', 'b', 1)).toBe(1)
  })
})

describe('pane overview more: typing', () => {
  const e = (key: string, extra: { altKey?: boolean; metaKey?: boolean } = {}) => ({ key, altKey: false, metaKey: false, ...extra })
  it('takes one UTF-16 unit and refuses modifiers and named keys', () => {
    expect(typedChar(e('đ'))).toBe('đ')
    expect(typedChar(e('😀'))).toBeNull()
    expect(typedChar(e('Enter'))).toBeNull()
    expect(typedChar(e('a', { metaKey: true }))).toBeNull()
    expect(nextQuery('xin chào', e(' '))).toBe('xin chào ')
    expect(nextQuery('a', e('Backspace', { altKey: true }))).toBe('')
    expect(nextQuery('', e('đ'))).toBe('đ')
  })
})
