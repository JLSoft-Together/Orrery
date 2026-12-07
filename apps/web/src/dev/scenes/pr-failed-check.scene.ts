import { NOW, clickSel, framed, waitFor } from './helpers'
import { defineScene } from './types'

const SHA = 'c'.repeat(40)
const PR = { number: 214, title: 'Add quota popover', url: 'https://github.com/o/r/pull/214', state: 'open', draft: false, head: 'feat/quota', headSha: SHA, base: 'main', mergeable: true, mergeableState: 'clean' }
const RUNS = [
  { name: 'build', state: 'success', url: null, jobId: 1, startedAt: new Date(NOW - 240_000).toISOString(), completedAt: new Date(NOW - 180_000).toISOString() },
  { name: 'test-web', state: 'failure', url: 'https://github.com/o/r/runs/2', jobId: 2, startedAt: new Date(NOW - 240_000).toISOString(), completedAt: new Date(NOW - 150_000).toISOString() },
]

export default defineScene({
  id: 'pr-failed-check',
  title: 'PrPanel with a failing check and the Send log to agent button',
  covers: ['features/git/components/PrPanel', 'features/git/composables/usePrSendLog'],
  desktop: {
    ghPr: (req: { op: string }) => Promise.resolve(req.op === 'find' ? { ok: true, pr: PR } : { ok: true, default: 'main', branches: ['main'] }),
    ghCi: (req: { op: string }) => Promise.resolve(req.op === 'status' ? { ok: true, state: 'failure', sha: SHA, runs: RUNS } : { ok: true, lines: ['FAIL quota.test.ts', 'expected 200'], cut: false }),
    onGhEvent: () => () => undefined,
  },
  setup: async ({ pinia }) => {
    const [{ useWorkspaceStore }, { default: PrPanel }, { default: v117 }, { i18n }] = await Promise.all([
      import('../../features/workspace/stores/workspace'),
      import('../../features/git/components/PrPanel.vue'),
      import('../../features/git/i18n/pr-v117'),
      import('../../i18n'),
    ])
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.mergeLocaleMessage('vi', v117.vi)
    useWorkspaceStore(pinia).panes.splice(0, 0, { key: 'p1', preset: 'claude', state: 'running', cwd: 'F:/work/orrery', terminalId: 'term-1', title: 'orrery' } as never)
    const { h, defineComponent } = await import('vue')
    return framed(
      defineComponent({ render: () => h(PrPanel, { root: 'F:/work/orrery', branch: 'feat/quota', headHash: SHA, subject: 'feat: quota', upstream: 'origin/feat/quota', ahead: 0 }) }),
      'mx-auto max-w-2xl p-4',
    )
  },
  play: async (root) => {
    await clickSel(root, '[data-pr-toggle]')
    await waitFor(() => !!root.querySelector('[data-pr-send-log]'))
  },
})
