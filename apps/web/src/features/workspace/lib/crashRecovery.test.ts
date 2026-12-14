import { describe, expect, it } from 'vitest'
import { buildInterrupted, collectTails, crashDetected, INTERRUPTED_VERSION, isStale, maskTail, parseInterrupted, planReopen, resumeCommand, type SnapLike } from './crashRecovery'

const ID = '0f8fad5b-d9cb-469f-a165-70867728950e'
const ID2 = '1f8fad5b-d9cb-469f-a165-70867728950e'

const snap = (): SnapLike => ({
  at: '2026-12-14T10:00:00.000Z',
  panes: [
    { key: 'a', preset: 'claude', cwd: '/w/app', resume: ID },
    { key: 'b', preset: 'codex', cwd: '/w/app', resume: ID2 },
    { key: 'c', preset: 'shell', cwd: '/w/other' },
    { key: 'd', preset: 'claude', cwd: '/w/x' },
    { key: 'v', preset: 'shell', cwd: '/w/app', kind: 'browser' },
  ],
  tabs: [
    { key: 't1', root: { dir: 'row', ratio: 0.5, a: { pane: 'a' }, b: { dir: 'col', ratio: 0.5, a: { pane: 'b' }, b: { pane: 'v' } } } as never, focus: 'a' },
    { key: 't2', root: { dir: 'row', ratio: 0.5, a: { pane: 'c' }, b: { pane: 'd' } } as never, focus: 'c' },
  ],
})

describe('resumeCommand', () => {
  it('builds claude and codex commands', () => {
    expect(resumeCommand('claude', ID)).toBe(`claude --resume ${ID}`)
    expect(resumeCommand('codex', ID)).toBe(`codex resume ${ID}`)
  })
  it('refuses missing, malformed and shell sessions', () => {
    expect(resumeCommand('claude', undefined)).toBeNull()
    expect(resumeCommand('claude', 'x; rm -rf /')).toBeNull()
    expect(resumeCommand('shell', ID)).toBeNull()
  })
})

describe('crashDetected', () => {
  it('is false on a clean exit or without a snapshot', () => {
    expect(crashDetected(false, snap())).toBe(false)
    expect(crashDetected(true, null)).toBe(false)
  })
  it('is true when unclean with terminal panes', () => {
    expect(crashDetected(true, snap())).toBe(true)
  })
})

describe('maskTail', () => {
  it('keeps only the last 20 non-empty lines', () => {
    const lines = Array.from({ length: 30 }, (_, i) => `line ${i}`).concat(['', '  '])
    const out = maskTail(lines).split('\n')
    expect(out).toHaveLength(20)
    expect(out[0]).toBe('line 10')
    expect(out[19]).toBe('line 29')
  })
  it('masks tokens, emails and user paths', () => {
    const out = maskTail(['key sk-abcdefghijklmnop1234', 'mail me@corp.com', 'open /Users/jin/work', 'password=hunter2xyz'])
    expect(out).not.toContain('sk-abcdefghijklmnop1234')
    expect(out).not.toContain('me@corp.com')
    expect(out).not.toContain('/Users/jin')
    expect(out).not.toContain('hunter2xyz')
  })
})

describe('collectTails', () => {
  it('masks per pane and skips empty output', () => {
    const out = collectTails(['a', 'b'], (k) => (k === 'a' ? ['ghp_abcdefghijklmnopqrstuvwx'] : ['', ' ']))
    expect(Object.keys(out)).toEqual(['a'])
    expect(out.a).not.toContain('ghp_')
  })
})

describe('buildInterrupted', () => {
  it('returns null when clean', () => {
    expect(buildInterrupted(false, snap(), null)).toBeNull()
  })
  it('lists terminal panes with session ids and tails, dropping views', () => {
    const tails = { v: INTERRUPTED_VERSION, at: '', tails: { a: 'out a', c: 'out c' } }
    const s = buildInterrupted(true, snap(), tails)!
    expect(s.panes.map((p) => p.key)).toEqual(['a', 'b', 'c', 'd'])
    expect(s.panes[0]).toMatchObject({ sessionId: ID, tail: 'out a', cwd: '/w/app' })
    expect(s.panes[2]!.sessionId).toBeUndefined()
    expect(s.panes[3]!.sessionId).toBeUndefined()
    expect(s.panes[1]!.tail).toBe('')
    expect(s.snap.panes.some((p) => p.key === 'v')).toBe(false)
  })
  it('ignores tails from another format version', () => {
    const s = buildInterrupted(true, snap(), { v: 99, at: '', tails: { a: 'x' } })!
    expect(s.panes[0]!.tail).toBe('')
  })
})

describe('planReopen', () => {
  const session = () => buildInterrupted(true, snap(), null)!
  it('prefills resume commands only for panes with a session id', () => {
    const plan = planReopen(session(), new Set(['a', 'b', 'c', 'd']))!
    expect(plan.commands).toEqual({ a: `claude --resume ${ID}`, b: `codex resume ${ID2}` })
    expect(plan.snap.panes.every((p) => p.preset === 'shell' && !p.resume)).toBe(true)
    expect(plan.snap.panes.map((p) => p.key)).toEqual(['a', 'b', 'c', 'd'])
  })
  it('keeps only picked panes and prunes the layout', () => {
    const plan = planReopen(session(), new Set(['c']))!
    expect(plan.snap.tabs).toHaveLength(1)
    expect(plan.snap.tabs[0]!.key).toBe('t2')
    expect(plan.snap.tabs[0]!.root).toEqual({ pane: 'c' })
    expect(plan.commands).toEqual({})
  })
  it('returns null when nothing is picked', () => {
    expect(planReopen(session(), new Set())).toBeNull()
    expect(planReopen(session(), new Set(['zzz']))).toBeNull()
  })
})

describe('parseInterrupted', () => {
  it('round-trips and rejects other versions', () => {
    const s = buildInterrupted(true, snap(), null)!
    expect(parseInterrupted(JSON.parse(JSON.stringify(s)))).toEqual(s)
    expect(parseInterrupted({ ...s, v: 2 })).toBeNull()
    expect(parseInterrupted(null)).toBeNull()
  })
})

describe('isStale and caps', () => {
  const now = Date.parse('2026-12-14T10:00:00.000Z')
  it('flags old, unparsable and far-future timestamps', () => {
    expect(isStale('2026-12-13T10:00:00.000Z', now)).toBe(false)
    expect(isStale('2026-12-01T10:00:00.000Z', now)).toBe(true)
    expect(isStale('nope', now)).toBe(true)
    expect(isStale('2027-01-01T10:00:00.000Z', now)).toBe(true)
  })
  it('parseInterrupted drops a stale session', () => {
    const built = buildInterrupted(true, { ...snap(), at: '2020-01-01T00:00:00.000Z' }, null)!
    expect(parseInterrupted(built)).toBeNull()
    const fresh = buildInterrupted(true, { ...snap(), at: new Date().toISOString() }, null)!
    expect(parseInterrupted(fresh)).not.toBeNull()
  })
  it('collectTails reads at most INTERRUPTED_MAX panes and truncates long lines', () => {
    const keys = Array.from({ length: 60 }, (_, i) => `k${i}`)
    const out = collectTails(keys, () => ['x'.repeat(1000)])
    expect(Object.keys(out)).toHaveLength(40)
    expect(out.k0!.length).toBeLessThanOrEqual(240)
  })
})
