import { ref, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { GhCiRun } from '@ccm/shared'
import { ghCi } from '../../../core/lib/preview'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useToastsStore } from '../../../core/stores/toasts'
import { presetOf, useWorkspaceStore, type Pane } from '../../workspace/stores/workspace'
import { agentPanes, FIX_LOG_LINES, fixPrompt, tailLines } from '../lib/prAgent'
import { KNOWN_ERROR_CODES } from '../lib/prView'

export interface SendPick {
  lines: string[]
  job: string
  panes: Pane[]
}

export function useGhErrorText() {
  const { tm, rt } = useI18n()
  return (code: string | undefined): string => {
    const table = tm('v111pr.error') as unknown as Record<string, Parameters<typeof rt>[0]>
    const known = code !== undefined && KNOWN_ERROR_CODES.has(code) && code in table
    return rt(table[known ? (code as string) : 'unknown']!)
  }
}

export function usePrSendLog(root: Ref<string>) {
  const { t } = useI18n()
  const errorText = useGhErrorText()
  const workspace = useWorkspaceStore()
  const terminals = useTerminalsStore()
  const toasts = useToastsStore()
  const pick = ref<SendPick | null>(null)
  const busy = ref<number | null>(null)

  const agentName = (p: Pane): string => {
    const x = p.terminalId ? terminals.byId[p.terminalId] : undefined
    return (x && x.title !== x.id ? x.title : '') || p.title || presetOf(p)
  }

  function note(text: string, attr: string, kind: 'info' | 'warning' = 'info'): void {
    toasts.push({ id: 'pr-send-error', kind, text, timeoutMs: 6000, attrs: { [attr]: '' } })
  }

  function deliver(pane: Pane, job: string, lines: readonly string[]): void {
    const tail = tailLines(lines)
    workspace.insertInto(pane.key, fixPrompt(t('v117pr.prompt', { job, n: tail.length }), tail))
    pick.value = null
    note(t('v111pr.log.sent', { name: agentName(pane) }), 'data-pr-sent')
  }

  function route(job: string, lines: readonly string[], panes: Pane[]): void {
    if (!tailLines(lines).length) return note(t('v111pr.log.empty'), 'data-pr-send-empty', 'warning')
    if (panes.length === 1) return deliver(panes[0]!, job, lines)
    pick.value = { lines: [...lines], job, panes }
  }

  function noPane(): void {
    note(t('v111pr.log.none'), 'data-pr-send-none')
  }

  async function sendFetched(run: GhCiRun): Promise<void> {
    if (run.jobId === null || busy.value !== null) return
    const panes = agentPanes(workspace.panes, root.value)
    if (!panes.length) return noPane()
    busy.value = run.jobId
    try {
      const res = await ghCi({ op: 'log', root: root.value, jobId: run.jobId, lines: FIX_LOG_LINES })
      if (!res.ok) return note(t('v111pr.log.error', { detail: errorText(res.error) }), 'data-pr-send-fail', 'warning')
      route(run.name ?? '', res.lines, agentPanes(workspace.panes, root.value))
    } finally {
      busy.value = null
    }
  }

  return { pick, busy, agentName, deliver, sendFetched }
}
