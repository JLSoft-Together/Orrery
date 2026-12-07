import { defineComponent, h } from 'vue'
import type { SessionRecord, TerminalSession } from '@ccm/shared'
import { NOW, waitFor } from './helpers'
import { defineScene } from './types'

const iso = (ago: number): string => new Date(NOW - ago).toISOString()
const ID = (n: number): string => `123e4567-e89b-12d3-a456-42661417400${n}`

const rec = (n: number, title: string, cwd: string | undefined, ago: number, extra: Partial<SessionRecord> = {}): SessionRecord => ({
  id: `rec-${n}`,
  sessionId: ID(n),
  title,
  cwd,
  gitBranch: 'main',
  model: 'claude-opus-4-5',
  startedAt: iso(ago + 3_600_000),
  endedAt: iso(ago),
  inputTokens: 120_000 * n,
  outputTokens: 18_000 * n,
  cacheReadTokens: 0,
  subagents: 0,
  costUsd: 1.2 * n,
  workingMs: 900_000,
  waitingMs: 120_000,
  ...extra,
})

export default defineScene({
  id: 'history-search',
  title: 'History: search first, session table, collapsed stats, resume actions',
  covers: ['features/history'],
  desktop: { ptyEndpoint: () => Promise.resolve(null), pickFolder: () => Promise.resolve(null) },
  setup: async ({ pinia }) => {
    const [{ default: messages }, { i18n }, { useHistoryStore }, { useWorkspaceStore }, { useTerminalsStore }, { default: HistoryView }] = await Promise.all([
      import('../../features/history/i18n/history-v117'),
      import('../../i18n'),
      import('../../features/history/stores/history'),
      import('../../features/workspace/stores/workspace'),
      import('../../core/stores/terminals'),
      import('../../features/history/components/HistoryView.vue'),
    ])
    i18n.global.mergeLocaleMessage('en', messages.en)
    i18n.global.mergeLocaleMessage('vi', messages.vi)
    useHistoryStore(pinia).setSessions([
      rec(1, 'orrery: refactor quota bar', 'F:\\work\\web\\Orrery', 7_200_000),
      rec(2, 'orrery: fix tabs', 'F:\\work\\web\\Orrery', 86_400_000),
      rec(3, 'old-proj: spike', undefined, 3 * 86_400_000),
      rec(4, 'launcher: refactor quota store', 'F:\\work\\launcher', 5 * 86_400_000),
    ])
    useWorkspaceStore(pinia).panes.splice(0, 0, { key: 'pane-1', preset: 'claude', state: 'running', cwd: 'F:\\work\\web\\Orrery', terminalId: 'term-1' })
    useTerminalsStore(pinia).upsert({
      id: 'term-1',
      title: 'orrery',
      status: 'idle',
      cwd: 'F:\\work\\web\\Orrery',
      provider: 'claude',
      claudeSessionId: ID(2),
      startedAt: iso(600_000),
    } as TerminalSession)
    return defineComponent({ render: () => h(HistoryView) })
  },
  play: async () => {
    await waitFor(() => !!document.querySelector('[data-history-resume-note]'))
  },
})
