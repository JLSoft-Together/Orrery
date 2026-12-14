import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import type { ActivityEvent, TerminalSession, ToolSpan } from '@ccm/shared'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { FEED_MAX, FEED_PAGE } from '../lib/feed'
import { useActivityFeedStore } from './feed'

const term = (id: string, over: Partial<TerminalSession> = {}): TerminalSession => ({ id, title: id, status: 'idle', cwd: `/w/${id}`, ...over })

let terminals: ReturnType<typeof useTerminalsStore>
let feed: ReturnType<typeof useActivityFeedStore>

function set(id: string, patch: Partial<TerminalSession>): void {
  terminals.patch({ id, ...patch } as never)
  feed.observe([id])
}

beforeEach(() => {
  setActivePinia(createPinia())
  terminals = useTerminalsStore()
  feed = useActivityFeedStore()
  terminals.replaceAll([term('a'), term('b', { provider: 'codex' })])
  feed.seed(terminals.list)
})

describe('observe', () => {
  it('writes nothing for the seed', () => {
    expect(feed.rows).toHaveLength(0)
  })
  it('records started, asked with question, done', () => {
    set('a', { status: 'working' })
    set('a', { status: 'waiting', waitingFor: 'Allow rm?' })
    set('a', { status: 'working' })
    set('a', { status: 'idle' })
    expect(feed.rows.map((r) => r.kind)).toEqual(['done', 'asked', 'started'])
    expect(feed.rows[1]!.label).toBe('Allow rm?')
    expect(feed.rows[0]).toMatchObject({ project: 'a', agent: 'claude', terminalId: 'a' })
  })
  it('adds the question that arrives after the status', () => {
    set('a', { status: 'waiting' })
    expect(feed.rows[0]!.label).toBe('')
    set('a', { waitingFor: 'Pick one' })
    expect(feed.rows).toHaveLength(1)
    expect(feed.rows[0]!.label).toBe('Pick one')
  })
  it('does not repeat when the status is unchanged', () => {
    set('a', { status: 'working' })
    set('a', { title: 'x' })
    expect(feed.rows).toHaveLength(1)
  })
  it('skips unknown ids and a forgotten terminal starts fresh', () => {
    feed.observe(['nope'])
    expect(feed.rows).toHaveLength(0)
    set('a', { status: 'working' })
    feed.forget('a')
    set('a', { status: 'working' })
    expect(feed.rows).toHaveLength(2)
  })
  it('keeps the codex agent', () => {
    set('b', { status: 'error' })
    expect(feed.rows[0]).toMatchObject({ kind: 'error', agent: 'codex' })
  })
})

describe('ingest', () => {
  const act = (kind: ActivityEvent['kind'], terminalId = 'a', at = '2026-01-01T00:00:00.000Z'): ActivityEvent => ({ id: kind + at, at, kind, terminalId, data: { tool: 'Bash', error: 'tests failed' } })
  it('turns failures into error rows and drops near duplicates', () => {
    feed.ingestActivity([act('tool.started'), act('tool.failed'), act('turn.failed', 'a', '2026-01-01T00:00:02.000Z')])
    expect(feed.rows).toHaveLength(1)
    expect(feed.rows[0]).toMatchObject({ kind: 'error', label: 'Bash: tests failed' })
  })
  it('merges closed edit spans and ignores repeats', () => {
    const s = (id: string, path: string, end?: string): ToolSpan => ({ id, terminalId: 'a', agentId: 'x', tool: 'Edit', start: '2026-01-01T00:00:00.000Z', end, path, access: 'edit' })
    feed.ingestSpans([s('1', '/w/a/x.ts'), s('1', '/w/a/x.ts', '2026-01-01T00:00:01.000Z'), s('2', '/w/a/y.ts', '2026-01-01T00:00:02.000Z'), s('2', '/w/a/y.ts', '2026-01-01T00:00:02.000Z')])
    expect(feed.rows).toHaveLength(1)
    expect(feed.rows[0]!.paths).toEqual(['/w/a/x.ts', '/w/a/y.ts'])
  })
})

describe('ring buffer and view', () => {
  it('keeps exactly 500 newest rows', () => {
    for (let i = 0; i < FEED_MAX + 30; i++) {
      set('a', { status: i % 2 === 0 ? 'working' : 'idle' })
    }
    expect(feed.rows).toHaveLength(FEED_MAX)
    expect(feed.rows[0]!.id).toBeGreaterThan(feed.rows[1]!.id)
  })
  it('filters and pages the visible list', () => {
    for (let i = 0; i < 100; i++) set('a', { status: i % 2 === 0 ? 'working' : 'idle' })
    set('b', { status: 'error' })
    expect(feed.shown).toHaveLength(FEED_PAGE)
    expect(feed.hasMore).toBe(true)
    feed.more()
    expect(feed.shown).toHaveLength(101)
    feed.setChip('error')
    expect(feed.filtered.map((r) => r.terminalId)).toEqual(['b'])
    feed.setChip('all')
    feed.setAgent('codex')
    expect(feed.filtered).toHaveLength(1)
    feed.setAgent('')
    feed.setProject('a')
    expect(feed.filtered.every((r) => r.project === 'a')).toBe(true)
    expect(feed.options.projects).toEqual(['a', 'b'])
  })
  it('counts unseen waiting and error rows until the panel opens', async () => {
    set('a', { status: 'waiting' })
    set('b', { status: 'error' })
    expect(feed.unseen).toBe(2)
    feed.show('all')
    await Promise.resolve()
    expect(feed.unseen).toBe(0)
    feed.open = false
    await Promise.resolve()
    set('a', { status: 'working' })
    set('a', { status: 'idle' })
    set('b', { status: 'idle' })
    set('a', { status: 'waiting' })
    expect(feed.unseen).toBe(1)
  })
  it('opens on a chip', () => {
    feed.show('waiting')
    expect(feed.open).toBe(true)
    expect(feed.chip).toBe('waiting')
  })
})

vi.useRealTimers()
