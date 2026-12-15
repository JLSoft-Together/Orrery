import { describe, expect, it } from 'vitest'
import type { ToolSpan } from '@ccm/shared'
import { buildCrossClashes, CROSS_WINDOW_MS, crossEditorsOf, crossMessage, crossPushOf, mergeClashes, missingReal, parseRealPaths, realKeyOf, recentEditPaths, rememberReal, safePeerName, type CrossTerm } from './crossTouch'

const NOW = Date.parse('2026-12-15T10:00:00.000Z')
const iso = (offsetMs: number) => new Date(NOW + offsetMs).toISOString()
let n = 0
const span = (terminalId: string, path: string, access: 'edit' | 'read', offset = -1000): ToolSpan => ({
  id: `s${++n}`,
  terminalId,
  agentId: `${terminalId}:main`,
  tool: access === 'edit' ? 'Edit' : 'Read',
  start: iso(offset),
  path,
  access,
})
const terms = (o: Record<string, CrossTerm>) => new Map(Object.entries(o))
const A: CrossTerm = { name: 'alpha', cwd: '/work/app', agent: 'claude' }
const B: CrossTerm = { name: 'beta', cwd: '/work/lib', agent: 'codex' }

describe('buildCrossClashes', () => {
  it('flags two panes editing one file within 10 minutes even when idle', () => {
    const out = buildCrossClashes([span('a', '/x/f.ts', 'edit', -540_000), span('b', '/x/f.ts', 'edit', -1000)], terms({ a: A, b: B }), NOW)
    expect(out).toHaveLength(1)
    expect(out[0]).toMatchObject({ cross: true, crossProject: true, path: '/x/f.ts' })
    expect(out[0]!.peers.map((p) => p.terminalId)).toEqual(['b', 'a'])
  })

  it('ignores edits older than 10 minutes, reads, one editor and unknown terminals', () => {
    expect(buildCrossClashes([span('a', '/x/f.ts', 'edit', -CROSS_WINDOW_MS - 1), span('b', '/x/f.ts', 'edit')], terms({ a: A, b: B }), NOW)).toEqual([])
    expect(buildCrossClashes([span('a', '/x/f.ts', 'edit'), span('b', '/x/f.ts', 'read')], terms({ a: A, b: B }), NOW)).toEqual([])
    expect(buildCrossClashes([span('a', '/x/f.ts', 'edit'), span('a', '/x/f.ts', 'edit', -5000)], terms({ a: A }), NOW)).toEqual([])
    expect(buildCrossClashes([span('a', '/x/f.ts', 'edit'), span('z', '/x/f.ts', 'edit')], terms({ a: A }), NOW)).toEqual([])
  })

  it('merges two spellings of one physical file through the real path', () => {
    const known = new Map<string, string | null>([['/proj/b/shared/f.ts', '/proj/a/shared/f.ts']])
    const spans = [span('a', '/proj/a/shared/f.ts', 'edit'), span('b', '/proj/b/shared/f.ts', 'edit')]
    expect(buildCrossClashes(spans, terms({ a: A, b: B }), NOW)).toEqual([])
    const out = buildCrossClashes(spans, terms({ a: A, b: B }), NOW, realKeyOf(known))
    expect(out).toHaveLength(1)
    expect(out[0]!.fileKey).toBe('/proj/a/shared/f.ts')
  })

  it('same folder is not marked crossProject', () => {
    const out = buildCrossClashes([span('a', '/x/f.ts', 'edit'), span('b', '/x/f.ts', 'edit')], terms({ a: A, b: { ...B, cwd: '/work/app/' } }), NOW)
    expect(out[0]!.crossProject).toBe(false)
  })
})

describe('mergeClashes', () => {
  it('keeps the base clash when both lists hold the same file', () => {
    const base = [{ fileKey: 'k', path: '/k', peers: [] }]
    const cross = [{ fileKey: 'k', path: '/k', peers: [], cross: true }, { fileKey: 'j', path: '/j', peers: [], cross: true }]
    expect(mergeClashes(base, cross).map((c) => c.fileKey)).toEqual(['k', 'j'])
    expect(mergeClashes(base, cross)[0]!.cross).toBeUndefined()
  })
})

describe('crossEditorsOf', () => {
  const spans = [span('b', '/x/f.ts', 'edit', -60_000), span('c', '/x/f.ts', 'edit', -30_000), span('d', '/x/f.ts', 'edit', -20_000), span('b', '/x/g.ts', 'edit')]
  const t = terms({ a: A, b: B, c: { name: 'gamma', cwd: '/work/app', agent: 'claude' }, d: { name: 'delta\n"x"', cwd: '/work/c' } })
  it('lists other-folder editors of the physical file, newest first, without absolute paths', () => {
    const out = crossEditorsOf(spans, t, NOW, (p) => p, '/x/f.ts', { terminalId: 'a', cwd: '/work/app' })
    expect(out.map((e) => e.name)).toEqual(['delta x', 'beta'])
    expect(out[0]).toMatchObject({ project: 'c', agent: 'shell' })
    expect(out[1]).toMatchObject({ project: 'lib', agent: 'codex', editedAt: iso(-60_000) })
    expect(JSON.stringify(out)).not.toContain('/work')
  })
  it('never lists the caller', () => {
    expect(crossEditorsOf(spans, t, NOW, (p) => p, '/x/f.ts', { terminalId: 'b', cwd: '/work/lib' }).map((e) => e.name)).toEqual(['delta x', 'gamma'])
  })
})

describe('real path cache helpers', () => {
  it('asks only for unknown recent edit paths and remembers misses as null', () => {
    const paths = recentEditPaths([span('a', '/a', 'edit'), span('a', '/r', 'read'), span('a', '/old', 'edit', -CROSS_WINDOW_MS - 5)], terms({ a: A }), NOW)
    expect(paths).toEqual(['/a'])
    const known = new Map<string, string | null>()
    expect(missingReal(['/a', '/b'], known)).toEqual(['/a', '/b'])
    rememberReal(known, ['/a', '/b'], { '/a': '/real/a' })
    expect(known.get('/a')).toBe('/real/a')
    expect(known.get('/b')).toBeNull()
    expect(missingReal(['/a', '/b', '/c'], known)).toEqual(['/c'])
  })
  it('parses only string values', () => {
    expect(parseRealPaths({ '/a': '/b', '/c': 5, '/d': '' })).toEqual({ '/a': '/b' })
    expect(parseRealPaths([1])).toEqual({})
    expect(parseRealPaths(null)).toEqual({})
  })
})

describe('message', () => {
  it('cleans the peer name and carries a compact file name only', () => {
    expect(safePeerName('a"b\nc\\d')).toBe('a b c d')
    expect(safePeerName('')).toBe('another pane')
    expect(crossMessage('src/a.ts', 'beta')).toContain('("beta") edited src/a.ts')
  })
})

describe('crossPushOf', () => {
  const clash = (crossProject: boolean) => ({ fileKey: '/real/shared/main.rs', path: '/Users/me/work/api/shared/main.rs', peers: [{ terminalId: 't2', name: 'B', at: 2 }, { terminalId: 't1', name: 'A', at: 1 }], cross: true, crossProject })
  const cwd: Record<string, string> = { t1: '/Users/me/work/api', t2: '/Users/me/work/web/' }

  it('keeps only the base file name, both project names and the newest editor, never a path', () => {
    const p = crossPushOf(clash(true), (id) => cwd[id])
    expect(p).toEqual({ file: 'main.rs', projects: ['api', 'web'], terminalId: 't2' })
    expect(JSON.stringify(p)).not.toContain('/')
  })

  it('is null for a same-project clash or when no second project is known', () => {
    expect(crossPushOf(clash(false), (id) => cwd[id])).toBeNull()
    expect(crossPushOf(clash(true), (id) => (id === 't2' ? cwd.t2 : undefined))).toBeNull()
    expect(crossPushOf(clash(true), () => '/Users/me/work/api')).toBeNull()
  })
})
