import { describe, expect, it } from 'vitest'
import { legacyRows } from './legacyPrompts'
import { planInsert } from './insertPrompt'
import { paletteRows } from './palettePrompts'
import { autoTitle, baseName, exportText, fitsDraft, MAX_BODY, MAX_ITEMS, MAX_TITLE, parseImport, scopeMatches, type SavedPrompt } from './promptModel'
import { expandVars, usedVars } from './promptVars'

const p = (id: string, title: string, body: string, scope = 'all'): SavedPrompt => ({ id, title, body, scope, updatedAt: 1 })

describe('prompts: utf16 limits and trimming', () => {
  it('counts a title in UTF-16 units, so an emoji weighs two', () => {
    expect(fitsDraft({ title: '😀'.repeat(MAX_TITLE / 2), body: 'b', scope: 'all' })).toBeNull()
    expect(fitsDraft({ title: '😀'.repeat(MAX_TITLE / 2 + 1), body: 'b', scope: 'all' })).toBe('invalid-title')
    expect(fitsDraft({ title: 'đ'.repeat(MAX_TITLE), body: 'b', scope: 'all' })).toBeNull()
    expect(fitsDraft({ title: 'a', body: '😀'.repeat(MAX_BODY / 2 + 1), scope: 'all' })).toBe('invalid-body')
  })
  it('trims JS whitespace only, including no-break space', () => {
    expect(fitsDraft({ title: '\u00a0\u3000', body: 'b', scope: 'all' })).toBe('invalid-title')
    expect(fitsDraft({ title: 't', body: '\ufeff \n', scope: 'all' })).toBe('invalid-body')
    expect(fitsDraft({ title: 't', body: 'b', scope: '\\\\server\\share' })).toBeNull()
    expect(fitsDraft({ title: 't', body: 'b', scope: 'C:' })).toBe('invalid-scope')
  })
  it('titles from Vietnamese text and cuts at 60 units', () => {
    expect(autoTitle('  Giải   thích lỗi\ndòng hai')).toBe('Giải thích lỗi')
    expect(autoTitle('đ'.repeat(61))).toBe(`${'đ'.repeat(59)}…`)
    expect(autoTitle('\r\n\r\n')).toBe('')
    expect(baseName('')).toBe('')
    expect(baseName('///')).toBe('///')
  })
  it('matches scope for a root drive and trailing separators', () => {
    expect(scopeMatches('C:\\', 'c:/work')).toBe(true)
    expect(scopeMatches('/a/b', '/a/b/')).toBe(true)
    expect(scopeMatches('/a/b', '/a/bc')).toBe(false)
    expect(scopeMatches('/a/b', '')).toBe(false)
  })
})

describe('prompts: export and import limits', () => {
  it('exports with a fixed time and keeps Vietnamese text unescaped', () => {
    const text = exportText([p('a', 'Giải thích', 'Nói "xin chào"\ndòng 2', '/w/app')], new Date(86_400_000))
    expect(text).toContain('Giải thích')
    expect(text).toContain('"exportedAt": "1970-01-02T00:00:00.000Z"')
    expect(exportText([], new Date(0))).toContain('"prompts": []')
  })
  it('caps imported rows at the max and counts the rest as skipped', () => {
    const rows = Array.from({ length: MAX_ITEMS + 3 }, (_, i) => ({ title: `t${i}`, body: 'b' }))
    const out = parseImport(rows)
    expect(out?.rows).toHaveLength(MAX_ITEMS)
    expect(out?.skipped).toBe(3)
  })
  it('normalizes line endings and falls back to prompts null then items', () => {
    expect(parseImport({ prompts: null, items: [{ title: ' a ', body: 'x\r\ny\rz' }] })).toEqual({ rows: [{ title: 'a', body: 'x\ny\nz', scope: 'all' }], skipped: 0 })
    expect(parseImport({ prompts: [], items: [{ title: 'a', body: 'x' }] })).toEqual({ rows: [], skipped: 0 })
    expect(parseImport(42)).toBeNull()
  })
})

describe('prompts: legacy rows', () => {
  it('keeps a valid absolute scope, drops rows that never fit and caps the list', () => {
    const raw = JSON.stringify([
      { name: ' Keep ', text: 'a', scope: '/w/app' },
      { name: 'x'.repeat(MAX_TITLE + 1), text: 'a' },
      { name: 'No scope', text: 'b' },
      { name: 'Num', text: 3 },
    ])
    expect(legacyRows(raw)).toEqual([
      { title: 'Keep', body: 'a', scope: '/w/app' },
      { title: 'No scope', body: 'b', scope: 'all' },
    ])
    const many = JSON.stringify(Array.from({ length: MAX_ITEMS + 5 }, (_, i) => ({ name: `n${i}`, text: 't' })))
    expect(legacyRows(many)).toHaveLength(MAX_ITEMS)
    expect(legacyRows('')).toEqual([])
  })
})

describe('prompts: palette rows with accents', () => {
  const items = [p('a', 'Giải thích lỗi', 'Explain'), p('b', 'Đổi tên biến', 'Rename', '/w/app'), p('c', 'Cafe\u0301 order', 'x')]
  it('folds decomposed and precomposed accents and đ', () => {
    expect(paletteRows(items, 'giai thich', undefined).map((r) => r.prompt.id)).toEqual(['a'])
    expect(paletteRows(items, 'GIẢI', undefined).map((r) => r.prompt.id)).toEqual(['a'])
    expect(paletteRows(items, 'doi ten', '/w/app/src').map((r) => r.prompt.id)).toEqual(['b'])
    expect(paletteRows(items, 'café', undefined).map((r) => r.prompt.id)).toEqual(['c'])
    expect(paletteRows(items, 'caf\u0065\u0301', undefined).map((r) => r.prompt.id)).toEqual(['c'])
  })
  it('ranks local before global before other scope at equal title match, hint is cut with an ellipsis', () => {
    const long = p('l', 'L', 'x'.repeat(200), '/w/a')
    const rows = paletteRows([p('g', 'k', 'k'), p('o', 'k', 'k', '/w/other'), p('l2', 'k', 'k', '/w/a')], 'k', '/w/a')
    expect(rows.map((r) => r.prompt.id)).toEqual(['l2', 'g', 'o'])
    expect(paletteRows([long], '', '/w/a')[0]!.hint).toBe(`a: ${'x'.repeat(69)}…`)
  })
})

describe('prompts: vars and insert', () => {
  it('expands in one pass over Vietnamese text and lists used vars in order', () => {
    expect(expandVars('Sửa {project} trên {branch} ở {cwd}', { project: 'đồ án', branch: '', cwd: '/w' })).toEqual({ text: 'Sửa đồ án trên {branch} ở /w', missing: ['branch'] })
    expect(usedVars('x {cwd}{branch}{cwd}{nope}')).toEqual(['cwd', 'branch'])
    expect(usedVars('')).toEqual([])
  })
  it('plans an insert for waiting, busy and unknown states and a truthy compact value', () => {
    const agent = { agent: true, live: true }
    expect(planInsert({ ...agent, status: '' }, 'p', {}).ok).toBe(true)
    expect(planInsert({ ...agent, prefill: '' }, 'p', {}).ok).toBe(true)
    expect(planInsert({ ...agent, compact: false }, 'p', {}).ok).toBe(true)
    expect(planInsert({ ...agent, compact: 0 }, 'p', {}).ok).toBe(true)
    expect(planInsert({ ...agent, compact: { a: 1 } }, 'p', {})).toEqual({ ok: false, reason: 'busy' })
    expect(planInsert({ ...agent, status: 'completed' }, 'p', {})).toEqual({ ok: false, reason: 'busy' })
  })
})
