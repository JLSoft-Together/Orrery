import { computed, nextTick, onBeforeUnmount, onMounted, provide, ref, watch, type InjectionKey } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import { baseName, fullAccess } from '../../../../core/lib/preview'
import { displayTitle } from '../../../../core/lib/title'
import { usePeersStore } from '../../../../core/stores/peers'
import { useSettingsStore } from '../../../../core/stores/settings'
import { useTerminalsStore } from '../../../../core/stores/terminals'
import { useUiStore } from '../../../../core/stores/ui'
import { installMcpCalls } from '../../../../app/composables/useMcpCalls'
import { installTelegramInbound } from '@features/telegram'
import { useTipsStore } from '@features/update'
import { useAgentStatusStore } from '../../../monitor/stores/agentStatus'
import { useCompact } from '../../../agent-tools/composables/useCompact'
import { usePromptsStore } from '../../../agent-tools/stores/prompts'
import { useNavigationStore } from '../../../files/stores/navigation'
import { onSaveAllRequest, reportDirty } from '../../../files/lib/fileEditor'
import { useUiGenStore } from '../../../next/stores/uiGen'
import { useExplorerDrawer } from '../../../next/components/explorer/useExplorerDrawer'
import { registerWorkspaceBridge } from '../../../next/lib/workspaceBridge'
import { useRail } from '../../../rail/composables/useRail'
import type { RailCluster } from '../../../rail/lib/railModel'
import type { SavedLayout } from '../../lib/projects'
import type { SplitDir } from '../../lib/splitLayout'
import { useWorkspaceStore, type Pane, type SplitChoice } from '../../stores/workspace'
import { usePaneInfo } from '../usePaneInfo'
import { useWorkspaceLinks } from '../useWorkspaceLinks'
import { useProjectMru } from '../useProjectMru'
import { useFocusMode } from '../useFocusMode'
import { useSidePanels } from '../../components/view/useSidePanels'
import { useDialogRoots } from '../../components/view/useDialogRoots'
import { useCloseFlow } from '../../components/view/useCloseFlow'
import { useCanvasLayout } from './useCanvasLayout'
import { useTabState } from './useTabState'
import { useLaunchMenu } from './useLaunchMenu'
import { useWorkspaceOpeners } from './useWorkspaceOpeners'
import { useStartLayouts } from './useStartLayouts'
import { useProjectSetTracker } from '../useProjectSets'
import { useTabStrip } from './useTabStrip'
import { useGroupActions } from './useGroupActions'
import { useWorkspaceDrag } from './useWorkspaceDrag'
import { useProjectClose } from './useProjectClose'
import { useWorkspaceKeys } from './useWorkspaceKeys'

export function useWorkspaceView(props: { visible: boolean }) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  useWorkspaceLinks(() => props.visible)
  installMcpCalls()
  installTelegramInbound()
  useAgentStatusStore().start()
  const info = usePaneInfo()
  const settings = useSettingsStore()
  const uiGen = useUiGenStore()
  const isNext = computed(() => uiGen.isNext)
  const explorerDrawer = useExplorerDrawer()
  const side = useSidePanels()
  const { explorerOpen, toggleExplorer } = side
  const explorerOn = computed(() => (isNext.value ? explorerDrawer.open.value : explorerOpen.value))
  function onExplorerToggle(): void {
    if (isNext.value) explorerDrawer.open.value = !explorerDrawer.open.value
    else toggleExplorer()
  }
  workspace.setClosedNamer((pane) => info.titleOf(pane))
  const focusMode = useFocusMode()
  const focusOn = focusMode.on
  const visible = (): boolean => props.visible

  const dragAnnounce = ref('')
  function announce(text: string): void {
    dragAnnounce.value = ''
    void nextTick(() => (dragAnnounce.value = text))
  }
  const paneOf = (key: string): Pane | undefined => workspace.panes.find((p) => p.key === key)

  const layout = useCanvasLayout({ isNext, paneOf, announce, info })
  const tabs = useTabState({ info, paneOf, tabZoom: layout.tabZoom })
  const launch = useLaunchMenu({ visible, layoutBoxes: layout.layoutBoxes, canvasSize: layout.canvasSize, paneGroup: layout.paneGroup, announce })
  const openers = useWorkspaceOpeners({
    isNext,
    explorerOpen,
    explorerDrawerOpen: explorerDrawer.open,
    setFocusMode: focusMode.set,
    paneOf,
    closeMenu: launch.closeMenu,
    closePanes: (keys, opts) => close.closePanes(keys, opts),
  })
  const start = useStartLayouts({ paneOf, paneProject: openers.paneProject, closeMenu: launch.closeMenu, showNotice: openers.showNotice })
  useProjectSetTracker()
  const close = useCloseFlow({ canvas: layout.canvas, visible, shownKeys: () => layout.tabBoxes.value, paneOf, focusActivePane: layout.focusActivePane, announce, adoptNew: start.adoptNew })
  const { closePanes } = close
  const strip = useTabStrip({
    tabs,
    visible,
    announce,
    closePanes,
    focusActivePane: layout.focusActivePane,
    tabZoom: layout.tabZoom,
    toggleZoom: layout.toggleZoom,
    unzoomTab: layout.unzoomTab,
    toggleDim: layout.toggleDim,
  })
  const groups = useGroupActions({ visible, tabCtx: strip.tabCtx, splitActive: launch.splitActive, openMenu: launch.openMenu, closePanes, announce })

  const tips = useTipsStore()
  function mouseSplit(choice: SplitChoice, key: string): void {
    tips.mouse('split')
    launch.splitActive(undefined, choice, key)
  }

  function mouseClose(key: string): void {
    tips.mouse('closePane')
    closePanes([key])
  }

  function mouseFocus(key: string): void {
    if (layout.multiPane.value && workspace.activeKey !== key) tips.mouse('focus')
    workspace.activate(key)
  }

  const drag = useWorkspaceDrag({
    isNext,
    info,
    canvas: layout.canvas,
    canvasSize: layout.canvasSize,
    tabRow: strip.tabRow,
    tabStrip: strip.tabStrip,
    tabBoxes: layout.tabBoxes,
    multiPane: layout.gridMulti,
    zoomedKey: layout.zoomedKey,
    tabDraggable: tabs.tabDraggable,
    paneOf,
    paneGroup: layout.paneGroup,
    tabName: tabs.tabName,
    tabPrimary: tabs.tabPrimary,
    reorderTab: strip.reorderTab,
    groupToTab: groups.groupToTab,
    toggleZoom: layout.toggleZoom,
    splitActive: launch.splitActive,
    mouseClose,
    focusActivePane: layout.focusActivePane,
    announce,
  })
  const projectClose = useProjectClose({ paneOf, closePanes })

  const sideEvents = {
    scripts: (root: string) => void openers.openScripts([root]),
    run: (root: string) => withViewTransition(() => workspace.openRun(root)),
    saveLayout: (root: string, name: string) => start.showLayouts(root, name, 'save'),
    manageLayouts: (root: string, name: string) => start.showLayouts(root, name, 'manage'),
    openLayout: (layout: SavedLayout) => start.openLayout(layout),
    close: (keys: string[]) => closePanes(keys),
    closeProject: (cluster: RailCluster) => projectClose.closeProject(cluster),
    split: (key: string, dir: SplitDir, choice: SplitChoice) => {
      workspace.activate(key)
      void nextTick(() => launch.splitActive(dir, choice, key))
    },
    explorer: (key: string) => {
      workspace.activate(key)
      void openers.showExplorer()
    },
  }

  const rail = useRail()
  const activeCluster = computed(() => rail.clusters.value.find((c) => c.active) ?? null)
  const projectMru = useProjectMru()
  /** Ctrl+Alt+P again while Go to project is open: step its list (released → jump, see ProjectSwitcher). */
  const projectStep = ref({ n: 0, back: false })
  watch(
    () => activeCluster.value?.root,
    (root) => root && projectMru.touch(root),
    { immediate: true },
  )

  // Quit (main process): it lists unsaved editors and may ask the page to save them all first.
  watch(
    () => [workspace.dirtyPanes.map((p) => `${p.key}\n${p.path}`).join('\n'), settings.autoSave],
    () => reportDirty(
      workspace.dirtyPanes.map((p) => ({ name: baseName(p.path ?? ''), path: p.path ?? '' })),
      settings.autoSave !== 'off',
    ),
    { immediate: true },
  )
  onSaveAllRequest(async () => (await workspace.saveFiles(workspace.dirtyPanes.map((p) => p.key))).length === 0)

  const prompts = usePromptsStore()
  const nav = useNavigationStore()
  const ui = useUiStore()
  /** Project whose notes are open (undefined = closed); taken when opened so a focus change does not swap notes. */
  const notesRoot = ref<string | null | undefined>(undefined)
  // Ctrl+` terminal: mounted on first use, then only shown / hidden so its shell keeps running.
  const dropMounted = ref(false)
  const dropOpen = ref(false)
  const dropCwd = ref<string | null>(null)
  function toggleDropTerm(): void {
    if (!dropOpen.value) {
      dropCwd.value = openers.activeProject.value ?? null
      dropMounted.value = true
    }
    dropOpen.value = !dropOpen.value
  }
  const roots = useDialogRoots(openers.activeProject)

  // Help: shortcuts list + this view's guide (ShortcutsDialog / OnboardingTour live in App.vue).
  const paneBar = ref<HTMLElement | null>(null)
  provide('ccm-pane-bar', paneBar)

  function clearSeenAttention(): void {
    const pane = workspace.active
    if (pane?.attention && props.visible && document.hasFocus()) workspace.update(pane.key, { attention: undefined })
  }
  watch(() => [props.visible, workspace.activeKey, workspace.active?.attention], clearSeenAttention)

  const keys = useWorkspaceKeys({
    visible,
    isNext,
    stageOn: layout.stageOn,
    stageShown: layout.stageShown,
    multiPane: layout.gridMulti,
    visibleTabKeys: tabs.visibleTabKeys,
    visibleTabs: tabs.visibleTabs,
    focusOn,
    toggleFocusMode: focusMode.toggle,
    quickOpen: openers.quickOpen,
    openQuick: openers.openQuick,
    showExplorer: openers.showExplorer,
    showSearch: () => openers.showSearch(),
    openMenu: () => launch.openMenu(),
    splitActive: (dir) => launch.splitActive(dir),
    closePanes,
    moveActiveTab: strip.moveActiveTab,
    toggleZoom: () => layout.toggleZoom(),
    reopenLast: close.reopenLast,
    notesRoot,
    activeProject: openers.activeProject,
    toggleDropTerm,
    projectStep,
    addGroupNow: groups.addGroupNow,
    detachTab: (key) => drag.nextLayout.detach(key),
    announce,
  })

  const peers = usePeersStore()
  const terminals = useTerminalsStore()
  let heardKey = peers.pulses.at(-1)?.key ?? 0
  watch(
    () => peers.pulses,
    (list) => {
      const fresh = list.filter((p) => p.key > heardKey)
      heardKey = list.at(-1)?.key ?? heardKey
      const last = [...fresh].reverse().find((p) => p.kind === 'message' && workspace.paneByTerminal.has(p.to))
      if (!last || !props.visible) return
      const name = (id: string): string => displayTitle(terminals.byId[id]) || t('peerWs.someone')
      announce(t('peer.live', { to: name(last.to), from: name(last.from), n: last.n }, last.n))
    },
  )

  const compactFlow = useCompact()
  watch(
    () => compactFlow.notice.value?.n,
    () => compactFlow.notice.value && announce(compactFlow.notice.value.text),
  )

  let unregisterBridge: (() => void) | null = null

  onMounted(() => {
    unregisterBridge = registerWorkspaceBridge({
      ...sideEvents,
      projectDrag: (e, src, el) => drag.startExternalDrag(e, { kind: 'project', ...src }, el),
      paneDrag: (e, key, el) => {
        if (isNext.value && workspace.tabOf(key)) drag.startExternalDrag(e, { kind: 'pane', key, rail: true }, el)
      },
      track: (kind, change) => drag.nextLayout.track(kind, change),
    })
    // First workspace visit (or after the app's data was reset): ask for every folder once instead of per folder later.
    void fullAccess('first')
    // Capture: runs before xterm's own handler sees the key.
    window.addEventListener('keydown', keys.onGlobalKey, true)
    window.addEventListener('keyup', keys.onGlobalKeyUp, true)
    window.addEventListener('blur', keys.overviewCommit)
    window.addEventListener('focus', clearSeenAttention)
    window.addEventListener('resize', side.onViewportResize)
    layout.observeCanvas()
  })

  onBeforeUnmount(() => {
    unregisterBridge?.()
    window.removeEventListener('keydown', keys.onGlobalKey, true)
    window.removeEventListener('keyup', keys.onGlobalKeyUp, true)
    window.removeEventListener('blur', keys.overviewCommit)
    window.removeEventListener('focus', clearSeenAttention)
    window.removeEventListener('resize', side.onViewportResize)
    launch.disposeMenu()
    layout.stopCanvas()
    workspace.setClosedNamer(null)
  })

  return {
    props,
    workspace,
    info,
    isNext,
    ...side,
    explorerOn,
    onExplorerToggle,
    focusOn,
    dragAnnounce,
    announce,
    paneOf,
    ...layout,
    ...tabs,
    ...launch,
    ...openers,
    ...start,
    ...close,
    ...strip,
    ...groups,
    mouseSplit,
    mouseClose,
    mouseFocus,
    ...drag,
    ...projectClose,
    sideEvents,
    projectStep,
    prompts,
    nav,
    ui,
    notesRoot,
    dropMounted,
    dropOpen,
    dropCwd,
    ...roots,
    paneBar,
    overview: keys.overview,
    overviewCols: keys.overviewCols,
  }
}

export type WorkspaceViewCtx = ReturnType<typeof useWorkspaceView>
export const WS_VIEW: InjectionKey<WorkspaceViewCtx> = Symbol('ws-view')
