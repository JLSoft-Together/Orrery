import { onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import { dirKey } from '../../../../core/stores/favorites'
import { projectOf } from '../../../rail/lib/sidebarRows'
import { captureLayout } from '../../lib/layouts'
import { hasLayouts, listLayouts, type SavedLayout } from '../../lib/projects'
import { createStartGuard } from '../../lib/startGuard'
import { restoreWith, setRestorer } from '../../lib/workspaceRestore'
import { isTerm, useWorkspaceStore, type Pane } from '../../stores/workspace'
import { useProjectRoots } from '../useProjectRoots'

export interface StartLayoutsDeps {
  paneOf: (key: string) => Pane | undefined
  paneProject: (pane: Pane) => string | null
  closeMenu: (focusTrigger?: boolean) => void
  showNotice: (text: string) => void
}

type LayoutsTarget = { root: string; name: string; mode: 'save' | 'manage' }

// "Open on start": the first terminal opened in a project during this window's life brings its start layout along.
const START_KEY = 'ccm.workspace.startedProjects'

function readStarted(): string[] {
  try {
    const v = JSON.parse(sessionStorage.getItem(START_KEY) ?? '[]') as unknown
    return Array.isArray(v) ? v.filter((k): k is string => typeof k === 'string') : []
  } catch {
    return []
  }
}

export function useStartLayouts(o: StartLayoutsDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const { resolve } = useProjectRoots()

  const layoutsFor = ref<LayoutsTarget | null>(null)
  // Kept while the dialog animates out.
  const lastLayouts = ref<LayoutsTarget>({ root: '', name: '', mode: 'save' })

  function showLayouts(root: string, name: string, mode: 'save' | 'manage'): void {
    o.closeMenu(false)
    layoutsFor.value = lastLayouts.value = { root, name, mode }
  }

  function captureFor(opts: { name: string; resume: boolean; id?: string; openOnStart?: boolean }) {
    const root = lastLayouts.value.root
    if (!root) return null
    const key = dirKey(root)
    const inProject = (p: Pane): boolean => {
      const project = o.paneProject(p)
      return !!project && dirKey(project) === key
    }
    return captureLayout(workspace.tabs, workspace.panes, inProject, { ...opts, project: root })
  }

  function openLayout(layout: SavedLayout): void {
    withViewTransition(() => {
      const added = adoptNew(() => workspace.openLayout(layout))
      o.showNotice(added ? t('workspace.layouts.opened', { name: layout.name }) : t('workspace.layouts.alreadyOpen', { name: layout.name }))
    })
  }

  const adoptRestore = (run: ReadonlySet<string> | undefined, gone: ReadonlySet<string>): void => adoptNew(() => workspace.restoreLast(run, gone))
  setRestorer(adoptRestore)
  onBeforeUnmount(() => setRestorer(null))

  function restoreLast(run?: ReadonlySet<string>): void {
    void restoreWith(workspace.lastMovedDirs, run, adoptRestore)
  }

  const startGuard = createStartGuard(readStarted(), (list) => {
    try {
      sessionStorage.setItem(START_KEY, JSON.stringify(list.slice(-200)))
    } catch {
      // per window only
    }
  })

  /** Panes made by `change` (restore, a layout) are not anyone's first terminal, and their projects count as started. */
  function adoptNew<T>(change: () => T): T {
    const before = new Set(workspace.panes.map((p) => p.key))
    const result = change()
    const made = workspace.panes.filter((p) => !before.has(p.key))
    startGuard.adopt(made.map((p) => p.key))
    const dirs = new Set(made.filter(isTerm).map((p) => p.cwd).filter((d): d is string => !!d))
    for (const dir of dirs)
      void resolve(dir).then((root) => {
        const project = projectOf(root)
        if (project) startGuard.mark(dirKey(project))
      })
    return result
  }

  startGuard.adopt(workspace.panes.map((p) => p.key))
  watch(
    () => workspace.panes.filter((p) => isTerm(p) && p.state === 'running').map((p) => p.key),
    (keys) => {
      for (const key of keys) if (startGuard.take(key)) void checkStart(key)
    },
  )

  async function checkStart(paneKey: string): Promise<void> {
    const pane = o.paneOf(paneKey)
    if (!hasLayouts || !pane?.cwd) return
    const root = projectOf(await resolve(pane.cwd))
    if (!root || !startGuard.claim(dirKey(root))) return
    const start = (await listLayouts(root)).find((l) => l.openOnStart)
    if (start && o.paneOf(paneKey)) openLayout(start)
  }

  return { layoutsFor, lastLayouts, showLayouts, captureFor, openLayout, restoreLast, adoptNew }
}

export type StartLayoutsApi = ReturnType<typeof useStartLayouts>
