import { defineComponent, h, type Component } from 'vue'
import type { Pinia } from 'pinia'
import { i18n } from '../../i18n'
import gitV117 from '../../features/git/i18n/git-v117'
import { NOW } from './helpers'

const DAY = 86_400_000

const row = (root: string, branch: string, p: Record<string, unknown> = {}) => ({
  root,
  path: `${root}-wt/${branch.replace('/', '-')}`,
  branch,
  base: 'master',
  mergedInto: 'master',
  clean: true,
  lastCommit: { sha: 'a1b2c3d', at: NOW - 40 * DAY, subject: 'fix(tabs): keep the active tab' },
  lastSession: NOW - 34 * DAY,
  idleDays: 34,
  eligible: true,
  reasons: [],
  ...p,
})

export const SWEEP_REPOS = [
  {
    root: 'F:/work/x',
    base: 'master',
    worktrees: [
      row('F:/work/x', 'fix/tabs'),
      row('F:/work/x', 'feat/quota', { eligible: false, mergedInto: null, reasons: ['notMerged'], idleDays: 2, lastSession: NOW - 2 * DAY }),
      row('F:/work/x', 'feat/wip', { eligible: false, clean: false, reasons: ['dirty', 'recent'], idleDays: 1 }),
    ],
  },
  {
    root: 'F:/work/launcher',
    base: 'main',
    worktrees: [
      row('F:/work/launcher', 'feat/ui', { mergedInto: 'origin/main', idleDays: 51, lastSession: null, lastCommit: { sha: '9f8e7d6', at: NOW - 51 * DAY, subject: 'feat(ui): new grid' } }),
      row('F:/work/launcher', 'feat/link', { eligible: false, reasons: ['link'] }),
    ],
  },
]

export async function sweepDialog(pinia: Pinia): Promise<Component> {
  i18n.global.mergeLocaleMessage('en', gitV117.en)
  i18n.global.mergeLocaleMessage('vi', gitV117.vi)
  const [{ useHistoryStore }, { useTerminalsStore }, { default: Dialog }] = await Promise.all([
    import('@features/history'),
    import('../../core/stores/terminals'),
    import('../../features/git/components/WorktreeSweepDialog.vue'),
  ])
  useHistoryStore(pinia).setSessions([])
  useTerminalsStore(pinia).list.push({ id: 'term-1', title: 'x', status: 'idle', cwd: 'F:/work/x', provider: 'claude', startedAt: new Date(NOW).toISOString() } as never)
  return defineComponent({ render: () => h(Dialog) })
}
