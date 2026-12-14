import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

const ROOT = '/w/Orrery'

const { readFile, listDir, logRefs, wtCompare } = vi.hoisted(() => {
  const root = '/w/Orrery'
  const files: Record<string, string> = {
    [`${root}/.planning/pipeline.json`]: JSON.stringify({ kind: 'k', args: '', status: 'waiting', waiting: { gate: 'G1', note: 'ok?' }, phases: [{ id: 'a', status: 'running' }] }),
    [`${root}/.planning/wp/WP-1-report.md`]: 'STATUS: DONE',
  }
  return {
    readFile: vi.fn(async (p: string) => (p in files ? { kind: 'text', path: p, size: files[p]!.length, mtimeMs: 1, text: files[p] } : { kind: 'missing', path: p, size: 0, mtimeMs: 0 })),
    listDir: vi.fn(async () => [
      { name: 'WP-1.md', path: `${root}/.planning/wp/WP-1.md`, directory: false, outOfRoot: false },
      { name: 'WP-1-report.md', path: `${root}/.planning/wp/WP-1-report.md`, directory: false, outOfRoot: false },
      { name: 'v110', path: `${root}/.planning/wp/v110`, directory: true, outOfRoot: false },
    ]),
    logRefs: vi.fn(async () => ({ ok: true, local: [{ name: 'main' }, { name: 'wp/1-first' }] })),
    wtCompare: vi.fn(async () => ({ ok: true, base: 'main', branch: 'wp/1-first', ahead: 2, behind: 0, files: 4, added: 9, removed: 1, merged: false })),
  }
})

vi.mock('../../../core/lib/preview', async (orig) => ({ ...(await orig<object>()), readFile, listDir, logRefs, wtCompare }))

import { useWorkspaceStore } from '@features/workspace'
import { usePipelineBoardStore } from './pipelineBoard'

describe('pipeline board store', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
  })

  it('reads the pipeline, WP reports and branch diff stat for the roots of open panes', async () => {
    const workspace = useWorkspaceStore()
    workspace.panes.push({ key: 'p1', preset: 'claude', cwd: ROOT, state: 'running' })
    const store = usePipelineBoardStore()
    await store.load()
    expect(store.loaded).toBe(true)
    expect(readFile).toHaveBeenCalledWith(`${ROOT}/.planning/pipeline.json`)
    expect(listDir).toHaveBeenCalledWith(ROOT, `${ROOT}/.planning/wp`)
    expect(wtCompare).toHaveBeenCalledWith(ROOT, 'wp/1-first')
    const by = (l: string) => store.board.cards.find((c) => c.label === l)!
    expect(by('a')).toMatchObject({ column: 'waiting', reason: { kind: 'gate', gate: 'G1' } })
    expect(by('WP-1')).toMatchObject({ column: 'done', diff: { files: 4, ahead: 2 } })
    expect(by('WP-1').mergeCmd).toContain(`merge 1 --repo ${ROOT}`)
  })

  it('fills the merge command into a new shell without Enter and refuses a closed pane', async () => {
    const workspace = useWorkspaceStore()
    workspace.panes.push({ key: 'p1', preset: 'claude', cwd: ROOT, state: 'running' })
    const store = usePipelineBoardStore()
    await store.load()
    const card = store.board.cards.find((c) => c.label === 'WP-1')!
    expect(store.fillMerge(card)).toBe(true)
    const shell = workspace.panes.find((p) => p.preset === 'shell')!
    expect(shell.pendingCommand).toBe(card.mergeCmd)
    expect(shell.pendingTypeOnly).toBe(true)
    expect(store.focusPane({ ...card, paneKey: 'gone' })).toBe(false)
  })
})
