import { computed, nextTick, ref, watch, type ComputedRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import { useSettingsStore } from '../../../../core/stores/settings'
import { folderName } from '../../../rail/lib/sidebarRows'
import { monogram } from '../../../rail/lib/projectRow'
import { useRail } from '../../../rail/composables/useRail'
import { boxes, clampRatio, dividers, foldedKeys, foldLayout, GROUP_CHROME, groupBoxes, groupsOf, leaves, MIN_PANE, type Box, type Divider } from '../../lib/splitLayout'
import { snapRatio } from '../../lib/layoutSnap'
import { useWorkspaceStore, type Pane, type Tab } from '../../stores/workspace'
import { useStageStore } from '../../stores/stage'
import { stageBoxes, stageKeys } from '../../lib/stage'
import type { usePaneInfo } from '../usePaneInfo'
import { boxStyle, dividerStyle, groupBoxStyle, groupContentPx, groupDividerStyle } from '../../components/view/geometry'
import type { GroupFrame } from '../../components/view/GroupFrames.vue'

export interface CanvasLayoutDeps {
  isNext: ComputedRef<boolean>
  paneOf: (key: string) => Pane | undefined
  announce: (text: string) => void
  info: ReturnType<typeof usePaneInfo>
}

const MIN_PANE_PX = MIN_PANE.w
const MIN_PANE_H_PX = MIN_PANE.h
const FOLD_STRIP = { w: 36, h: GROUP_CHROME.head + GROUP_CHROME.pad }

export function useCanvasLayout(o: CanvasLayoutDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const settings = useSettingsStore()
  const rail = useRail()
  const stage = useStageStore()
  const info = o.info

  const canvas = ref<HTMLElement | null>(null)
  const canvasSize = ref({ w: 0, h: 0 })
  let canvasObserver: ResizeObserver | null = null

  function focusActivePane(): void {
    const key = workspace.activeKey
    if (key) canvas.value?.querySelector<HTMLElement>(`[data-pane="${CSS.escape(key)}"] .xterm-helper-textarea`)?.focus()
  }

  const tabZoom = (tab: Tab | null | undefined): string | null => {
    if (!tab?.zoom) return null
    const keys = leaves(tab.root)
    return keys.length > 1 && keys.includes(tab.zoom) ? tab.zoom : null
  }
  const stageOn = computed(() => stage.mode === 'stage')
  const stageSingle = computed(() => canvasSize.value.w > 0 && canvasSize.value.w < MIN_PANE_PX * 2)
  const stageShown = computed(() =>
    stageOn.value ? stageKeys({ pair: stage.pair, count: stage.count, active: workspace.activeKey, keys: workspace.panes.map((p) => p.key), single: stageSingle.value, recent: (k) => workspace.panes.find((p) => p.key === k)?.focusedAt ?? 0 }) : [],
  )
  const zoomedKey = computed(() => (stageOn.value ? null : tabZoom(workspace.activeTab)))
  const folding = computed(() => (workspace.activeTab ? foldLayout(workspace.activeTab.root, canvasSize.value, FOLD_STRIP) : null))
  const foldedPanes = computed(() => (workspace.activeTab ? foldedKeys(workspace.activeTab.root) : new Set<string>()))
  const layoutBoxes = computed(() => {
    const all = folding.value ? boxes(folding.value.root) : new Map<string, Box>()
    for (const k of foldedPanes.value) all.delete(k)
    return all
  })
  const tabBoxes = computed(() => (stageOn.value ? stageBoxes(stageShown.value) : zoomedKey.value ? new Map<string, Box>([[zoomedKey.value, { x: 0, y: 0, w: 1, h: 1 }]]) : layoutBoxes.value))
  const tabDividers = computed(() => {
    const f = folding.value
    if (!f || zoomedKey.value || stageOn.value) return []
    const shut = new Set(groupsOf(f.root).filter((g) => g.folded).map((g) => g.project))
    return dividers(f.root).filter((d) => !f.locked.includes(d.path) && !(d.group !== undefined && shut.has(d.group)))
  })
  const multiPane = computed(() => tabBoxes.value.size > 1)
  const gridMulti = computed(() => multiPane.value && !stageOn.value)
  const hiddenCount = computed(() => (zoomedKey.value ? layoutBoxes.value.size - 1 : 0))
  const isZoomed = (key: string): boolean => key === zoomedKey.value
  const hiddenOf = (key: string): number => (isZoomed(key) ? hiddenCount.value : 0)
  const paneDim = (key: string): boolean => settings.dimInactive && multiPane.value && key !== workspace.activeKey

  const groupFrames = computed<GroupFrame[]>(() => {
    const tab = workspace.activeTab
    if (!tab || zoomedKey.value || stageOn.value) return []
    const root = folding.value?.root ?? tab.root
    const list = groupsOf(root)
    if (list.length < 2) return []
    const at = groupBoxes(root)
    const size = canvasSize.value
    return list.map((g) => {
      const name = g.name || (g.project ? folderName(g.project) : t('groupsV99.home'))
      const box = at.get(g.project)!
      return {
        project: g.project,
        name,
        letter: monogram(name),
        tone: g.tone ?? rail.toneOf(g.project),
        count: g.keys.length,
        active: !!workspace.activeKey && g.keys.includes(workspace.activeKey),
        folded: !!g.folded,
        vertical: box.w * size.w < box.h * size.h,
        box,
      }
    })
  })
  const frameBoxes = computed(() => new Map(groupFrames.value.map((f) => [f.project, f.box])))
  const paneFrame = computed(() => {
    const out = new Map<string, Box>()
    const tab = workspace.activeTab
    if (!tab || !groupFrames.value.length) return out
    for (const g of groupsOf(tab.root)) for (const k of g.keys) out.set(k, frameBoxes.value.get(g.project)!)
    return out
  })
  const paneStyle = (key: string): Record<string, string> => {
    const box = tabBoxes.value.get(key)!
    const frame = paneFrame.value.get(key)
    return frame ? groupBoxStyle(box, frame) : boxStyle(box)
  }
  const paneGroup = (key: string): string | undefined => {
    const tab = workspace.tabOf(key)
    return tab ? groupsOf(tab.root).find((g) => g.keys.includes(key))?.project : undefined
  }
  const divStyle = (d: Divider): Record<string, string> => {
    const frame = d.group !== undefined ? frameBoxes.value.get(d.group) : undefined
    return frame ? groupDividerStyle(d, frame) : dividerStyle(d)
  }

  /** Ratio bounds that keep both sides of a split at least the minimum pane size. */
  function ratioBounds(d: Divider): [number, number] {
    const span = d.dir === 'row' ? d.box.w * canvasSize.value.w : d.box.h * canvasSize.value.h
    const min = d.dir === 'row' ? MIN_PANE_PX : MIN_PANE_H_PX
    const lo = span > 0 ? Math.max(clampRatio(0), min / span) : clampRatio(0)
    const hi = span > 0 ? Math.min(clampRatio(1), 1 - min / span) : clampRatio(1)
    return lo <= hi ? [lo, hi] : [0.5, 0.5]
  }

  function setDivider(d: Divider, ratio: number): void {
    const tab = workspace.activeTab
    if (!tab) return
    const [lo, hi] = ratioBounds(d)
    workspace.setRatio(tab.key, d.path, Math.min(hi, Math.max(lo, ratio)))
  }

  const dividerLive = ref<string | null>(null)

  function startDrag(d: Divider, e: PointerEvent): void {
    const el = canvas.value
    if (!el) return
    const handle = e.currentTarget as HTMLElement
    handle.setPointerCapture(e.pointerId)
    const whole = el.getBoundingClientRect()
    const g = d.group !== undefined ? frameBoxes.value.get(d.group) : undefined
    const area = g ? groupContentPx(g, whole) : null
    const toCanvas = (x: number, y: number): [number, number] =>
      g && area ? [g.x + ((x - area.left) / area.width) * g.w, g.y + ((y - area.top) / area.height) * g.h] : [(x - whole.left) / whole.width, (y - whole.top) / whole.height]
    let frame = 0
    const snap = o.isNext.value
    const span = d.dir === 'row' ? (g && area ? (area.width * d.box.w) / g.w : whole.width * d.box.w) : g && area ? (area.height * d.box.h) / g.h : whole.height * d.box.h
    if (snap) dividerLive.value = d.path
    const move = (ev: PointerEvent): void => {
      cancelAnimationFrame(frame)
      frame = requestAnimationFrame(() => {
        const [fx, fy] = toCanvas(ev.clientX, ev.clientY)
        const r = d.dir === 'row' ? (fx - d.box.x) / d.box.w : (fy - d.box.y) / d.box.h
        setDivider(d, snap && !ev.altKey ? snapRatio(r, span) : r)
      })
    }
    const end = (): void => {
      if (snap) dividerLive.value = null
      handle.removeEventListener('pointermove', move)
      handle.removeEventListener('pointerup', end)
      handle.removeEventListener('pointercancel', end)
    }
    handle.addEventListener('pointermove', move)
    handle.addEventListener('pointerup', end)
    handle.addEventListener('pointercancel', end)
  }

  function onDividerDblClick(d: Divider): void {
    if (o.isNext.value) setDivider(d, 0.5)
  }

  function onDividerKey(d: Divider, e: KeyboardEvent): void {
    const back = d.dir === 'row' ? 'ArrowLeft' : 'ArrowUp'
    const fwd = d.dir === 'row' ? 'ArrowRight' : 'ArrowDown'
    if (e.key !== back && e.key !== fwd) return
    e.preventDefault()
    setDivider(d, d.ratio + (e.key === fwd ? 0.05 : -0.05))
  }

  function toggleZoom(key = workspace.activeKey): void {
    const tab = key ? workspace.tabOf(key) : undefined
    if (!key || !tab) return
    const n = leaves(tab.root).length
    const on = tab.zoom !== key
    if (on && n < 2) return
    const pane = o.paneOf(key)
    withViewTransition(() => {
      workspace.toggleZoom(key)
      void nextTick(() => {
        const focused = document.activeElement
        if (!focused || focused === document.body || !focused.isConnected) focusActivePane()
      })
    })
    o.announce(on ? t('workspace.zoom.said.on', { name: pane ? info.titleOf(pane) : '', n: n - 1 }, n - 1) : t('workspace.zoom.said.off', { n }))
  }

  function unzoomTab(tab: Tab): void {
    if (!tabZoom(tab)) return
    withViewTransition(() => workspace.clearZoom(tab.key))
    o.announce(t('workspace.zoom.said.off', { n: leaves(tab.root).length }))
  }

  function toggleDim(): void {
    settings.dimInactive = !settings.dimInactive
  }
  watch(
    () => settings.dimInactive,
    (on) => o.announce(t(on ? 'workspace.dim.said.on' : 'workspace.dim.said.off')),
  )

  function observeCanvas(): void {
    canvasObserver = new ResizeObserver(([entry]) => {
      if (entry) workspace.canvasSize = canvasSize.value = { w: entry.contentRect.width, h: entry.contentRect.height }
    })
    if (canvas.value) canvasObserver.observe(canvas.value)
  }

  function stopCanvas(): void {
    canvasObserver?.disconnect()
  }

  return {
    canvas,
    canvasSize,
    focusActivePane,
    tabZoom,
    zoomedKey,
    layoutBoxes,
    tabBoxes,
    tabDividers,
    multiPane,
    gridMulti,
    stageOn,
    stageSingle,
    stageShown,
    isZoomed,
    hiddenOf,
    paneDim,
    groupFrames,
    paneFrame,
    paneStyle,
    paneGroup,
    divStyle,
    dividerLive,
    startDrag,
    onDividerDblClick,
    onDividerKey,
    toggleZoom,
    unzoomTab,
    toggleDim,
    observeCanvas,
    stopCanvas,
  }
}

export type CanvasLayout = ReturnType<typeof useCanvasLayout>
