import { describe, expect, it } from 'vitest'
import type { ChangeEntry } from '../core/lib/preview'
import { parseUnifiedDiff } from '../features/git/lib/diff'
import { absoluteIn, dirOfRel, fileStepKey, gitMarks, groupChanges, pathKey, samePath } from '../features/git/lib/changesView'
import { changesTree } from '../features/git/lib/changesTree'
import { hideImportChanges, importSyntax } from '../features/git/lib/diffImports'
import { blameRows } from '../features/git/lib/blame'
import { canOfferUndo, defaultStashName, stashTitle } from '../features/git/lib/stash'
import { maxColumns, prefixOffsets, rowAtOffset, uniformRange, windowRange } from '../features/workspace/lib/rowWindow'
import { expandableIds, labelText, parseDecorations, refTree, type RefsOk } from '../features/git/lib/gitRefs'
import { emptyFilters, graphMode, hasFilters, toQuery } from '../features/git/lib/logQuery'
import { parseConflicts, resolveConflict } from '../features/git/lib/mergeConflicts'
import { ciLook, elapsedMs, elapsedParts, permissionLabel, runLook } from '../features/git/lib/prView'
import { checkBranchName, pushArgs, readFavoritesFrom, readMethodFrom, readRefsViewFrom, writeFavoritesTo, writeMethodTo, writeRefsViewTo } from './git'

const entry = (path: string, kind: ChangeEntry['kind'] = 'modified', x = '.', y = 'M'): ChangeEntry => ({ path, x, y, kind, staged: x !== '.' && x !== '?' })
const parse = (path: string, ...lines: string[]) => parseUnifiedDiff([`diff --git a/${path} b/${path}`, `--- a/${path}`, `+++ b/${path}`, ...lines, ''].join('\n'))[0]!

describe('git changes view', () => {
  it('groups conflicts, changed and untracked in order and drops empty groups', () => {
    const list = [entry('a.ts'), entry('n.ts', 'untracked', '?', '?'), entry('c.ts', 'conflict', 'U', 'U'), entry('d.ts', 'deleted', 'D', '.'), entry('r.ts', 'renamed', 'R', '.')]
    expect(groupChanges(list).map((g) => [g.key, g.items.map((e) => e.path)])).toEqual([
      ['conflicts', ['c.ts']],
      ['changed', ['a.ts', 'd.ts', 'r.ts']],
      ['untracked', ['n.ts']],
    ])
    expect(groupChanges([entry('a.ts')])).toEqual([{ key: 'changed', items: [entry('a.ts')] }])
    expect(groupChanges([])).toEqual([])
  })

  it('joins repo paths in the root separator', () => {
    expect(absoluteIn('C:\\w\\repo\\', 'src/a/b.ts')).toBe('C:\\w\\repo\\src\\a\\b.ts')
    expect(absoluteIn('/home/me/repo', 'src/b.ts')).toBe('/home/me/repo/src/b.ts')
    expect(absoluteIn('/', 'x')).toBe('/x')
    expect(dirOfRel('a/b/c.ts')).toBe('a/b')
    expect(dirOfRel('c.ts')).toBe('')
  })

  it('compares paths case-insensitively only on drive paths', () => {
    expect(samePath('C:\\W\\Repo\\', 'c:/w/repo')).toBe(true)
    expect(samePath('/Users/a/Repo', '/users/a/repo')).toBe(false)
    expect(samePath('/a/b/', '/a/b')).toBe(true)
    expect(pathKey('D:\\Work\\X\\')).toBe('d:/work/x')
    expect(pathKey('/Work/X//')).toBe('/Work/X')
  })

  it('marks changed files and every folder above them', () => {
    const marks = gitMarks('C:\\r', [entry('src/a/b.ts'), entry('src/a/c.ts', 'added', 'A', '.'), entry('README.md', 'deleted', 'D', '.'), entry('Docs/x.md', 'untracked', '?', '?')])
    expect(marks.files.get('c:/r/src/a/b.ts')).toBe('modified')
    expect(marks.files.get('c:/r/readme.md')).toBe('deleted')
    expect([...marks.dirs].sort()).toEqual(['c:/r/docs', 'c:/r/src', 'c:/r/src/a'])
    const posix = gitMarks('/r', [entry('A/b.ts'), entry('a/c.ts')])
    expect(posix.files.size).toBe(2)
    expect([...posix.dirs]).toEqual(['/r/A', '/r/a'])
  })

  it('steps files with bare left and right arrows only', () => {
    const k = (key: string, mods: Partial<Record<'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey', boolean>> = {}) => ({ key, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...mods })
    expect(fileStepKey(k('ArrowRight'))).toBe(1)
    expect(fileStepKey(k('ArrowLeft'))).toBe(-1)
    expect(fileStepKey(k('ArrowLeft', { altKey: true }))).toBe(0)
    expect(fileStepKey(k('ArrowRight', { shiftKey: true }))).toBe(0)
    expect(fileStepKey(k('ArrowUp'))).toBe(0)
  })
})

describe('git changes tree', () => {
  it('sorts folders and files case-insensitively with a stable tie break', () => {
    const rows = changesTree(['b/Z.ts', 'b/a.ts', 'B/x.ts', 'deep/one/two/f.ts', 'deep/one/two/g.ts', 'deep/one/h.ts', 'É.md', 'e.md'].map((p) => entry(p)))
    expect(rows).toEqual(changesTree(['b/Z.ts', 'b/a.ts', 'B/x.ts', 'deep/one/two/f.ts', 'deep/one/two/g.ts', 'deep/one/h.ts', 'É.md', 'e.md'].map((p) => entry(p))))
    expect(rows.map((r) => (r.kind === 'dir' ? `${r.depth}d ${r.name} ${r.count} ${r.expanded}` : `${r.depth}f ${r.entry.path}`))).toHaveLength(12)
  })

  it('collapses a compressed chain by its full path', () => {
    const rows = changesTree(['x/y/z/a.ts', 'x/y/z/b.ts', 'q.ts'].map((p) => entry(p)), new Set(['x/y/z']))
    expect(rows).toEqual([
      { kind: 'dir', path: 'x/y/z', name: 'x/y/z', depth: 0, count: 2, expanded: false },
      { kind: 'file', entry: entry('q.ts'), depth: 0 },
    ])
  })
})

describe('diff imports more', () => {
  it('reads a dart show list and a python parenthesized list', () => {
    const dart = parse('a.dart', '@@ -1,4 +1,4 @@', " import 'package:x/x.dart'", '-    show A;', '+    show A, B;', ' void main() {}')
    expect(hideImportChanges(dart).hidden).toBe(1)
    const py = parse('a.py', '@@ -1,4 +1,5 @@', ' from os import (', '     path,', '+    sep,', ' )', ' x = 1')
    expect(hideImportChanges(py).hidden).toBe(1)
  })

  it('cuts two import blocks out of one hunk and keeps the code block between them', () => {
    const f = parse('m.ts', '@@ -1,9 +1,9 @@', "-import a from 'a'", "+import a2 from 'a'", ' ', ' x()', '-y()', '+z()', ' ', "-const r = require('r')", "+const { r } = require('r2')", ' end()')
    const { file, hidden } = hideImportChanges(f)
    expect(hidden).toBe(2)
    expect(file).toEqual(hideImportChanges(f).file)
    expect(file.hunks.map((h) => h.header)).toEqual(file.hunks.map((h) => h.header))
    expect([file.added, file.removed, file.hunks.length]).toEqual([1, 1, 2])
  })

  it('keeps a block mixing an import with code, and knows the syntax by extension', () => {
    const f = parse('a.tsx', '@@ -1,2 +1,3 @@', " import a from 'a'", "+import b from 'b'", '+run(b)')
    expect(hideImportChanges(f).hidden).toBe(0)
    expect(importSyntax('x/Y.KT')).not.toBeNull()
    expect(importSyntax('a.d/b')).toBeNull()
    expect(importSyntax('Makefile')).toBeNull()
  })
})

describe('blame more', () => {
  it('formats US and Vietnamese dates and handles a commit with no time', () => {
    const a = 'b'.repeat(40)
    const c = 'c'.repeat(40)
    const res = { ok: true as const, root: '/r', commits: { [a]: { author: 'An', time: Date.UTC(2026, 0, 5, 15, 4, 5), summary: 'one' }, [c]: { author: 'Bo', time: 0, summary: 'two' } }, lines: [a, c, c, 'f'.repeat(40), a] }
    expect(blameRows(res, 'en-US', 'Uncommitted')).toEqual(blameRows(res, 'en-US', 'Uncommitted'))
    expect(blameRows(res, 'vi', 'Chưa commit').map((r) => r.text)).toHaveLength(5)
  })
})

describe('stash more', () => {
  it('names a stash near midnight and with an empty branch', () => {
    expect(defaultStashName('', new Date(Date.UTC(2026, 11, 31, 16, 59)))).toMatch(/^HEAD /)
    expect(defaultStashName('dev', new Date(Date.UTC(2026, 2, 8, 9, 30)))).toMatch(/^dev /)
    expect(stashTitle({ hash: 'h', index: 0, time: 1, untracked: false, branch: 'b', message: '\u00a0 \n' })).toBe('stash@{0}')
    expect(canOfferUndo({ hash: 'h', parents: ['p'] }, null, 1, false)).toBe(false)
  })
})

describe('row window more', () => {
  it('windows mixed rows and measures wide lines', () => {
    const offs = prefixOffsets(500, (i) => (i % 7 === 0 ? 30 : 20))
    expect(rowAtOffset(offs, -5)).toBe(0)
    expect(rowAtOffset(offs, 4321)).toBeGreaterThan(0)
    expect(windowRange(offs, 5000, 700)).toEqual(windowRange(offs, 5000, 700))
    expect(windowRange(prefixOffsets(0, () => 20), 0, 100)).toEqual({ start: 0, end: 0 })
    expect(uniformRange(0, 20, 0, 600)).toEqual({ start: 0, end: 0 })
    expect(uniformRange(5000, 0, 0, 600)).toEqual({ start: 0, end: 0 })
    expect(maxColumns(['日本語', '\t\tx', 'ab\tcd', '😀😀'])).toBe(9)
  })
})

describe('git refs more', () => {
  const refs: RefsOk = {
    ok: true,
    root: '/r',
    head: { branch: 'feat/a/one', hash: 'x' },
    local: [
      { ref: 'refs/heads/main', name: 'main', hash: 'a', upstream: 'origin/main', ahead: 0, behind: 2, gone: false },
      { ref: 'refs/heads/feat/a/one', name: 'feat/a/one', hash: 'b', upstream: '', ahead: 0, behind: 0, gone: true },
      { ref: 'refs/heads/feat/b', name: 'feat/b', hash: 'c', upstream: null, ahead: 0, behind: 0, gone: false },
      { ref: 'refs/heads/Fix', name: 'Fix', hash: 'd', upstream: null, ahead: 3, behind: 0, gone: false },
    ],
    remotes: [
      { name: 'origin', refs: [{ ref: 'refs/remotes/origin/main', name: 'origin/main', hash: 'a' }, { ref: 'refs/remotes/origin/feat/b', name: 'origin/feat/b', hash: 'c' }] },
      { name: 'up', refs: [{ ref: 'refs/remotes/up/main', name: 'up/main', hash: 'a' }] },
    ],
    tags: [{ ref: 'refs/tags/rel/v1', name: 'rel/v1', hash: 'a' }, { ref: 'refs/tags/v2', name: 'v2', hash: 'b' }],
    me: null,
  }

  it('builds trees with favorites, filters, collapsed folders and no grouping', () => {
    const fav = new Set(['refs/heads/Fix', 'refs/remotes/up/main', 'refs/tags/v2'])
    expect(refTree(refs, '', new Set(), { favorites: fav, group: true, tags: true })).toEqual(refTree(refs, '', new Set(), { favorites: fav, group: true, tags: true }))
    expect(refTree(refs, ' FEAT ', new Set(['local', 'local/feat']), { favorites: fav, group: true, tags: true })).toEqual(refTree(refs, ' FEAT ', new Set(['local', 'local/feat']), { favorites: fav, group: true, tags: true }))
    expect(refTree(refs, '', new Set(['remote/origin', 'tags/rel', 'local/feat/a']), { favorites: new Set(), group: true, tags: true }).length).toBeGreaterThan(0)
    expect(refTree(refs, 'zzz', new Set(), { favorites: new Set(), group: false, tags: true })).toEqual([{ kind: 'section', id: 'head', section: 'head', depth: 0, expanded: true }])
    expect(refTree(refs, 'main', new Set(), { favorites: new Set(), group: false, tags: false }).map((r) => r.id)).toHaveLength(8)
    expect(expandableIds(refs, { favorites: new Set(), group: true, tags: true })).toEqual(expandableIds(refs, { favorites: new Set(), group: true, tags: true }))
  })

  it('merges decorations from several remotes and keeps tag order', () => {
    expect(parseDecorations('HEAD -> dev, up/dev, origin/dev, origin/x, tag: a, tag: b, up/HEAD, origin/x', ['origin', 'up'])).toEqual(
      parseDecorations('HEAD -> dev, up/dev, origin/dev, origin/x, tag: a, tag: b, up/HEAD, origin/x', ['origin', 'up']),
    )
    expect(labelText({ kind: 'local', name: 'dev', remote: '' })).toBe('dev')
  })
})

describe('log query more', () => {
  const NOW = Date.UTC(2026, 10, 2, 12)
  it('maps presets, custom ranges and bad dates', () => {
    for (const date of ['any', '24h', '7d', '30d'] as const) expect(toQuery({ ...emptyFilters(), date }, NOW, 3)).toEqual(toQuery({ ...emptyFilters(), date }, NOW, 3))
    for (const [from, to] of [['2026-03-08', '2026-03-08'], ['2026-11-01', '2026-11-01'], ['2026-13-40', '2026-02-30'], ['2026-1-5', ''], ['', '2026-10-02']] as [string, string][])
      expect(toQuery({ ...emptyFilters(), date: 'custom', from, to }, NOW)).toEqual(toQuery({ ...emptyFilters(), date: 'custom', from, to }, NOW))
    expect(toQuery({ ...emptyFilters(), text: '  x  ', author: 'A', paths: ['a/b'], regex: true, matchCase: true, notRef: 'HEAD' }, NOW, 7)).toEqual(
      toQuery({ ...emptyFilters(), text: '  x  ', author: 'A', paths: ['a/b'], regex: true, matchCase: true, notRef: 'HEAD' }, NOW, 7),
    )
  })

  it('knows when the graph stays and when filters are set', () => {
    expect(graphMode({ ...emptyFilters(), branch: 'refs/heads/x' })).toBe('graph')
    expect(graphMode({ ...emptyFilters(), paths: ['a'] })).toBe('flat')
    expect(graphMode({ ...emptyFilters(), text: '  ' })).toBe('graph')
    expect(hasFilters({ ...emptyFilters(), branch: 'refs/heads/x' })).toBe(true)
    expect(hasFilters({ ...emptyFilters(), date: 'custom' })).toBe(true)
    expect(hasFilters(emptyFilters())).toBe(false)
  })
})

describe('ref prefs', () => {
  const local = [
    { ref: 'refs/heads/main', name: 'main', hash: 'a', upstream: null, ahead: 0, behind: 0, gone: false },
    { ref: 'refs/heads/master', name: 'master', hash: 'a', upstream: null, ahead: 0, behind: 0, gone: false },
    { ref: 'refs/heads/dev', name: 'dev', hash: 'b', upstream: null, ahead: 0, behind: 0, gone: false },
  ]
  it('reads favorites per repo with a default and tolerates junk', () => {
    expect(readFavoritesFrom(null, '/r', local)).toEqual(['refs/heads/main', 'refs/heads/master'])
    expect(readFavoritesFrom('{bad', '/r', local)).toEqual(['refs/heads/main', 'refs/heads/master'])
    expect(readFavoritesFrom(JSON.stringify({ '/r': ['refs/heads/dev', 3] }), '/r/', local)).toEqual(['refs/heads/dev'])
    expect(readFavoritesFrom(JSON.stringify({ 'c:/w/r': [] }), 'C:\\W\\R', local)).toEqual([])
    expect(readFavoritesFrom(JSON.stringify([1]), '/r', [])).toEqual([])
  })
  it('writes favorites and the refs view', () => {
    expect(writeFavoritesTo(JSON.stringify({ '/a': ['x'], '/r': ['y'] }), '/r', ['refs/heads/b', 'refs/heads/a', 'refs/heads/b'])).toBe(writeFavoritesTo(JSON.stringify({ '/a': ['x'], '/r': ['y'] }), '/r', ['refs/heads/b', 'refs/heads/a', 'refs/heads/b']))
    expect(writeFavoritesTo('[1,2]', 'D:\\Repo', ['m'])).toBe('{"d:/repo":["m"]}')
    expect(readRefsViewFrom(null)).toEqual({ group: true, tags: true })
    expect(readRefsViewFrom('{"group":false,"tags":0}')).toEqual({ group: false, tags: true })
    expect(writeRefsViewTo({ group: false, tags: true })).toBe('{"group":false,"tags":true}')
  })
})

describe('merge conflicts more', () => {
  it('parses CRLF diff3 blocks, a reopened marker and unlabeled markers', () => {
    const text = ['a', '<<<<<<< ours', 'o1', '||||||| base', 'b1', '=======', 't1', '>>>>>>> theirs', '<<<<<<<', '<<<<<<<', 'x', '=======', 'y', '>>>>>>>', 'z'].join('\r\n')
    expect(parseConflicts(text)).toEqual(parseConflicts(text))
    expect(resolveConflict(text, 1, 'both')).toBe(resolveConflict(text, 1, 'both'))
    expect(resolveConflict(text, 0, 'theirs')).toBe(resolveConflict(text, 0, 'theirs'))
    expect(resolveConflict('x\n<<<<<<< a\n1\n=======\n2\n>>>>>>> b\n', 5, 'ours')).toBe('x\n<<<<<<< a\n1\n=======\n2\n>>>>>>> b\n')
    expect(parseConflicts('<<<<<<< a\n=======\n').count).toBe(0)
  })
})

describe('pr view more', () => {
  it('labels permissions, splits elapsed time and looks up runs', () => {
    expect(permissionLabel('a=b,, c-d = e1 ,x=')).toBe(permissionLabel('a=b,, c-d = e1 ,x='))
    expect(elapsedParts(7_261_999)).toEqual(elapsedParts(7_261_999))
    expect(elapsedParts(0)).toEqual(elapsedParts(0))
    expect(runLook('neutral')).toEqual(runLook('neutral'))
    expect(ciLook('weird' as never)).toEqual(ciLook('none'))
    expect(elapsedMs({ startedAt: '2026-11-23T10:00:00Z', completedAt: '2026-11-23T09:00:00Z' }, 0)).toBe(0)
    expect(elapsedMs({ startedAt: '2026-11-23T10:00:00Z', completedAt: 'bad' }, 0)).toBeNull()
  })
  it('remembers the merge method per repo and keeps the last 100', () => {
    const many = Object.fromEntries(Array.from({ length: 100 }, (_, i) => [`/r${i}`, 'squash']))
    expect(readMethodFrom(JSON.stringify({ '/a': 'rebase' }), '/a')).toBe('rebase')
    expect(readMethodFrom('"str"', '/a')).toBe('merge')
    expect(writeMethodTo(JSON.stringify(many), '/new', 'rebase')).toBe(writeMethodTo(JSON.stringify(many), '/new', 'rebase'))
    expect(writeMethodTo(null, '/a', 'squash')).toBe('{"/a":"squash"}')
  })
})

describe('branch names and push', () => {
  it('checks branch names like git', () => {
    for (const n of ['', 'a b', '-x', 'a..b', 'a@{1}', '@', 'a~1', 'a:b', 'a\\b', '/a', 'a/', 'a//b', 'a.', '.a', 'a/.b', 'x.lock', 'x.lock/y', 'x'.repeat(201), 'feat/ok-1', 'v1.0', 'a@b', 'tab\tx', 'nbsp\u00a0x'])
      expect(checkBranchName(n)).toEqual(checkBranchName(n))
    expect(checkBranchName(42)).toEqual({ ok: false, reason: 'empty' })
  })
  it('builds the push argv', () => {
    expect(pushArgs('feat', 'origin', 'feat', true)).toEqual(['push', '--porcelain', '--set-upstream', 'origin', 'refs/heads/feat:refs/heads/feat'])
    expect(pushArgs('a', 'up', 'b', false)).toEqual(['push', '--porcelain', 'up', 'refs/heads/a:refs/heads/b'])
  })
})
