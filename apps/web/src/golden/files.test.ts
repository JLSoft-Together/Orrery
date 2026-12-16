import { describe, expect, it } from 'vitest'
import { buildRequest, parseHttpFile, resolve } from '../features/files/lib/httpFile'
import { CHILD_PAGE, flattenTree, pathOf, pathsToDepth, previewOf } from '../features/files/lib/jsonTree'
import { previewScrollFor } from '../features/files/lib/markdownSync'
import { stepProblem } from '../features/files/lib/problems'
import { fileTick, searchRows } from '../features/files/lib/searchView'
import { onlyTag, tagOf, todoMatches } from '../features/files/lib/todoView'
import { isWithinEntry, movedPath, renamedPanePatches, sortEntries, trashedPaneKeys, visibleEntries } from '../features/files/lib/explorer/tree'
import { hitRunsQ, replaceRunsQ } from './files'

const q = (text: string, over: Partial<{ regex: boolean; caseSensitive: boolean; word: boolean }> = {}) => ({ q: text, regex: false, caseSensitive: false, word: false, ...over })

describe('search runs', () => {
  it('marks literal hits, any case', () => {
    expect(hitRunsQ('Foo foo FOO', q('foo')).filter((r) => r.hit)).toHaveLength(3)
    expect(hitRunsQ('a.b axb', q('a.b'))).toEqual([{ text: 'a.b', hit: true }, { text: ' axb', hit: false }])
    expect(hitRunsQ('abc', q('zzz'))).toEqual([{ text: 'abc', hit: false }])
    expect(hitRunsQ('abc', q(''))).toEqual([{ text: 'abc', hit: false }])
  })
  it('respects case and whole words, Vietnamese letters count as word characters', () => {
    expect(hitRunsQ('Foo foo', q('foo', { caseSensitive: true }))).toEqual([{ text: 'Foo ', hit: false }, { text: 'foo', hit: true }])
    expect(hitRunsQ('foo food foo', q('foo', { word: true, caseSensitive: true })).filter((r) => r.hit)).toHaveLength(2)
    expect(hitRunsQ('đố đố', q('đ', { word: true }))).toEqual([{ text: 'đố đố', hit: false }])
    expect(hitRunsQ('Đại đại', q('đại')).filter((r) => r.hit)).toHaveLength(2)
  })
  it('runs a regex query', () => {
    expect(hitRunsQ('a1 b22 c', q('[a-z]\\d+', { regex: true }))).toEqual([{ text: 'a1', hit: true }, { text: ' ', hit: false }, { text: 'b22', hit: true }, { text: ' c', hit: false }])
  })
  it('caps the number of runs', () => {
    const runs = hitRunsQ('x '.repeat(100), q('x'))
    expect(runs.length).toBeGreaterThan(40)
    expect(runs.length).toBeLessThan(50)
  })
  it('shows before and after for a replacement', () => {
    expect(replaceRunsQ('x oldA y oldB', q('old(\\w)', { regex: true, caseSensitive: true }), 'new$1')).toEqual([
      { text: 'x ', kind: 'plain' },
      { text: 'oldA', kind: 'del' },
      { text: 'newA', kind: 'ins' },
      { text: ' y ', kind: 'plain' },
      { text: 'oldB', kind: 'del' },
      { text: 'newB', kind: 'ins' },
    ])
    expect(replaceRunsQ('a.b', q('a.b'), '$1')).toEqual([{ text: 'a.b', kind: 'del' }, { text: '$1', kind: 'ins' }])
    expect(replaceRunsQ('ab', q('a(b)', { regex: true }), '[$&|$1|$2|$9]')).toEqual([{ text: 'ab', kind: 'del' }, { text: '[ab|b|$2|$9]', kind: 'ins' }])
    expect(replaceRunsQ('ab', q('b'), '')).toEqual([{ text: 'a', kind: 'plain' }, { text: 'b', kind: 'del' }])
  })
})

describe('search rows more', () => {
  const ms = [
    { path: 'a.ts', line: 1, col: 1, text: 'one' },
    { path: 'a.ts', line: 4, col: 1, text: 'two' },
    { path: 'b.ts', line: 2, col: 1, text: 'three' },
  ]
  it('collapses a file to its header', () => {
    expect(searchRows(ms, new Set(['a.ts'])).map((r) => r.kind)).toEqual(['file', 'file', 'match'])
    expect(searchRows([], new Set())).toEqual([])
  })
  it('ticks by skipped results', () => {
    expect(fileTick(0, 2, new Set())).toBe('all')
    expect(fileTick(0, 2, new Set([1]))).toBe('some')
    expect(fileTick(0, 2, new Set([0, 1]))).toBe('none')
  })
})

describe('todo more', () => {
  it('reads tags after multi-unit characters and not inside words', () => {
    expect(tagOf({ path: 'a', line: 1, col: 4, text: 'ơi TODO x' })).toBe('TODO')
    expect(tagOf({ path: 'a', line: 1, col: 1, text: 'xTODO FIXME' })).toBe('FIXME')
    expect(tagOf({ path: 'a', line: 1, col: 1, text: 'TODO_x' })).toBeNull()
    expect(onlyTag(todoMatches([{ path: 'a', line: 1, col: 1, text: 'HACK' }]), 'XXX')).toEqual([])
  })
})

describe('json tree more', () => {
  it('quotes odd keys and previews scalars', () => {
    expect(pathOf(['a-b', 'c', 0, 'd$e', '9x', ''])).toBe('["a-b"].c[0].d$e["9x"][""]')
    expect(previewOf('line\n"q"')).toBe('"line\\n\\"q\\""')
    expect(previewOf(1.5)).toBe('1.5')
    expect(previewOf(true)).toBe('true')
    expect(previewOf({})).toBe('{0}')
    expect(previewOf([1, 2])).toBe('[2]')
  })
  it('keeps just the branches leading to hits when filtering below an unexpanded ancestor', () => {
    const doc = { a: { x: 1, hit: 2 }, b: { y: 1 }, c: [{ hit: 1 }, { z: 1 }] }
    const { rows } = flattenTree(doc, { expanded: new Set(), filter: ' HIT ' })
    expect(rows.map((r) => r.path)).toEqual(['', 'a', 'a.hit', 'c', 'c[0]', 'c[0].hit'])
    expect(flattenTree(doc, { expanded: new Set(['']) }).rows.map((r) => r.path)).toEqual(['', 'a', 'b', 'c'])
    expect(flattenTree(5, { expanded: new Set() }).rows).toHaveLength(1)
  })
})

describe('json tree paging', () => {
  const doc = { a: { b: [1, 2, { c: true }] }, list: Array.from({ length: CHILD_PAGE + 5 }, (_, i) => i), 'x y': null }
  it('flattens only expanded containers', () => {
    const { rows } = flattenTree(doc, { expanded: new Set(['', 'a']) })
    expect(rows.map((r) => r.path)).toEqual(['', 'a', 'a.b', 'list', '["x y"]'])
  })
  it('pages long containers and caps rows', () => {
    expect(flattenTree(doc, { expanded: new Set(['', 'list']) }).rows.find((r) => r.kind === 'more')).toMatchObject({ path: 'list#more', size: 5 })
    expect(flattenTree(doc, { expanded: new Set(['', 'list']), shown: new Map([['list', 1000]]) }).rows.some((r) => r.kind === 'more')).toBe(false)
    expect(flattenTree(doc, { expanded: new Set(['', 'list']), shown: new Map([['list', 2]]) }).rows).toHaveLength(7)
    expect(flattenTree(doc, { expanded: new Set(['', 'list']), limit: 10 }).truncated).toBe(true)
  })
  it('filters by key and opens the way to hits', () => {
    const { rows } = flattenTree(doc, { expanded: new Set(), filter: 'C' })
    expect(rows.map((r) => r.path)).toEqual(['', 'a', 'a.b', 'a.b[2]', 'a.b[2].c'])
    expect(rows.filter((r) => r.hit).map((r) => r.path)).toEqual(['a.b[2].c'])
  })
  it('expands to a depth', () => {
    expect([...pathsToDepth(doc, 1)]).toEqual(['', 'a', 'list'])
    expect(pathsToDepth(doc, 3, 2).size).toBe(2)
  })
})

describe('http more', () => {
  it('resolves placeholders without dynamic names', () => {
    expect(resolve('{{ a }}/{{b}}/{{c}}', { a: '1', b: '{{a}}2', token: 'zz' })).toEqual({ text: '1/12/{{c}}', shown: '1/12/{{c}}', missing: ['c'] })
    expect(resolve('{{token}}', { token: 'zz' })).toEqual({ text: 'zz', shown: '•••', missing: [] })
    expect(resolve('{{a}}', { a: '{{a}}' }).text).toBe('{{a}}')
    expect(resolve('{ {a}} {{}} {{a b}}', { a: '1' }).text).toBe('{ {a}} {{}} {{a b}}')
  })
  it('builds a request with file variables over env', () => {
    const file = parseHttpFile('@host = http://h\n\nPOST {{host}}/x?k={{apiKey}}\nX-A: {{missing}}\n\n{{host}}\n')
    const req = file.requests[0]!
    const b = buildRequest(req, file.vars, { host: 'http://env', apiKey: 'K1' })
    expect(b.url).toBe('http://h/x?k=K1')
    expect(b.shown.url).toBe('http://h/x?k=•••')
    expect(b.missing).toEqual(['missing'])
  })
  it('parses names, handlers, bare urls and continuation lines', () => {
    const text = ['# @name first', 'GET http://a/b', '  ?x=1', '  &y=2', 'Accept: */*', '# c', '', '{"k":1}', '', '> {% client.log(1) %}', '', '###  second ', 'http://c/d HTTP/1.1', '', '### third', '// comment only', '', '###', 'DELETE /gone HTTP/2', '<> out.json'].join('\r\n')
    const f = parseHttpFile(text)
    expect(f.requests.map((r) => [r.name, r.method, r.url, r.line, r.startLine, r.endLine])).toEqual([
      ['first', 'GET', 'http://a/b?x=1&y=2', 2, 1, 11],
      ['second', 'GET', 'http://c/d', 13, 12, 14],
      [null, 'DELETE', '/gone', 19, 18, 20],
    ])
    expect(f.requests[0]!.body).toBe('{"k":1}')
    expect(f.requests[0]!.headers).toEqual([['Accept', '*/*']])
  })
})

describe('markdown sync and problems more', () => {
  it('interpolates between anchors and falls back to the line ratio', () => {
    const anchors = [{ line: 1, top: 0 }, { line: 11, top: 100 }, { line: 21, top: 400 }]
    expect(previewScrollFor(anchors, 6, 30, 1000, 200)).toBe(50)
    expect(previewScrollFor(anchors, 16, 30, 1000, 200)).toBe(250)
    expect(previewScrollFor(anchors, 25, 30, 1000, 200)).toBe(640)
    expect(previewScrollFor([], 16, 30, 1000, 200)).toBe(400)
    expect(previewScrollFor(anchors, 6, 30, 100, 200)).toBe(0)
    expect(previewScrollFor(anchors, 1000, 30, 1000, 200)).toBe(800)
  })
  it('steps over empty and single item lists', () => {
    const one = [{ file: 'a', line: 5, col: 1, message: 'm', severity: 'error' as const }]
    expect(stepProblem(one, 5, 1)).toBe(0)
    expect(stepProblem(one, 5, -1)).toBe(0)
    expect(stepProblem(one, 1, -1)).toBe(0)
    expect(stepProblem([], 1, -1)).toBe(-1)
  })
})

describe('explorer tree more', () => {
  const e = (name: string, directory = false) => ({ name, path: `/r/${name}`, directory, outOfRoot: false })
  it('sorts accents and digits at base strength with a code-unit tie-break', () => {
    expect(sortEntries([e('Zeta'), e('éclair'), e('eclair'), e('Eclair'), e('a10'), e('a2'), e('Äpfel'), e('apple')]).map((x) => x.name)).toEqual(['a10', 'a2', 'Äpfel', 'apple', 'Eclair', 'eclair', 'éclair', 'Zeta'])
    expect(visibleEntries([e('.git', true), e('dist', true), e('.x'), e('y')], true).map((x) => x.name)).toEqual(['.x', 'y'])
  })
  it('moves paths across separators and case on drive paths', () => {
    expect(movedPath('C:\\a\\b\\c.ts', 'c:/a/b', 'C:\\x\\y')).toBe('C:\\x\\y\\c.ts')
    expect(movedPath('/a/b/c.ts', '/a/b/', '/q')).toBe('/q/c.ts')
    expect(movedPath('/a/bc.ts', '/a/b', '/q')).toBeNull()
    expect(movedPath('/a/b', '/a/b', '/q')).toBe('/q')
    expect(isWithinEntry('/a/b/c', '/a/b')).toBe(true)
    expect(isWithinEntry('/a/x', '/a/b')).toBe(false)
  })
  it('patches only the viewer panes inside a renamed entry', () => {
    const panes = [
      { key: 'p1', kind: 'file', path: '/a/b/x.ts' },
      { key: 'p2', kind: 'term', cwd: '/a/b' },
      { key: 'p3', kind: 'run', cwd: '/a/b/app', root: '/a/b' },
      { key: 'p4', kind: 'log', path: '/z' },
      { key: 'p5' },
    ]
    expect(renamedPanePatches(panes, '/a/b', '/a/c')).toEqual([
      { key: 'p1', patch: { path: '/a/c/x.ts' } },
      { key: 'p3', patch: { cwd: '/a/c/app', root: '/a/c' } },
    ])
    expect(trashedPaneKeys(panes, '/a/b')).toEqual(['p1'])
  })
})
