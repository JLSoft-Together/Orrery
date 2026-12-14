import { computed } from 'vue'
import { groupSlots } from '../../footerSys/slots'
import { baseName } from '../../../core/lib/preview'
import { isTerm, useWorkspaceStore, workCwd } from '../stores/workspace'
import { usePaneInfo } from './usePaneInfo'

export function useAgentSlots() {
  const workspace = useWorkspaceStore()
  const info = usePaneInfo()

  const names = computed(() => {
    const out: string[] = []
    for (const pane of workspace.panes) {
      if (!isTerm(pane)) continue
      const state = info.railStateOf(pane)
      if (state !== 'working' && state !== 'subagents') continue
      const where = pane.project || workCwd(pane) || ''
      out.push(where ? baseName(where) : '?')
    }
    return out
  })

  const used = computed(() => names.value.length)
  const projects = computed(() => groupSlots(names.value))

  return { used, projects }
}
