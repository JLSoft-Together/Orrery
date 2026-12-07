import { computed, nextTick, provide, type ComputedRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import { isMac } from '../../../../core/lib/platform'
import { RAIL_PROJECT_DRAG, useRail } from '../../../rail/composables/useRail'
import { useNextLayout, type LayoutChange } from '../../../next/components/canvas/useNextLayout'
import { DOCK_PERCENT, DROP_MIN } from '../../../next/lib/dropCompass'
import type { Box, Edge, SplitDir } from '../../lib/splitLayout'
import { isTerm, presetOf, useWorkspaceStore, type Pane, type Tab } from '../../stores/workspace'
import { RAIL_PANE_DRAG, usePaneDrag, type PaneDragSource, type PaneDropAction } from '../usePaneDrag'
import type { usePaneInfo } from '../usePaneInfo'

export interface WorkspaceDragDeps {
  isNext: ComputedRef<boolean>
  info: ReturnType<typeof usePaneInfo>
  canvas: Ref<HTMLElement | null>
  canvasSize: Ref<{ w: number; h: number }>
  tabRow: Ref<HTMLElement | null>
  tabStrip: Ref<HTMLElement | null>
  tabBoxes: ComputedRef<Map<string, Box>>
  multiPane: ComputedRef<boolean>
  zoomedKey: ComputedRef<string | null>
  tabDraggable: () => boolean
  paneOf: (key: string) => Pane | undefined
  paneGroup: (key: string) => string | undefined
  tabName: (tab: Tab) => string
  tabPrimary: (tab: Tab) => Pane | undefined
  reorderTab: (key: string, slot: number) => void
  groupToTab: (project: string, name: string) => void
  toggleZoom: (key?: string | null) => void
  splitActive: (dir?: SplitDir, choice?: undefined, key?: string | null) => void
  mouseClose: (key: string) => void
  focusActivePane: () => void
  announce: (text: string) => void
}

const SPRING_MS = 600

export function useWorkspaceDrag(o: WorkspaceDragDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const rail = useRail()
  const { isNext, info, paneOf, announce } = o

  const {
    source: dragSource,
    preview: dropPreview,
    toStrip: dropToStrip,
    pointer: dragPointer,
    caret: dropCaret,
    spring: dragSpring,
    onDown: onDragDown,
    startFrom: startExternalDrag,
  } = usePaneDrag({
    canvas: o.canvas,
    strip: o.tabRow,
    tabList: o.tabStrip,
    sourceAt(target) {
      const tabEl = target.closest<HTMLElement>('[data-tab]')
      if (tabEl) {
        const tab = workspace.tabs.find((x) => x.key === tabEl.dataset.tab)
        return tab && o.tabDraggable() ? { kind: 'tab', key: tab.key } : null
      }
      const key = target.closest('[data-pane-grip]')?.closest<HTMLElement>('[data-pane]')?.dataset.pane
      return key && o.multiPane.value && o.tabBoxes.value.has(key) ? { kind: 'pane', key } : null
    },
    canDock: (src) => src.kind === 'pane' || src.kind === 'group' || src.key !== workspace.activeTab?.key,
    canDockOn: (src, key, swap) =>
      src.kind !== 'pane' || (swap ? workspace.tabOf(src.key) === workspace.tabOf(key) && o.paneGroup(src.key) === o.paneGroup(key) : workspace.canDock(src.key, key)),
    swapKey: (e) => (isMac ? e.metaKey : e.ctrlKey),
    onDrop: onPaneDrop,
    compass: () => isNext.value,
    minPane: DROP_MIN,
    spring: {
      ms: SPRING_MS,
      canSpring: (src, key) => isNext.value && src.kind === 'pane' && key !== workspace.activeTab?.key,
      onSpring: (key) => workspace.activateTab(key),
    },
  })
  provide(RAIL_PROJECT_DRAG, (e, src, el) => startExternalDrag(e, { kind: 'project', ...src }, el))
  provide(RAIL_PANE_DRAG, (e, key, el) => {
    if (isNext.value && workspace.tabOf(key)) startExternalDrag(e, { kind: 'pane', key, rail: true }, el)
  })

  const nextLayout = useNextLayout({
    isNext,
    canvasSize: o.canvasSize,
    tabBoxes: o.tabBoxes,
    multiPane: o.multiPane,
    zoomedKey: o.zoomedKey,
    toggleZoom: (key) => o.toggleZoom(key),
    split: (dir, key) => o.splitActive(dir, undefined, key),
    close: (key) => o.mouseClose(key),
    announce,
    focusPane: () => void nextTick(o.focusActivePane),
  })

  // Past the middle of the window the ghost hangs left of the pointer, so it never leaves the screen.
  const ghostStyle = computed(() => {
    const { x, y } = dragPointer.value
    const flip = x > window.innerWidth / 2
    return { left: `${flip ? x - 14 : x + 14}px`, top: `${y + 14}px`, transform: flip ? 'translateX(-100%)' : undefined }
  })

  const edgeWord = (edge: Edge): string => t(`workspace.drag.edge.${edge}`)

  const dragLabel = computed(() => {
    const src = dragSource.value
    if (!src) return ''
    if (src.kind === 'project' || src.kind === 'group') return src.name
    if (src.kind === 'tab') {
      const tab = workspace.tabs.find((x) => x.key === src.key)
      return tab ? o.tabName(tab) : ''
    }
    const pane = paneOf(src.key)
    return pane ? info.titleOf(pane) : ''
  })
  const dragPane = computed(() => {
    const src = dragSource.value
    if (src?.kind === 'pane') return paneOf(src.key)
    if (src?.kind === 'project' || src?.kind === 'group') return undefined
    const tab = src && workspace.tabs.find((x) => x.key === src.key)
    return tab ? o.tabPrimary(tab) : undefined
  })

  /** What letting go now would do, shown in the ghost. */
  const dropWord = computed(() => {
    if (dropToStrip.value) return t('workspace.drag.newTab')
    if (dropCaret.value !== null) return t('workspace.tabStrip.moveHere')
    const p = dropPreview.value
    if (!p) return ''
    if (dragSource.value?.kind === 'project' && p.edge) return `${t('railSelect.dropProject')}, ${edgeWord(p.edge)}`
    if (dragSource.value?.kind === 'group' && p.edge) return `${t('groupsV99.dropGroup')}, ${edgeWord(p.edge)}`
    return p.edge ? t('workspace.drag.dock', { edge: edgeWord(p.edge) }) : t('workspace.drag.swap')
  })

  const nextDropLabel = computed(() => {
    const p = dropPreview.value
    if (!p) return ''
    if (p.bad) return t('mist.drag.tooNarrow', { left: p.bad.left, min: p.bad.min })
    if (!p.edge) return t('mist.drag.swap')
    const edge = t(`mist.drag.edge.${p.edge}`)
    const kind = dragSource.value?.kind
    if (kind === 'project') return t('mist.drag.moveProject', { edge })
    if (kind === 'group') return t('mist.drag.moveGroup', { edge })
    if (kind === 'tab') return t('mist.drag.mergeTab', { edge })
    return t('mist.drag.split', { edge, pct: DOCK_PERCENT })
  })

  const nextGhost = computed(() => {
    const src = dragSource.value
    if (!src) return null
    const pane = dragPane.value
    const tone = src.kind === 'pane' || src.kind === 'tab' ? (pane ? (isTerm(pane) ? presetOf(pane) : (pane.kind ?? 'shell')) : 'shell') : src.kind
    const agent = src.kind === 'tab' && !pane ? 'tab' : tone
    const springTab = dragSpring.value ? workspace.tabs.find((x) => x.key === dragSpring.value!.key) : undefined
    const hint = springTab
      ? t('mist.drag.holdTab', { name: o.tabName(springTab) })
      : dropToStrip.value
        ? t('mist.drag.newTab')
        : dropCaret.value !== null
          ? t('workspace.tabStrip.moveHere')
          : ''
    const status = pane && isTerm(pane) ? info.statusOf(pane) : undefined
    return {
      agent: t(`mist.drag.agent.${agent}`),
      tone,
      title: dragLabel.value,
      status,
      statusLabel: pane && status ? (info.stateText(pane) ?? undefined) : undefined,
      hint,
    }
  })

  const dragVeil = computed(() => {
    const src = dragSource.value
    return isNext.value && src?.kind === 'pane' && !src.rail && o.tabBoxes.value.has(src.key) ? src.key : null
  })

  function dropProject(src: { key: string; dir: string | null; name: string }, target: string, edge: Edge): void {
    const cluster = rail.clusters.value.find((c) => c.key === src.key)
    withViewTransition(() => {
      const done = workspace.bringProject(cluster?.tabKeys ?? [], src.dir, target, edge)
      if (done) announce(t(done === 'merged' ? 'railSelect.projectMerged' : 'railSelect.projectOpened', { name: src.name }))
      void nextTick(o.focusActivePane)
    })
  }

  function onPaneDrop(src: PaneDragSource, act: PaneDropAction): void {
    if (src.kind === 'project') {
      if (act.kind === 'dock') dropProject(src, act.key, act.edge)
      return
    }
    if (src.kind === 'group') {
      const before = nextLayout.begin()
      if (act.kind === 'newTab') o.groupToTab(src.key, src.name)
      else if (act.kind === 'dock') {
        withViewTransition(() => workspace.moveGroup(src.tab, src.key, act.key, act.edge))
        announce(t('groupsV99.reordered', { name: src.name, edge: edgeWord(act.edge) }))
      }
      nextLayout.end(before, act.kind === 'newTab' ? 'detach' : 'group')
      return
    }
    if (act.kind === 'reorder') {
      if (src.kind === 'tab') o.reorderTab(src.key, act.slot)
      return
    }
    const change: LayoutChange = src.kind === 'tab' ? 'merge' : act.kind === 'swap' ? 'swap' : act.kind === 'newTab' ? 'detach' : 'split'
    nextLayout.end(nextLayout.begin(), change)
    withViewTransition(() => {
      if (src.kind === 'tab') {
        if (act.kind === 'dock') workspace.mergeTab(src.key, act.key, act.edge)
      } else if (act.kind === 'dock') workspace.movePane(src.key, act.key, act.edge)
      else if (act.kind === 'swap') workspace.swapPanes(src.key, act.key)
      else workspace.detachPane(src.key)
    })
    announce(
      act.kind === 'swap'
        ? t('workspace.drag.swapped')
        : act.kind === 'newTab'
          ? t('workspace.drag.detached')
          : t(src.kind === 'tab' ? 'workspace.drag.merged' : 'workspace.drag.moved', { edge: edgeWord(act.edge) }),
    )
    void nextTick(o.focusActivePane)
  }

  return {
    dragSource,
    dropPreview,
    dropToStrip,
    dragPointer,
    dropCaret,
    dragSpring,
    onDragDown,
    startExternalDrag,
    nextLayout,
    ghostStyle,
    dragLabel,
    dragPane,
    dropWord,
    nextDropLabel,
    nextGhost,
    dragVeil,
  }
}

export type WorkspaceDragApi = ReturnType<typeof useWorkspaceDrag>
