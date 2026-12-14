import { describe, expect, it } from 'vitest'
import { barPercent, buildBoard, cardsOf, mergeCommand, parsePipeline, parseReportStatus, PIPELINE_MAX_BYTES, rootsOf, shellQuote, wpBranches, wpFilesOf, wpOfPane, type PaneRef, type Pipeline, type RootData } from './pipelineBoard'

const ROOT = '/Users/jin/work/Orrery'

function pipeline(p: Partial<Pipeline> = {}): Pipeline {
  return {
    kind: 'v120',
    args: '',
    status: 'running',
    phases: [
      { id: 'w1', status: 'done' },
      { id: 'w2', status: 'running' },
      { id: 'w3', status: 'todo' },
    ],
    ...p,
  }
}

const pane = (p: Partial<PaneRef> & { key: string }): PaneRef => ({ agent: true, waiting: false, ...p })
const data = (p: Partial<RootData> = {}): RootData => ({ root: ROOT, pipeline: null, wps: [], diffs: {}, ...p })

describe('parsePipeline', () => {
  const file = {
    kind: 'v120-de-xuat',
    args: 'run the plan '.repeat(60),
    dir: '/p',
    status: 'waiting',
    updatedAt: '2026-12-14T16:51:29.976Z',
    waiting: { gate: 'G2', note: 'duyet wireframe', at: 'x' },
    extra: { nested: true },
    phases: [{ id: 'w1', status: 'done', at: 'x', note: 'ok', bogus: 1 }, { id: 'w2', status: 'weird' }, { status: 'done' }, 7],
  }

  it('reads the pipeline.mjs schema, drops unknown fields and cuts long text', () => {
    const p = parsePipeline(JSON.stringify(file), 400)!
    expect(p.kind).toBe('v120-de-xuat')
    expect(p.args).toHaveLength(200)
    expect(p.status).toBe('waiting')
    expect(p.waiting).toEqual({ gate: 'G2', note: 'duyet wireframe' })
    expect(p.phases).toEqual([{ id: 'w1', status: 'done', note: 'ok' }, { id: 'w2', status: 'todo' }])
    expect(p.updatedAt).toBe(Date.parse('2026-12-14T16:51:29.976Z'))
    expect('extra' in p).toBe(false)
  })

  it('masks secrets in args and notes', () => {
    const p = parsePipeline(JSON.stringify({ ...file, args: 'use sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789 now' }), 400)!
    expect(p.args).not.toContain('abcdefghijklmnop')
  })

  it('ignores files over 64 KB, bad JSON, and files without phases', () => {
    expect(parsePipeline(JSON.stringify(file), PIPELINE_MAX_BYTES + 1)).toBeNull()
    expect(parsePipeline('{nope', 5)).toBeNull()
    expect(parsePipeline('[]', 2)).toBeNull()
    expect(parsePipeline(JSON.stringify({ kind: 'k', phases: [] }), 20)).toBeNull()
    expect(parsePipeline(undefined, 0)).toBeNull()
  })

  it('maps an unknown pipeline status to running', () => {
    expect(parsePipeline(JSON.stringify({ ...file, status: 'zzz' }), 100)!.status).toBe('running')
  })
})

describe('report and file names', () => {
  it('reads the last STATUS line or the filled header', () => {
    expect(parseReportStatus('x\nSTATUS: PARTIAL\nmore\n**STATUS:** DONE')).toBe('DONE')
    expect(parseReportStatus('## WP-3 - BLOCKED')).toBe('BLOCKED')
    expect(parseReportStatus('## WP-3 - DONE | PARTIAL')).toBeNull()
    expect(parseReportStatus(undefined)).toBeNull()
  })

  it('groups WP spec and report files by number', () => {
    const files = wpFilesOf(['WP-10.md', 'WP-2.md', 'WP-2-report.md', 'WP-3.report.md', 'WP-2.prompt.md', 'WP-2-verify.md', 'notes.md'])
    expect(files).toEqual([
      { n: '2', spec: true, reportName: 'WP-2-report.md' },
      { n: '3', spec: false, reportName: 'WP-3.report.md' },
      { n: '10', spec: true },
    ])
  })
})

describe('panes', () => {
  it('links a pane to its worktree or wp branch and finds the main root', () => {
    expect(wpOfPane({ cwd: '/Users/jin/work/Orrery.wp/3-footer-chip' })).toEqual({ n: '3', slug: 'footer-chip', root: '/Users/jin/work/Orrery', branch: 'wp/3-footer-chip' })
    expect(wpOfPane({ cwd: 'C:\\work\\Orrery.wp\\4a-x\\' })).toMatchObject({ n: '4a', root: 'C:\\work\\Orrery' })
    expect(wpOfPane({ cwd: '/x/y', branch: 'wp/7-thing', project: '/x/y' })).toMatchObject({ n: '7', root: '/x/y' })
    expect(wpOfPane({ cwd: '/x/y', branch: 'main' })).toBeNull()
    expect(rootsOf([{ cwd: `${ROOT}.wp/1-a` }, { cwd: ROOT }, { cwd: '/other' }])).toEqual([ROOT, '/other'])
  })
})

describe('wpBranches', () => {
  it('maps wp numbers to their first branch', () => {
    expect([...wpBranches(['main', 'wp/2-a', 'wp/2-b', 'wp/10-c', 'feature/x'])]).toEqual([['2', 'wp/2-a'], ['10', 'wp/10-c']])
  })
})

describe('merge command', () => {
  it('quotes the repo and refuses unsafe characters', () => {
    expect(mergeCommand('3', ROOT)).toBe(`node ~/.claude/jin/scripts/wp-pane.mjs merge 3 --repo ${ROOT}`)
    expect(mergeCommand('3', '/Users/jin/my repo')).toContain('--repo "/Users/jin/my repo"')
    expect(shellQuote('/a/$(rm -rf)')).toBeNull()
    expect(shellQuote('/a"b')).toBeNull()
    expect(mergeCommand('3; rm', ROOT)).toBeNull()
  })
})

describe('buildBoard', () => {
  it('puts a waiting gate on the current phase with its reason and counts the rest', () => {
    const pl = pipeline({ status: 'waiting', waiting: { gate: 'G2', note: 'duyet wireframe' } })
    const board = buildBoard([data({ pipeline: pl })], [pane({ key: 'p1', cwd: ROOT, progress: 0.4 })])
    expect(board.counts).toEqual({ waiting: 1, running: 0, todo: 1, done: 1 })
    const [w] = cardsOf(board, 'waiting')
    expect(w).toMatchObject({ label: 'w2', reason: { kind: 'gate', gate: 'G2', note: 'duyet wireframe' }, paneKey: 'p1', progress: 0.4 })
    expect(board.cards[0]).toBe(w)
    expect(board.projects[0]).toMatchObject({ project: 'Orrery', done: 1, total: 3, status: 'waiting' })
  })

  it('shows the running phase as running and a failed phase as waiting first', () => {
    const pl = pipeline({ phases: [{ id: 'a', status: 'failed', note: 'boom' }, { id: 'b', status: 'running' }, { id: 'c', status: 'todo' }] })
    const board = buildBoard([data({ pipeline: pl })], [])
    expect(cardsOf(board, 'waiting')[0]).toMatchObject({ label: 'a', reason: { kind: 'failed', note: 'boom' } })
    expect(cardsOf(board, 'running').map((c) => c.label)).toEqual(['b'])
    expect(cardsOf(board, 'running')[0]!.progress).toBeNull()
  })

  it('marks a stopped pipeline at its current phase', () => {
    const board = buildBoard([data({ pipeline: pipeline({ status: 'stopped' }) })], [])
    expect(cardsOf(board, 'waiting')[0]).toMatchObject({ label: 'w2', reason: { kind: 'stopped' } })
  })

  it('builds WP cards from files and worktree panes with diff stat and the merge command', () => {
    const wt = `${ROOT}.wp/2-tele`
    const board = buildBoard(
      [
        data({
          wps: [
            { n: '1', spec: true, report: 'DONE' },
            { n: '2', spec: true },
            { n: '3', spec: true, report: 'BLOCKED' },
            { n: '4', spec: true },
          ],
          diffs: { '1': { files: 3, added: 10, removed: 2, ahead: 1, merged: false }, '2': { files: 1, added: 4, removed: 0, ahead: 0, merged: false } },
        }),
      ],
      [pane({ key: 'p2', cwd: wt, branch: 'wp/2-tele', progress: 0.5, title: 'WP-2 tele' }), pane({ key: 'p5', cwd: `${ROOT}.wp/5-new`, waiting: true })],
    )
    const by = (l: string) => board.cards.find((c) => c.label === l)!
    expect(by('WP-1')).toMatchObject({ column: 'done', diff: { files: 3 }, mergeCmd: `node ~/.claude/jin/scripts/wp-pane.mjs merge 1 --repo ${ROOT}` })
    expect(by('WP-2')).toMatchObject({ column: 'running', paneKey: 'p2', paneLabel: 'WP-2 tele', progress: 0.5 })
    expect(by('WP-2').mergeCmd).toBeUndefined()
    expect(by('WP-3')).toMatchObject({ column: 'waiting', reason: { kind: 'blocked' } })
    expect(by('WP-4')).toMatchObject({ column: 'todo', progress: 0 })
    expect(by('WP-5')).toMatchObject({ column: 'waiting', reason: { kind: 'agent' }, paneKey: 'p5' })
  })

  it('treats a merged branch as done and skips projects with nothing to show', () => {
    const merged = { files: 0, added: 0, removed: 0, ahead: 0, merged: true }
    const board = buildBoard([data({ wps: [{ n: '1', spec: true }], diffs: { '1': merged } }), data({ root: '/empty' })], [])
    expect(board.cards.map((c) => [c.label, c.column])).toEqual([['WP-1', 'done']])
    expect(board.cards[0]!.mergeCmd).toBeUndefined()
    expect(board.projects).toHaveLength(1)
  })
})

describe('barPercent', () => {
  it('rounds and clamps, null stays null', () => {
    expect(barPercent(0.456)).toBe(46)
    expect(barPercent(2)).toBe(100)
    expect(barPercent(null)).toBeNull()
  })
})
