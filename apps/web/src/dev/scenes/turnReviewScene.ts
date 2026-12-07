import { NOW } from './helpers'
import { defineScene } from './types'

const ROOT = 'F:/work/orrery'

const FILES = [
  { path: 'apps/web/src/features/next/components/NextQuotaBar.vue', status: 'M', added: 8, removed: 12 },
  { path: 'apps/web/src/features/next/stores/quotaStore.ts', status: 'M', added: 14, removed: 2 },
  { path: 'apps/web/src/features/next/lib/quotaVersion.test.ts', status: 'A', added: 31, removed: 0 },
]

const DIFF = [
  'diff --git a/apps/web/src/features/next/components/NextQuotaBar.vue b/apps/web/src/features/next/components/NextQuotaBar.vue',
  '--- a/apps/web/src/features/next/components/NextQuotaBar.vue',
  '+++ b/apps/web/src/features/next/components/NextQuotaBar.vue',
  '@@ -10,5 +10,5 @@ const props = defineProps<{ id: string }>()',
  ' const byHome = computed(() => store.byHome)',
  ' ',
  '-watch(byHome, render, { deep: true })',
  '+watch(version, render)',
  ' ',
  ' onMounted(render)',
  '',
].join('\n')

export function turnReviewScene(id: string, title: string, reply: string | null) {
  return defineScene({
    id,
    title,
    covers: ['features/agent-tools/components/TurnReview', 'features/agent-tools/components/TurnCommitFooter', 'features/agent-tools/components/TurnReviewHost'],
    desktop: {
      cpState: { ok: true, root: ROOT, on: true, list: [
        { id: 'a1', at: NOW - 30_000, label: 'after@term-1:Fix quota bar' },
        { id: 'b1', at: NOW - 600_000, label: 'before@term-1:Fix quota bar' },
      ] },
      cpDiff: { ok: true, files: FILES },
      cpFileDiff: { ok: true, text: DIFF, tooLarge: false },
      chatView: (req: { op: string }) =>
        Promise.resolve(
          req.op === 'page'
            ? { ok: true, gen: 'g1', agent: 'claude', older: null, items: [{ id: 'm1', seq: 1, k: 'me', text: 'fix the quota bar' }, ...(reply ? [{ id: 'm2', seq: 2, k: 'ai', text: reply }] : [])] }
            : { ok: true },
        ),
      changesStatus: { ok: true, root: ROOT, branch: 'main', upstream: 'origin/main', ahead: 0, behind: 0, entries: [], truncated: false },
    },
    setup: async ({ pinia }) => {
      const [{ useWorkspaceStore }, { useTerminalsStore }, { useTurnReviewHostStore }, { default: TurnReviewHost }, { default: v117 }, { i18n }] = await Promise.all([
        import('../../features/workspace/stores/workspace'),
        import('../../core/stores/terminals'),
        import('../../features/agent-tools'),
        import('../../features/agent-tools/components/TurnReviewHost.vue'),
        import('../../features/agent-tools/i18n/agent-tools-v117'),
        import('../../i18n'),
      ])
      i18n.global.mergeLocaleMessage('en', v117.en)
      i18n.global.mergeLocaleMessage('vi', v117.vi)
      useWorkspaceStore(pinia).panes.splice(0, 0, { key: 'p1', preset: 'claude', state: 'running', cwd: ROOT, terminalId: 'term-1', title: 'orrery' } as never)
      useTerminalsStore(pinia).upsert({ id: 'term-1', title: 'orrery', status: 'idle', cwd: ROOT, provider: 'claude', claudeSessionId: 's-1', startedAt: new Date(NOW - 900_000).toISOString() } as never)
      useTurnReviewHostStore(pinia).open('term-1', ROOT)
      return TurnReviewHost
    },
    play: async (root) => {
      const until = async (test: () => boolean): Promise<void> => {
        for (let waited = 0; !test() && waited < 4000; waited += 25) await new Promise((r) => setTimeout(r, 25))
      }
      await until(() => !!root.ownerDocument.querySelector('[data-turn-commit-message]') && !!root.ownerDocument.querySelector('.diff-line, [data-diff-block], [data-turn-file]'))
      await new Promise((r) => setTimeout(r, 300))
    },
  })
}
