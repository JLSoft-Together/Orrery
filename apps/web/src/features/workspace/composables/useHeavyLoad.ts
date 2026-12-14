import { computed } from 'vue'
import { useResourcesStore } from '../../resources/stores/resources'
import { useSysStatsStore } from '../../footerSys/store'
import { sysPct } from '../../footerSys/format'
import { canSleepPane, heavyReasons, rankSleepRows, type SleepRow } from '../lib/heavyLoad'
import { useSleepStore } from '../stores/sleep'
import { isTerm, useWorkspaceStore, type Pane } from '../stores/workspace'

export interface HeavyRow extends SleepRow {
  pane: Pane
}

export function useHeavyLoad() {
  const workspace = useWorkspaceStore()
  const resources = useResourcesStore()
  const stats = useSysStatsStore()
  const sleep = useSleepStore()

  const termPanes = computed(() => workspace.panes.filter(isTerm))
  const ptyCount = computed(() => termPanes.value.filter((p) => p.state === 'running' || sleep.isAsleep(p.key)).length)
  const ramPct = computed(() => sysPct(stats.sample?.ram ?? null))
  const sessionBytes = computed(() => resources.report?.totals.ramBytes ?? null)
  const reasons = computed(() => heavyReasons({ ramPct: ramPct.value, ptyCount: ptyCount.value, sessionBytes: sessionBytes.value }))
  const heavy = computed(() => reasons.value.length > 0 && termPanes.value.length > 0)

  const rows = computed<HeavyRow[]>(() => {
    const bySession = resources.bySession
    return rankSleepRows(
      termPanes.value.map((pane) => {
        const res = pane.terminalId ? bySession.get(pane.terminalId) : undefined
        return {
          key: pane.key,
          pane,
          ramBytes: res?.ramBytes ?? null,
          idleSinceMs: res?.idleSinceMs ?? null,
          asleep: sleep.isAsleep(pane.key),
          lean: sleep.isLean(pane.key),
          sleepable: canSleepPane(pane),
        }
      }),
    )
  })

  return { termPanes, ptyCount, ramPct, sessionBytes, reasons, heavy, rows }
}
