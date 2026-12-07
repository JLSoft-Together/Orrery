import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { flushPromises, mount } from '@vue/test-utils'
import { i18n } from '../../../i18n'
import { useToastsStore } from '../../../core/stores/toasts'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import v117 from '../i18n/pr-v117'
import PrPanel from './PrPanel.vue'

const ghPr = vi.fn()
const ghCi = vi.fn()

vi.mock('../../../core/lib/preview', async (orig) => ({
  ...(await orig<Record<string, unknown>>()),
  hasGhPr: true,
  ghPr: (...a: unknown[]) => ghPr(...a),
  ghCi: (...a: unknown[]) => ghCi(...a),
  onGhEvent: () => () => undefined,
}))

const SHA = 'b'.repeat(40)
const ROOT = 'F:/work/proj'
const pr = { number: 7, title: 'T', url: 'https://github.com/o/r/pull/7', state: 'open', draft: false, head: 'feat/x', headSha: SHA, base: 'main', mergeable: true, mergeableState: 'clean' }
const failing = { name: 'test-web', state: 'failure', url: null, jobId: 5, startedAt: null, completedAt: null }
const pane = (key: string, cwd = ROOT) => ({ key, preset: 'claude', state: 'running', cwd, terminalId: `t-${key}`, title: key })

async function open(logResult: unknown) {
  ghPr.mockResolvedValue({ ok: true, pr })
  ghCi.mockImplementation(async (r: { op: string }) => {
    if (r.op === 'status') return { ok: true, state: 'failure', sha: SHA, runs: [failing] }
    if (r.op === 'log') return logResult
    return { ok: true }
  })
  const w = mount(PrPanel, {
    props: { root: ROOT, branch: 'feat/x', headHash: SHA, subject: 's', upstream: 'origin/feat/x', ahead: 0 },
    global: { plugins: [i18n], stubs: { Teleport: true } },
    attachTo: document.body,
  })
  await flushPromises()
  await w.find('[data-pr-toggle]').trigger('click')
  return w
}

const toastWith = (attr: string) => useToastsStore().list.find((t) => t.attrs && attr in t.attrs)

describe('PrPanel send log', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    ghPr.mockReset()
    ghCi.mockReset()
    i18n.global.locale.value = 'en'
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.mergeLocaleMessage('vi', v117.vi)
  })

  it('fills a Fix prompt into the only agent pane without submitting, asking for 80 lines', async () => {
    const ws = useWorkspaceStore()
    ws.panes.splice(0, ws.panes.length, pane('p1') as never)
    const w = await open({ ok: true, lines: ['FAIL quota.test.ts', 'expected 200'], cut: false })
    await w.find('[data-pr-send-log]').trigger('click')
    await flushPromises()
    expect(ghCi).toHaveBeenCalledWith({ op: 'log', root: ROOT, jobId: 5, lines: 80 })
    const req = ws.insertRequest as { paneKey: string; text: string }
    expect(req.paneKey).toBe('p1')
    expect(req.text).toContain('Fix failing check "test-web". Log (last 2 lines, secrets masked):')
    expect(req.text).toContain('FAIL quota.test.ts')
    expect(ws.panes[0]!.prefillSubmit).toBeUndefined()
  })

  it('asks which pane when several agents are open', async () => {
    const ws = useWorkspaceStore()
    ws.panes.splice(0, ws.panes.length, pane('p1') as never, pane('p2') as never)
    const w = await open({ ok: true, lines: ['x'], cut: false })
    await w.find('[data-pr-send-log]').trigger('click')
    await flushPromises()
    expect(ws.insertRequest).toBeNull()
    expect(w.findAll('[data-pr-pick-pane]')).toHaveLength(2)
    await w.find('[data-pr-pick-pane="p2"]').trigger('click')
    expect((ws.insertRequest as { paneKey: string }).paneKey).toBe('p2')
  })

  it('does not call gh when no agent pane is open', async () => {
    const ws = useWorkspaceStore()
    ws.panes.splice(0, ws.panes.length)
    const w = await open({ ok: true, lines: ['x'], cut: false })
    await w.find('[data-pr-send-log]').trigger('click')
    await flushPromises()
    expect(ghCi.mock.calls.some((c) => (c[0] as { op: string }).op === 'log')).toBe(false)
    expect(toastWith('data-pr-send-none')).toBeTruthy()
  })

  it('shows the rate limit instead of filling the prompt', async () => {
    const ws = useWorkspaceStore()
    ws.panes.splice(0, ws.panes.length, pane('p1') as never)
    const w = await open({ ok: false, error: 'gh.rateLimit' })
    await w.find('[data-pr-send-log]').trigger('click')
    await flushPromises()
    expect(ws.insertRequest).toBeNull()
    expect(toastWith('data-pr-send-fail')?.text).toContain('rate limit')
  })

  it('reports an empty log and fills nothing', async () => {
    const ws = useWorkspaceStore()
    ws.panes.splice(0, ws.panes.length, pane('p1') as never)
    const w = await open({ ok: true, lines: [], cut: false })
    await w.find('[data-pr-send-log]').trigger('click')
    await flushPromises()
    expect(ws.insertRequest).toBeNull()
    expect(toastWith('data-pr-send-empty')).toBeTruthy()
  })
})
