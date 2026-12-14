import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { flushPromises, mount } from '@vue/test-utils'
import { i18n } from '../../../i18n'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import AgentCompareDialog from './AgentCompareDialog.vue'

const request = vi.fn()
const wtCompare = vi.fn()
const changesStatus = vi.fn()
const wtMerge = vi.fn()
const wtCleanup = vi.fn()
vi.mock('../../../core/lib/preview', async (orig) => ({
  ...(await orig<typeof import('../../../core/lib/preview')>()),
  wtCompare: (...a: unknown[]) => wtCompare(...a),
  changesStatus: (...a: unknown[]) => changesStatus(...a),
  wtMerge: (...a: unknown[]) => wtMerge(...a),
  wtCleanup: (...a: unknown[]) => wtCleanup(...a),
}))
vi.mock('../../workspace/lib/ptyClient', async (orig) => ({
  ...(await orig<typeof import('../../workspace/lib/ptyClient')>()),
  PtyConnection: { request: (...a: unknown[]) => request(...a), killById: () => undefined },
}))

const WT = [
  { path: '/r/app', branch: 'main', head: 'h0', main: true, locked: false, prunable: false },
  { path: '/r/app-wt/a', branch: 'feat-a', head: 'h1', main: false, locked: false, prunable: false },
  { path: '/r/app-wt/b', branch: 'feat-b', head: 'h2', main: false, locked: false, prunable: false },
]

function setup() {
  const ws = useWorkspaceStore()
  const a = ws.open('claude', '/r/app-wt/a')
  const b = ws.open('codex', '/r/app-wt/b')
  const m = ws.open('claude', '/r/app')
  return { ws, keys: [a.key, b.key, m.key] }
}

function open(keys: string[]) {
  return mount(AgentCompareDialog, { props: { keys }, global: { plugins: [i18n], stubs: { Teleport: true } }, attachTo: document.body })
}

describe('AgentCompareDialog', () => {
  beforeEach(() => {
    localStorage.clear()
    setActivePinia(createPinia())
    for (const f of [request, wtCompare, changesStatus, wtMerge, wtCleanup]) f.mockReset()
    i18n.global.locale.value = 'en'
    request.mockResolvedValue({ t: 'wt.list', repo: '/r/app', worktrees: WT })
    wtCompare.mockImplementation(async (_d: string, branch: string) =>
      branch === 'feat-a' ? { ok: true, base: 'main', branch, ahead: 2, behind: 0, files: 3, added: 40, removed: 4, merged: false } : { ok: true, base: 'main', branch, ahead: 1, behind: 0, files: 1, added: 5, removed: 1, merged: false },
    )
    changesStatus.mockResolvedValue({ ok: true, root: '/r', branch: 'x', upstream: null, ahead: 0, behind: 0, entries: [], truncated: false })
  })

  it('shows a side per worktree pane, leaves out the main checkout, no made-up tokens or cost', async () => {
    const { keys } = setup()
    const w = open(keys)
    await flushPromises()
    expect(w.findAll('[data-compare-side]').map((e) => e.attributes('data-compare-side'))).toEqual(['A', 'B'])
    expect(w.text()).toContain('is not in a worktree, left out.')
    expect(w.find('[data-compare-row="files"]').text()).toContain('3')
    expect(w.find('[data-compare-row="tokens"]').text()).toContain('no data')
    expect(w.find('[data-compare-row="cost"]').text()).toContain('no data')
    expect(w.find('[data-compare-suggest]').text()).toContain('B feat-b')
    expect(w.find('[data-compare-suggest]').text()).toContain('smallest diff')
  })

  it('remembers the test command per project and runs one shell per worktree', async () => {
    const { ws, keys } = setup()
    const w = open(keys)
    await flushPromises()
    await w.find('[data-compare-cmd]').setValue('npm test')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(ws.panes.filter((p) => p.pendingCommand === 'npm test').map((p) => p.cwd)).toEqual(['/r/app-wt/a', '/r/app-wt/b'])
    expect(localStorage.getItem('ccm.compare.test.v1')).toContain('npm test')
    expect(w.find('[data-compare-stop]').exists()).toBe(true)
  })

  it('Keep A merges with the existing worktree merge, then asks before removing B', async () => {
    const { keys } = setup()
    wtMerge.mockResolvedValue({ ok: true, mode: 'squash', hash: 'abcdef1234' })
    const w = open(keys)
    await flushPromises()
    await w.find('[data-compare-keep="A"]').trigger('click')
    await flushPromises()
    await w.find('[data-keep-merge]').trigger('click')
    await flushPromises()
    expect(wtMerge).toHaveBeenCalledWith('/r/app-wt/a', 'feat-a', 'squash')
    expect(w.find('[data-keep-losses]').text()).toContain('feat-b')
    expect(w.find('[data-keep-losses]').text()).toContain('stays on branch feat-b')
    expect(wtCleanup).not.toHaveBeenCalled()
    expect(request.mock.calls.some((c) => (c[0] as { t: string }).t === 'wt.remove')).toBe(false)
  })
})
