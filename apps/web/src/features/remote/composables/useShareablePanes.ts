import { computed, type ComputedRef } from 'vue'
import type { RemoteTab } from '@ccm/shared'
import { isTerm, useWorkspaceStore, type Pane } from '../../workspace/stores/workspace'
import { usePaneInfo } from '../../workspace/composables/usePaneInfo'
import { buildSummary, type RemotePaneFacts } from '../lib/remoteSummary'

export function useShareablePanes(): ComputedRef<RemoteTab[]> {
  const workspace = useWorkspaceStore()
  const info = usePaneInfo()
  const facts = (pane: Pane): RemotePaneFacts => ({
    title: info.titleOf(pane),
    rail: isTerm(pane) ? (info.railStateOf(pane) ?? 'idle') : 'idle',
    busy: info.isBusy(pane),
    subagents: info.subagentsOf(pane),
  })
  return computed(() => buildSummary({ tabs: workspace.tabs, panes: workspace.panes, closedCount: 0, facts }, 0).tabs)
}
