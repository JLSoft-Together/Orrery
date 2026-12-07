import { nextTick, ref, watch } from 'vue'
import { hasRun } from '../../../../core/lib/desktop'
import type { RailCluster } from '../../../rail/lib/railModel'
import { useRunStore } from '../../../run/stores/run'
import { leaves } from '../../lib/splitLayout'
import { useWorkspaceStore, type Pane } from '../../stores/workspace'

export interface ProjectCloseDeps {
  paneOf: (key: string) => Pane | undefined
  closePanes: (keys: string[]) => void
}

export function useProjectClose(o: ProjectCloseDeps) {
  const workspace = useWorkspaceStore()
  const runs = useRunStore()
  /** Close project while one of its apps still builds / runs: asks, then stops the runs before closing. */
  const runClose = ref<{ cluster: RailCluster; ids: string[] } | null>(null)
  const runCloseDialog = ref<{ focus: () => void } | null>(null)
  const runCloseBusy = ref(false)

  function closeProject(cluster: RailCluster): void {
    const dirs = new Set(cluster.checkouts.map((k) => k.path).filter((d): d is string => !!d))
    for (const tabKey of cluster.tabKeys) {
      const tab = workspace.tabs.find((x) => x.key === tabKey)
      for (const key of tab ? leaves(tab.root) : []) {
        const pane = o.paneOf(key)
        if (pane?.kind === 'run' && pane.cwd) dirs.add(pane.cwd)
      }
    }
    const ids = hasRun ? [...new Set([...dirs].flatMap((d) => runs.liveSessionsFor(d).map((s) => s.id)))] : []
    if (ids.length) {
      runClose.value = { cluster, ids }
      void nextTick(() => runCloseDialog.value?.focus())
    } else finishCloseProject(cluster)
  }

  function finishCloseProject(cluster: RailCluster): void {
    const keys = cluster.tabKeys.flatMap((k) => {
      const tab = workspace.tabs.find((x) => x.key === k)
      return tab ? leaves(tab.root) : []
    })
    const forget = (): void => {
      for (const dir of cluster.history) workspace.forget(dir)
    }
    if (keys.length) o.closePanes(keys)
    if (!workspace.pendingClose) return forget()
    // A busy pane opened the close confirm: forget the history only if the user went through with it.
    const stop = watch(
      () => workspace.pendingClose,
      (now) => {
        if (now) return
        stop()
        if (keys.every((k) => !o.paneOf(k))) forget()
      },
    )
  }

  async function confirmRunClose(): Promise<void> {
    const pending = runClose.value
    if (!pending || runCloseBusy.value) return
    runCloseBusy.value = true
    try {
      await Promise.allSettled(pending.ids.map((id) => runs.stop(id)))
    } finally {
      runCloseBusy.value = false
      runClose.value = null
    }
    finishCloseProject(pending.cluster)
  }

  return { runClose, runCloseDialog, runCloseBusy, closeProject, confirmRunClose }
}
