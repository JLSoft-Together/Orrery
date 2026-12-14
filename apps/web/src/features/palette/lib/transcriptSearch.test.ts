import { describe, expect, it } from 'vitest'
import { parsePrefix } from './paletteSearch'
import { groupTranscript, parseSessions, parseTranscriptQuery, projectName, resumeCommand } from './transcriptSearch'

const ID = '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b'
const ID2 = '00000000-0000-4000-8000-000000000002'

describe('parseTranscriptQuery', () => {
  it('needs ">t" followed by a space', () => {
    expect(parseTranscriptQuery('>t paywall bug')).toBe('paywall bug')
    expect(parseTranscriptQuery('  >t   paywall  ')).toBe('paywall')
    expect(parseTranscriptQuery('>t ')).toBe('')
    expect(parseTranscriptQuery('>t')).toBeNull()
    expect(parseTranscriptQuery('>theme')).toBeNull()
    expect(parseTranscriptQuery('> t x')).toBeNull()
    expect(parseTranscriptQuery('paywall')).toBeNull()
    expect(parseTranscriptQuery(`>t ${'x'.repeat(300)}`)!.length).toBe(200)
  })

  it('leaves the plain ">" actions prefix alone', () => {
    expect(parsePrefix('>theme').mode).toBe('actions')
  })
})

describe('parseSessions', () => {
  it('keeps valid sessions and hits, drops the rest', () => {
    const got = parseSessions([
      { agent: 'claude', sessionId: ID2, cwd: '/w/app', lastAt: '2026-12-01T00:00:00Z', title: 'Fix paywall', hits: [{ turn: 12, kind: 'text', lines: ['a', 'b', 'c'] }, { turn: null, kind: 'nope', lines: ['x'] }, { turn: -1, kind: 'file', lines: ['p'] }] },
      { agent: 'gpt', sessionId: ID, cwd: '/w', hits: [{ turn: 1, kind: 'text', lines: ['x'] }] },
      { agent: 'codex', sessionId: ID, cwd: '/w', hits: [] },
      null,
    ])
    expect(got).toEqual([{ agent: 'claude', sessionId: ID2, cwd: '/w/app', lastAt: '2026-12-01T00:00:00Z', title: 'Fix paywall', hits: [{ turn: 12, kind: 'text', lines: ['a', 'b'] }, { turn: null, kind: 'file', lines: ['p'] }] }])
    expect(parseSessions('x')).toEqual([])
  })
})

describe('groupTranscript', () => {
  it('groups by project then session and numbers hits in order', () => {
    const sessions = parseSessions([
      { agent: 'claude', sessionId: ID2, cwd: '/w/app', lastAt: '', hits: [{ turn: 1, kind: 'text', lines: ['a'] }, { turn: 2, kind: 'tool', lines: ['Edit'] }] },
      { agent: 'codex', sessionId: ID, cwd: '/w/api', lastAt: '', hits: [{ turn: 3, kind: 'file', lines: ['f'] }] },
      { agent: 'codex', sessionId: '00000000-0000-4000-8000-000000000009', cwd: '/w/app/', lastAt: '', hits: [{ turn: null, kind: 'text', lines: ['z'] }] },
    ])
    const { groups, rows } = groupTranscript(sessions)
    expect(groups.map((g) => [g.name, g.sessions.length])).toEqual([
      ['app', 2],
      ['api', 1],
    ])
    expect(rows.map((r) => r.hit.lines[0])).toEqual(['a', 'Edit', 'z', 'f'])
    expect(rows.map((r) => r.index)).toEqual([0, 1, 2, 3])
    expect(groups[0]!.sessions[1]!.rows[0]!.index).toBe(2)
  })
})

describe('resume helpers', () => {
  it('builds the resume command for each agent only for real ids', () => {
    expect(resumeCommand({ agent: 'claude', sessionId: ID2 })).toBe(`claude --resume ${ID2}`)
    expect(resumeCommand({ agent: 'codex', sessionId: ID })).toBe(`codex resume ${ID}`)
    expect(resumeCommand({ agent: 'claude', sessionId: 'x; rm -rf /' })).toBeNull()
    expect(projectName('C:\\work\\shop\\')).toBe('shop')
  })
})
