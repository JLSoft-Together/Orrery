import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { flushPromises, mount } from '@vue/test-utils'
import { i18n } from '../../../i18n'
import v117 from '../i18n/git-v117'
import { useHistoryStore } from '../../history'
import { useTerminalsStore } from '../../../core/stores/terminals'
import type { SweepRow } from '../lib/gitTools'

const scan = vi.fn()
const remove = vi.fn()
vi.mock('../lib/gitTools', async (orig) => ({
  ...(await orig<typeof import('../lib/gitTools')>()),
  wtSweepScan: (...a: unknown[]) => scan(...a),
  wtSweepRemove: (...a: unknown[]) => remove(...a),
}))

import WorktreeSweepDialog from './WorktreeSweepDialog.vue'

const NOW = Date.parse('2026-12-07T10:00:00Z')
const row = (path: string, p: Partial<SweepRow> = {}): SweepRow => ({
  root: 'F:/work/x',
  path,
  branch: path.split('/').pop()!,
  base: 'master',
  mergedInto: 'master',
  clean: true,
  lastCommit: { sha: 'abc1234', at: NOW - 40 * 86_400_000, subject: 'fix tabs' },
  lastSession: NOW - 34 * 86_400_000,
  idleDays: 34,
  eligible: true,
  reasons: [],
  ...p,
})

const REPOS = [
  {
    root: 'F:/work/x',
    base: 'master',
    worktrees: [row('F:/work/x-wt/fix-tabs'), row('F:/work/x-wt/quota', { eligible: false, mergedInto: null, reasons: ['notMerged'] }), row('F:/work/x-wt/link', { eligible: false, reasons: ['link'] })],
  },
]

function open() {
  return mount(WorktreeSweepDialog, { global: { plugins: [i18n], stubs: { Teleport: true } }, attachTo: document.body })
}

describe('WorktreeSweepDialog', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    scan.mockReset()
    remove.mockReset()
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.locale.value = 'en'
    useHistoryStore().setSessions([{ id: 's1', title: 't', cwd: 'F:/work/x-wt/fix-tabs', endedAt: '2026-11-03T10:00:00Z', inputTokens: 0, outputTokens: 0, cacheReadTokens: 0, subagents: 0 }])
    useTerminalsStore().list.push({ id: 'term-1', title: 'x', status: 'idle', cwd: 'F:/work/x', provider: 'claude', startedAt: new Date(NOW).toISOString() } as never)
  })

  it('scans known projects with history sessions and lists only eligible rows as pickable', async () => {
    scan.mockResolvedValue({ ok: true, repos: REPOS, idleDays: 14 })
    const w = open()
    await flushPromises()
    const [roots, act] = scan.mock.calls[0]! as [string[], { sessions: Array<{ cwd: string }>; busy: string[] }]
    expect(roots).toContain('F:/work/x')
    expect(act.sessions.map((s) => s.cwd)).toContain('F:/work/x-wt/fix-tabs')
    expect(w.findAll('[data-sweep-pick]')).toHaveLength(1)
    expect(w.find('[data-sweep-row="F:/work/x-wt/fix-tabs"]').text()).toContain('merged into master')
    expect(w.find('[data-sweep-evidence]').text()).toContain('last commit abc1234')
    expect(w.find('[data-sweep-skip="F:/work/x-wt/link"] [data-reason="link"]').exists()).toBe(true)
    expect(w.find('[data-sweep-delete]').text()).toContain('Delete 1')
  })

  it('removes the picked rows through the desktop (native confirm there) and rescans', async () => {
    scan.mockResolvedValueOnce({ ok: true, repos: REPOS, idleDays: 14 }).mockResolvedValueOnce({ ok: true, repos: [], idleDays: 14 })
    remove.mockResolvedValue({ ok: true, results: [{ path: 'F:/work/x-wt/fix-tabs', removed: true, branch: 'kept', detail: 'not fully merged' }], skipped: [] })
    const w = open()
    await flushPromises()
    await w.find('[data-sweep-delete]').trigger('click')
    await flushPromises()
    expect(remove.mock.calls[0]![0]).toEqual(['F:/work/x-wt/fix-tabs'])
    expect(w.find('[data-sweep-note]').text()).toContain('Removed 1 worktree(s).')
    expect(w.find('[data-sweep-note]').text()).toContain('Branch fix-tabs kept: not fully merged')
    expect(scan).toHaveBeenCalledTimes(2)
    expect(w.find('[data-sweep-nothing]').exists()).toBe(true)
  })

  it('a cancelled confirm removes nothing and says so', async () => {
    scan.mockResolvedValue({ ok: true, repos: REPOS, idleDays: 14 })
    remove.mockResolvedValue({ ok: false, error: 'cancelled' })
    const w = open()
    await flushPromises()
    await w.find('[data-sweep-pick]').setValue(false)
    expect((w.find('[data-sweep-delete]').element as HTMLButtonElement).disabled).toBe(true)
    await w.find('[data-sweep-pick]').setValue(true)
    await w.find('[data-sweep-delete]').trigger('click')
    await flushPromises()
    expect(w.find('[data-sweep-note]').text()).toContain('Cancelled. Nothing was removed.')
    expect(scan).toHaveBeenCalledTimes(1)
  })
})
