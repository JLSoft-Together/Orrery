import { describe, expect, it } from 'vitest'
import type { ToolSpan } from '@ccm/shared'
import {
  EDIT_MERGE_MS,
  FEED_MAX,
  activityKind,
  clip,
  countByChip,
  editNames,
  facets,
  filterRows,
  groupByMinute,
  isEditSpan,
  isErrorDupe,
  mergeEdit,
  pinText,
  pushRow,
  relabelAsked,
  rowOf,
  transitionKind,
  type FeedRow,
} from './feed'

const row = (id: number, at: number, over: Partial<FeedRow> = {}): FeedRow => rowOf({ id, at, kind: 'done', terminalId: 't1', project: 'orrery', agent: 'claude', ...over })
const base = { id: 9, terminalId: 't1', project: 'orrery', agent: 'claude' as const, cwd: '/w/orrery' }

describe('transitionKind', () => {
  it('maps status changes to rows', () => {
    expect(transitionKind('working', 'idle')).toBe('done')
    expect(transitionKind('waiting', 'idle')).toBe('done')
    expect(transitionKind('working', 'waiting')).toBe('asked')
    expect(transitionKind('idle', 'working')).toBe('started')
    expect(transitionKind(undefined, 'working')).toBe('started')
    expect(transitionKind('working', 'error')).toBe('error')
  })
  it('ignores answers, repeats and quiet states', () => {
    expect(transitionKind('waiting', 'working')).toBeNull()
    expect(transitionKind('stale', 'working')).toBeNull()
    expect(transitionKind('working', 'working')).toBeNull()
    expect(transitionKind('idle', 'stale')).toBeNull()
    expect(transitionKind(undefined, 'idle')).toBeNull()
  })
})

describe('activityKind', () => {
  it('keeps failures only', () => {
    expect(activityKind('tool.failed')).toBe('error')
    expect(activityKind('turn.failed')).toBe('error')
    expect(activityKind('tool.started')).toBeNull()
    expect(activityKind('terminal.status')).toBeNull()
  })
})

describe('clip', () => {
  it('flattens, masks and cuts', () => {
    expect(clip('a\n  b')).toBe('a b')
    expect(clip('/Users/jin/x')).toContain('•••')
    expect(clip('x'.repeat(300)).length).toBe(120)
  })
})

describe('pushRow', () => {
  it('keeps newest first and exactly max rows', () => {
    let rows: FeedRow[] = []
    for (let i = 0; i < FEED_MAX + 25; i++) rows = pushRow(rows, row(i, i))
    expect(rows).toHaveLength(FEED_MAX)
    expect(rows[0]!.id).toBe(FEED_MAX + 24)
    expect(rows.at(-1)!.id).toBe(25)
  })
})

describe('mergeEdit', () => {
  it('merges edits of one terminal inside the window and counts distinct files', () => {
    let rows = mergeEdit([], base, '/w/a.ts', 1000)
    rows = mergeEdit(rows, base, '/w/b.ts', 2000)
    rows = mergeEdit(rows, base, '/w/a.ts', 3000)
    expect(rows).toHaveLength(1)
    expect(rows[0]!.paths).toEqual(['/w/a.ts', '/w/b.ts'])
    expect(rows[0]!.at).toBe(3000)
  })
  it('starts a new row after the window or after another event', () => {
    let rows = mergeEdit([], base, '/w/a.ts', 1000)
    rows = mergeEdit(rows, base, '/w/b.ts', 1000 + EDIT_MERGE_MS + 1)
    expect(rows).toHaveLength(2)
    rows = pushRow(rows, row(50, 999_999_999, { kind: 'done' }))
    rows = mergeEdit(rows, base, '/w/c.ts', 999_999_999 + 10)
    expect(rows).toHaveLength(4)
  })
  it('moves the merged row to the front', () => {
    let rows = mergeEdit([], base, '/w/a.ts', 1000)
    rows = pushRow(rows, row(2, 1500, { terminalId: 't2' }))
    rows = mergeEdit(rows, base, '/w/b.ts', 2000)
    expect(rows[0]!.terminalId).toBe('t1')
    expect(rows).toHaveLength(2)
  })
  it('lists up to four names plus the rest', () => {
    let rows: FeedRow[] = []
    for (const n of 'abcdef') rows = mergeEdit(rows, base, `/w/${n}.ts`, 1000)
    expect(editNames(rows[0]!)).toEqual({ names: ['a.ts', 'b.ts', 'c.ts', 'd.ts'], more: 2 })
  })
})

describe('isEditSpan', () => {
  const span = (over: Partial<ToolSpan>): ToolSpan => ({ id: 's', terminalId: 't', agentId: 'a', tool: 'Edit', start: 'x', end: 'y', path: '/p', access: 'edit', ...over })
  it('accepts closed successful edits only', () => {
    expect(isEditSpan(span({}))).toBe(true)
    expect(isEditSpan(span({ end: undefined }))).toBe(false)
    expect(isEditSpan(span({ access: 'read' }))).toBe(false)
    expect(isEditSpan(span({ outcome: 'error' }))).toBe(false)
    expect(isEditSpan(span({ path: undefined }))).toBe(false)
  })
})

describe('error dupes and relabel', () => {
  it('detects a close error row of the same terminal', () => {
    const rows = [row(1, 1000, { kind: 'error' })]
    expect(isErrorDupe(rows, 't1', 3000)).toBe(true)
    expect(isErrorDupe(rows, 't1', 9000)).toBe(false)
    expect(isErrorDupe(rows, 't2', 1000)).toBe(false)
  })
  it('fills the question of the newest asked row', () => {
    const rows = [row(1, 1000, { kind: 'asked' })]
    const next = relabelAsked(rows, 't1', 'Allow?')!
    expect(next[0]!.label).toBe('Allow?')
    expect(relabelAsked(next, 't1', 'Allow?')).toBeNull()
    expect(relabelAsked([row(1, 1, { kind: 'done' })], 't1', 'x')).toBeNull()
  })
})

describe('filterRows and counts', () => {
  const rows = [
    row(1, 5, { kind: 'asked', project: 'a' }),
    row(2, 4, { kind: 'done', project: 'b', agent: 'codex' }),
    row(3, 3, { kind: 'error', project: 'a' }),
    row(4, 2, { kind: 'edit', project: 'a' }),
    row(5, 1, { kind: 'started', project: 'b' }),
  ]
  it('filters by chip, project, agent', () => {
    const f = (chip: 'all' | 'waiting' | 'done' | 'error', project = '', agent: '' | 'claude' | 'codex' = '') => filterRows(rows, { chip, project, agent }).map((r) => r.id)
    expect(f('all')).toEqual([1, 2, 3, 4, 5])
    expect(f('waiting')).toEqual([1])
    expect(f('done')).toEqual([2])
    expect(f('error')).toEqual([3])
    expect(f('all', 'a')).toEqual([1, 3, 4])
    expect(f('all', '', 'codex')).toEqual([2])
    expect(f('done', 'a')).toEqual([])
  })
  it('counts chips and lists facets', () => {
    expect(countByChip(rows)).toEqual({ all: 5, waiting: 1, done: 1, error: 1 })
    expect(facets(rows)).toEqual({ projects: ['a', 'b'], agents: ['claude', 'codex'] })
  })
})

describe('groupByMinute', () => {
  it('groups consecutive rows of one minute, newest first', () => {
    const m = 60_000 * 1000
    const rows = [row(1, m + 50_000), row(2, m + 10_000), row(3, m - 5_000)]
    const g = groupByMinute(rows)
    expect(g.map((x) => [x.minute, x.rows.length])).toEqual([[m, 2], [m - 60_000, 1]])
    expect(groupByMinute([])).toEqual([])
  })
})

describe('pinText', () => {
  it('builds one short line', () => {
    expect(pinText(row(1, 1, { kind: 'asked', label: 'Run rm?' }), 'Waiting')).toBe('orrery: Waiting: Run rm?')
    expect(pinText(row(1, 1, { kind: 'edit', paths: ['/w/a.ts', '/w/b.ts'] }), 'Edited 2 files')).toBe('orrery: Edited 2 files: a.ts, b.ts')
    expect(pinText(row(1, 1, { kind: 'done', project: '' }), 'Done')).toBe('Done')
    expect(pinText(row(1, 1, { kind: 'error', label: 'x'.repeat(500) }), 'Error').length).toBe(200)
  })
})
