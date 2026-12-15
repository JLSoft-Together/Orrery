import { describe, expect, it, vi } from 'vitest'
import { gitLogScenario, type LogScenarioInput, type LogStep } from './gitLog'

vi.mock('../core/lib/preview', async () => (await import('./gitLogServer')).fakePreview)

const NOW = Date.UTC(2026, 11, 9, 10)
const refs = {
  ok: true,
  root: '/r',
  head: { branch: 'main', hash: 'h0' },
  local: [{ ref: 'refs/heads/main', name: 'main', hash: 'h0', upstream: 'origin/main', ahead: 0, behind: 0, gone: false }],
  remotes: [],
  tags: [],
  me: 'Ann',
}
const run = (steps: LogStep[], over: Partial<LogScenarioInput> = {}) => gitLogScenario({ cwd: '/r/sub', now: NOW, refs, total: 12, size: 5, steps, ...over })
type Snap = { commits: string[]; selected: string | null; more: boolean; result: unknown; filters: { author: string | null; notRef: string | null }; error: string | null; pageError: string | null; mode: string; detail: string | null; calls: unknown[][] }

describe('git log state', () => {
  it('loads refs and three pages, then stops at the end', async () => {
    const out = (await run([{ op: 'loadMore' }, { op: 'loadMore' }, { op: 'loadMore' }])) as Snap[]
    expect(out).toEqual(out)
    expect(out[0]!.commits).toHaveLength(5)
    expect(out[2]!.commits).toHaveLength(12)
    expect(out[2]!.more).toBe(false)
  })

  it('filters by author into a flat list and back to the graph', async () => {
    const out = (await run([{ op: 'setFilters', patch: { author: 'Bo' } }, { op: 'loadMore' }, { op: 'setFilters', patch: { author: null } }])) as Snap[]
    expect(out).toEqual(out)
    expect(out[1]!.mode).toBe('flat')
    expect(out[3]!.mode).toBe('graph')
  })

  it('reveals a commit on a later page and gives up on a missing one', async () => {
    const out = (await run([{ op: 'reveal', hash: 'h11' }, { op: 'reveal', hash: 'h99' }, { op: 'reveal', hash: 'h3', maxPages: 0 }])) as Snap[]
    expect(out).toEqual(out)
    expect(out[1]!.result).toBe(true)
    expect(out[2]!.result).toBe(false)
  })

  it('reveal clears a filter that hides the commit', async () => {
    const out = (await run([{ op: 'setFilters', patch: { author: 'Bo', branch: 'refs/heads/x', notRef: 'HEAD' } }, { op: 'reveal', hash: 'h6' }, { op: 'setFilters', patch: { branch: 'refs/heads/y' } }])) as Snap[]
    expect(out).toEqual(out)
    expect(out[2]!.filters.author).toBeNull()
    expect(out[3]!.filters.notRef).toBeNull()
  })

  it('keeps refs usable after a failed page and stops paging after a failed next page', async () => {
    const out = (await run([{ op: 'failPages', n: 1 }, { op: 'setFilters', patch: { text: 'c1' } }, { op: 'setFilters', patch: { text: '' } }, { op: 'failPages', n: 1 }, { op: 'loadMore' }, { op: 'loadMore' }])) as Snap[]
    expect(out).toEqual(out)
    expect(out[2]!.pageError).toBe('failed')
  })

  it('drops a late reply of an old query', async () => {
    const out = (await run([{ op: 'hold' }, { op: 'setFilters', patch: { text: 'c' } }, { op: 'setFilters', patch: { text: 'c1' } }, { op: 'release' }])) as Snap[]
    expect(out).toEqual(out)
  })

  it('refreshes on changes-updated only when refs moved, and on becoming active', async () => {
    const out = (await run([
      { op: 'changed', root: '/r' },
      { op: 'refsHead', hash: 'h-new' },
      { op: 'changed', root: '/other' },
      { op: 'changed', root: '/r/' },
      { op: 'active', on: false },
      { op: 'refsHead', hash: 'h-newer' },
      { op: 'changed', root: '/r' },
      { op: 'active', on: true },
    ])) as Snap[]
    expect(out).toEqual(out)
  })

  it('selects, caches details and survives an unavailable detail', async () => {
    const out = (await run([{ op: 'select', hash: 'h2' }, { op: 'select', hash: 'h0' }, { op: 'select', hash: 'h4' }, { op: 'select', hash: null }], { detailFail: ['h4'] })) as Snap[]
    expect(out).toEqual(out)
  })

  it('resets on a new folder and reports a refs failure', async () => {
    const out = (await run([{ op: 'refsFail', error: 'not-repo' }, { op: 'cwd', cwd: '/q' }, { op: 'refsFail', error: null }, { op: 'reload' }, { op: 'refresh' }])) as Snap[]
    expect(out).toEqual(out)
  })
})
