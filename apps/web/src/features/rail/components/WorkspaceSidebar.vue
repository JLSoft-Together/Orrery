<script setup lang="ts">
import { computed, inject, nextTick, provide, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { PtyPreset } from '@ccm/shared'
import { ChevronsDownUp, LoaderCircle, Minus, Plus, Search, X } from 'lucide-vue-next'
import { useClusterDrag } from '../composables/useClusterDrag'
import { useCompact } from '../../agent-tools/composables/useCompact'
import { usePaneActions } from '../../workspace/composables/usePaneActions'
import { useOpenProject } from '../../workspace/composables/useOpenProject'
import { RAIL_PROJECT_DRAG, RAIL_SELECTED, RAIL_TAB_STOP, useRail } from '../composables/useRail'
import { useRailDrag, type RailDrop } from '../composables/useRailDrag'
import { hasDeepSeek, hasRun } from '../../../core/lib/desktop'
import { onDustLeave } from '../../workspace/lib/dust'
import type { MenuEntry } from '../../../core/lib/menu'
import { motionMs, pinLeaving, retireOverlay } from '../../../core/lib/motion'
import { isMac } from '../../../core/lib/platform'
import { hasChanges, hasEnvCheck, hasExplorer, hasI18nScan, hasLog, hasPreview, hasReveal, pickFile, revealPath } from '../../../core/lib/preview'
import { hasPermAdvisor } from '../../agent-tools/lib/permAdvisor'
import { hasBuildClean } from '@features/disk'
import { hasGhIssues, hasWtSweep, useGitToolsStore } from '@features/git'
import { hasCtxSources } from '../../agent-tools/lib/ctxSources'
import { hasLayouts, hasScripts, listLayouts, type SavedLayout } from '../../workspace/lib/projects'
import type { RailDragSource } from '../lib/railDrag'
import { isSolo, rowLines, tabStopOf, type RailCheckout, type RailCluster, type RailGroup, type RailRow } from '../lib/railModel'
import { sectionRange } from '../lib/clusterReorder'
import { buildSections, railMoveIndexes } from '../lib/railView'
import { emptyMenu, groupMenu, isMenuKey, projectKindOf, projectMenu as buildProjectMenu, rowMenu } from '../lib/railMenu'
import { clickSelect, extendSelect, NO_SELECTION, pruneSelection, selectionFacts, selectionMenu, selectionPanes, type RailSelection } from '../lib/railSelect'
import { leaves, type SplitDir } from '../../workspace/lib/splitLayout'
import { useRunStore } from '../../run/stores/run'
import { useProjectNotifyStore } from '../../notify/stores/projectNotify'
import { isNotifyLevel } from '../../notify/projectLevel'
import { useUiStore } from '../../../core/stores/ui'
import { forkReady } from '../../workspace/composables/useForkMenu'
import { isTerm, presetOf, resumeIdOf, useWorkspaceStore, workCwd, type SplitChoice } from '../../workspace/stores/workspace'
import ContextMenu from '../../../core/components/ui/ContextMenu.vue'
import ProjectMenu from '../../workspace/components/ProjectMenu.vue'
import RailClusterView from './RailClusterView.vue'
import SplitMenu from '../../workspace/components/SplitMenu.vue'

/** `narrow`: run badges shrink to icons; `only`: one cluster (rail column flyout); `flat`: no material of its own. */
const props = defineProps<{ narrow?: boolean; only?: string; flat?: boolean }>()
const emit = defineEmits<{
  scripts: [root: string]
  run: [root: string]
  saveLayout: [root: string, name: string]
  manageLayouts: [root: string, name: string]
  openLayout: [layout: SavedLayout]
  close: [keys: string[]]
  closeProject: [cluster: RailCluster]
  split: [paneKey: string, dir: SplitDir, choice: SplitChoice]
  explorer: [paneKey: string]
}>()

const { t } = useI18n()
const workspace = useWorkspaceStore()
const rail = useRail()
const { available: openable, picking, openProject: pickProjectFolder } = useOpenProject()
const clusters = computed(() => (props.only ? rail.clusters.value.filter((c) => c.key === props.only) : rail.clusters.value))

const COLLAPSED_KEY = 'ccm.workspace.sideCollapsed'
const collapsed = ref<Set<string>>(readCollapsed())
function readCollapsed(): Set<string> {
  try {
    const v = JSON.parse(localStorage.getItem(COLLAPSED_KEY) ?? '[]') as unknown
    return new Set(Array.isArray(v) ? v.filter((k): k is string => typeof k === 'string') : [])
  } catch {
    return new Set()
  }
}
watch(
  collapsed,
  (set) => {
    try {
      localStorage.setItem(COLLAPSED_KEY, JSON.stringify([...set].slice(-50)))
    } catch {
      // preference only
    }
  },
  { deep: true },
)
const AUTO_COLLAPSE_KEY = 'ccm.workspace.autoCollapse'
const autoCollapse = ref(readAutoCollapse())
function readAutoCollapse(): boolean {
  try {
    return localStorage.getItem(AUTO_COLLAPSE_KEY) === '1'
  } catch {
    return false
  }
}
function setAutoCollapse(on: boolean): void {
  autoCollapse.value = on
  try {
    localStorage.setItem(AUTO_COLLAPSE_KEY, on ? '1' : '0')
  } catch {
    // preference only
  }
  if (on) collapseOthers()
}
const activeClusterKey = computed(() => rail.clusters.value.find((c) => c.active)?.key ?? null)
/** Every project folded but the one being worked in, which opens. */
function collapseOthers(): void {
  const keep = activeClusterKey.value
  collapsed.value = new Set([...collapsed.value, ...rail.clusters.value.map((c) => c.key)].filter((k) => k !== keep))
}
watch(activeClusterKey, (key, before) => {
  if (autoCollapse.value && key && key !== before) collapseOthers()
})

// A project with one pane starts folded on its header; opening it is not remembered across sessions.
const soloOpen = ref<Set<string>>(new Set())
const isShut = (c: RailCluster): boolean => (isSolo(c) ? !soloOpen.value.has(c.key) : collapsed.value.has(c.key))
const isShutKey = (key: string): boolean => {
  const c = rail.clusters.value.find((x) => x.key === key)
  return c ? isShut(c) : collapsed.value.has(key)
}

function toggle(c: RailCluster, open?: boolean): void {
  if (isSolo(c)) {
    const next = new Set(soloOpen.value)
    if (open ?? !next.has(c.key)) next.add(c.key)
    else next.delete(c.key)
    soloOpen.value = next
    return
  }
  const next = new Set(collapsed.value)
  const shut = open === undefined ? !next.has(c.key) : !open
  if (shut) next.add(c.key)
  else next.delete(c.key)
  collapsed.value = next
}

const nameOf = (c: RailCluster): string => (c.key === 'home' ? t('workspace.side.home') : c.name)

const OTHERS_KEY = 'ccm.rail.othersOpen'
const othersOpen = ref(readOthersOpen())
function readOthersOpen(): boolean {
  try {
    return localStorage.getItem(OTHERS_KEY) === '1'
  } catch {
    return false
  }
}
function toggleOthers(): void {
  othersOpen.value = !othersOpen.value
  try {
    localStorage.setItem(OTHERS_KEY, othersOpen.value ? '1' : '0')
  } catch {
    // preference only
  }
}

const query = ref('')
const filtering = computed(() => query.value.trim() !== '')
const sections = computed(() => buildSections(clusters.value, query.value, nameOf))
/** A filter opens the remembered projects too: a match must never hide behind "N more". */
const othersShown = computed(() => filtering.value || othersOpen.value)
const shown = computed<RailCluster[]>(() => {
  if (props.only) return clusters.value
  const s = sections.value
  return [...s.agents, ...s.opened, ...(othersShown.value ? s.others : [])]
})

type ListItem = { kind: 'label'; key: string; text: string } | { kind: 'cluster'; key: string; cluster: RailCluster; index: number } | { kind: 'more'; key: string; n: number }
const listItems = computed<ListItem[]>(() => {
  const s = sections.value
  const out: ListItem[] = []
  let index = 0
  const add = (list: RailCluster[]): void => {
    for (const cluster of list) out.push({ kind: 'cluster', key: cluster.key, cluster, index: index++ })
  }
  if (props.only) {
    add(clusters.value)
    return out
  }
  const labels = s.agents.length > 0 && s.opened.length > 0
  if (labels) out.push({ kind: 'label', key: 'label:agents', text: t('railV92.agents') })
  add(s.agents)
  if (labels) out.push({ kind: 'label', key: 'label:opened', text: t('railV92.opened') })
  add(s.opened)
  if (s.others.length) out.push({ kind: 'label', key: 'label:recent', text: t('railV92.recent') })
  if (s.others.length && !filtering.value) out.push({ kind: 'more', key: 'more:others', n: s.others.length })
  if (othersShown.value) add(s.others)
  return out
})

const filterEl = ref<HTMLInputElement | null>(null)
function clearFilter(): void {
  query.value = ''
  filterEl.value?.focus()
}
function onFilterKey(e: KeyboardEvent): void {
  if (e.key === 'Escape' && query.value) {
    e.preventDefault()
    e.stopPropagation()
    query.value = ''
  } else if (e.key === 'ArrowDown') {
    const first = [...(list.value?.querySelectorAll<HTMLElement>('[data-side-item]') ?? [])].find((n) => n.offsetParent && !n.closest('[inert]'))
    if (!first) return
    e.preventDefault()
    first.focus()
  }
}

const lastFocus = ref<string | null>(null)
const tabStop = computed(() => tabStopOf(shown.value, isShutKey, lastFocus.value))
provide(RAIL_TAB_STOP, (id) => tabStop.value === id)

function onFocusIn(e: FocusEvent): void {
  const id = (e.target as HTMLElement).closest<HTMLElement>('[data-side-item]')?.dataset.sideId
  if (id) lastFocus.value = id
}

const selection = ref<RailSelection>(NO_SELECTION)
const selectedSet = computed(() => new Set(selection.value.keys))
provide(RAIL_SELECTED, (key) => selectedSet.value.has(key))
const allRows = computed(() => new Map(rail.clusters.value.flatMap((c) => c.checkouts.flatMap((k) => k.rows)).map((r) => [r.key, r] as const)))
watch(allRows, (rows) => {
  selection.value = pruneSelection(selection.value, (k) => rows.has(k))
})
const selectHint = computed(() => t(isMac ? 'railSelect.hintMac' : 'railSelect.hint'))

function clearSelection(): void {
  selection.value = NO_SELECTION
}

function announceSelection(): void {
  const n = selection.value.keys.length
  announce.value = n ? t('railSelect.count', { n }, n) : t('railSelect.clear')
}

const visibleRowKeys = (): string[] =>
  [...(navEl.value?.querySelectorAll<HTMLElement>('[data-side-row]') ?? [])].filter((n) => n.offsetParent && !n.closest('[inert]')).flatMap((n) => (n.dataset.rowKey ? [n.dataset.rowKey] : []))
const focusedRowKey = (): string | null => [...allRows.value.values()].find((r) => r.focused)?.key ?? null

function onRowClickCapture(e: MouseEvent): void {
  const btn = (e.target as HTMLElement).closest<HTMLElement>('[data-side-row]')
  const key = btn?.dataset.rowKey
  if (!btn || !key) return
  const toggle = isMac ? e.metaKey : e.ctrlKey
  if (!toggle && !e.shiftKey) {
    if (selection.value.keys.length) clearSelection()
    return
  }
  e.preventDefault()
  e.stopPropagation()
  window.getSelection()?.removeAllRanges()
  selection.value = clickSelect(selection.value, key, visibleRowKeys(), { toggle, range: e.shiftKey }, focusedRowKey())
  btn.focus()
  announceSelection()
}

function selectedPanes(): string[] {
  return selectionPanes(
    selection.value.keys,
    (k) => {
      const r = allRows.value.get(k)
      return r && { paneKey: r.paneKey, tabKey: r.tabKey, tabRow: r.key.startsWith('tab:') }
    },
    tabLeaves,
  )
}

function showSelectionMenu(at: DOMRect, trigger: HTMLElement | null): void {
  ++menuSeq
  const panes = selectedPanes()
  const facts = selectionFacts(panes, (k) => {
    const tab = workspace.tabOf(k)
    return tab && { key: tab.key, size: leaves(tab.root).length }
  })
  ctxMenu.value = {
    at,
    trigger,
    label: t('railSelect.menuLabel', { n: panes.length }),
    entries: selectionMenu({ count: panes.length, ...facts }, t),
    pick: (id) => pickSelection(id, panes),
  }
}

function pickSelection(id: string, panes: string[]): void {
  if (id === 'sel-group') {
    if (workspace.groupPanes(panes)) flash(t('railSelect.grouped', { n: panes.length }))
  } else if (id === 'sel-ungroup') {
    const n = workspace.ungroupPanes(panes)
    if (n) flash(t('railSelect.ungrouped', { n }, n))
  } else if (id === 'sel-close') emit('close', panes)
  clearSelection()
}

const projectDrag = inject(RAIL_PROJECT_DRAG, null)

function startProjectDrag(e: PointerEvent): void {
  const target = e.target as HTMLElement
  const head = target.closest<HTMLElement>('[data-side-head]')
  if (!projectDrag || !head || target.closest('[data-no-drag]')) return
  const c = rail.clusters.value.find((x) => x.key === head.closest<HTMLElement>('[data-group]')?.dataset.group)
  if (c) projectDrag(e, { key: c.key, dir: headDir(c) ?? c.history[0] ?? null, name: nameOf(c) }, head)
}

/** A filtered cluster only lists its matching rows; actions still act on the whole project. */
const fullOf = (c: RailCluster): RailCluster => rail.clusters.value.find((x) => x.key === c.key) ?? c
/** Folder the header acts on: the active checkout, else the main one (a worktree tab never gets the main checkout's root). */
const headDir = (c: RailCluster): string | null => (c.checkouts.find((k) => k.active) ?? c.checkouts[0])?.path ?? c.root

function tabLeaves(tabKey: string): string[] {
  const tab = workspace.tabs.find((x) => x.key === tabKey)
  return tab ? leaves(tab.root) : []
}

function closeGroup(group: RailGroup): void {
  const keys = tabLeaves(group.tabKey)
  if (keys.length) emit('close', keys)
}

function activateGroup(group: RailGroup): void {
  const tab = workspace.tabs.find((x) => x.key === group.tabKey)
  if (tab) workspace.activate(tab.focus)
}

function closeRow(row: RailRow): void {
  if (row.key.startsWith('tab:')) {
    const tab = workspace.tabs.find((x) => x.key === row.tabKey)
    if (tab) emit('close', leaves(tab.root))
  } else emit('close', [row.paneKey])
}

function openCheckout(k: RailCheckout): void {
  const row = k.rows.find((r) => r.focused) ?? k.rows.find((r) => r.tabActive) ?? k.rows[0]
  if (row) workspace.activate(row.paneKey)
  else if (k.path) workspace.launch(workspace.preset, k.path)
}

function forget(c: RailCluster): void {
  for (const dir of c.history) workspace.forget(dir)
}

const list = ref<HTMLElement | null>(null)
const navEl = ref<HTMLElement | null>(null)
function moveShown(from: number, to: number): void {
  const at = railMoveIndexes(shown.value.map((c) => c.key), rail.clusters.value.map((c) => c.key), from, to)
  if (at) rail.move(at[0], at[1])
}
const shownSections = computed<number[]>(() => {
  const s = sections.value
  return [...s.agents.map(() => 0), ...s.opened.map(() => 1), ...(othersShown.value ? s.others.map(() => 2) : [])]
})
const drag = useClusterDrag(
  list,
  (from, to) => {
    if (!props.only) moveShown(from, to)
  },
  { range: (from) => (props.only ? null : sectionRange(shownSections.value, from)) },
)
const announce = ref('')

const railDrag = useRailDrag(
  navEl,
  {
    merge: (tabKey) => t('workspace.paneDrop.merge', { name: rail.tabTitleOf(tabKey) }),
    detach: () => t('workspace.paneDrop.detach'),
    blocked: () => t('workspace.paneDrop.otherProject'),
  },
  onRailDrop,
)

function onPointerDown(e: PointerEvent): void {
  drag.onDown(e)
  railDrag.onDown(e)
  startProjectDrag(e)
}

function movePane(paneKey: string, name: string, tabKey: string): void {
  const title = rail.tabTitleOf(tabKey)
  workspace.movePaneToTab(paneKey, tabKey)
  flash(t('workspace.paneDrop.moved', { pane: name, tab: title }))
}

function mergeTab(tabKey: string, targetKey: string): void {
  const target = workspace.tabs.find((x) => x.key === targetKey)
  if (!target) return
  const name = rail.tabTitleOf(tabKey)
  const title = rail.tabTitleOf(targetKey)
  workspace.mergeTab(tabKey, target.focus, 'right')
  flash(t('workspace.paneDrop.merged', { tab: name, target: title }))
}

function detach(paneKey: string, name: string): void {
  workspace.detachPane(paneKey)
  flash(t('workspace.paneDrop.detached', { pane: name }))
}

function onRailDrop(src: RailDragSource, drop: RailDrop): void {
  if (drop.type === 'detach') {
    if (src.paneKey) detach(src.paneKey, src.title)
    return
  }
  if (src.kind === 'tab') mergeTab(src.tabKey, drop.tabKey)
  else if (src.paneKey) movePane(src.paneKey, src.title, drop.tabKey)
}

const renaming = ref<string | null>(null)

function startRename(tabKey: string): void {
  const c = rail.clusters.value.find((x) => x.tabKeys.includes(tabKey))
  if (c && isShut(c)) toggle(c, true)
  renaming.value = tabKey
}

async function onRenamed(tabKey: string, saved: boolean): Promise<void> {
  const wasFocused = !!navEl.value?.contains(document.activeElement)
  renaming.value = null
  if (saved) {
    const tab = workspace.tabs.find((x) => x.key === tabKey)
    if (tab) flash(t(tab.name ? 'workspace.tabName.renamed' : 'workspace.tabName.reset', { name: rail.tabTitleOf(tabKey) }))
  }
  await nextTick()
  if (!wasFocused) return
  const key = CSS.escape(tabKey)
  navEl.value?.querySelector<HTMLElement>(`[data-side-group][data-tab-key="${key}"], [data-side-row][data-tab-key="${key}"]`)?.focus()
}

function onClusterLeave(el: Element, done: () => void): void {
  const key = (el as HTMLElement).dataset.group
  if (key && rail.clusters.value.some((c) => c.aliases.includes(key))) setTimeout(done, motionMs(150))
  else onDustLeave(el, done)
}

async function moveBy(head: HTMLElement, step: number): Promise<void> {
  if (!props.only && head.dataset.orderKey) await moveCluster(head.dataset.orderKey, step)
}

async function moveCluster(key: string, step: number): Promise<void> {
  const from = shown.value.findIndex((c) => c.key === key)
  const to = from + step
  if (from < 0 || to < 0 || to >= shown.value.length) return
  moveShown(from, to)
  await nextTick()
  const moved = shown.value.find((c) => c.key === key)
  list.value?.querySelector<HTMLElement>(`[data-side-head][data-order-key="${CSS.escape(key)}"]`)?.focus()
  if (moved) announce.value = t('workspace.rail.moved', { name: nameOf(moved), n: shown.value.findIndex((c) => c.key === key) + 1 })
}

const ui = useUiStore()
const run = useRunStore()
const projectNotify = useProjectNotifyStore()
const status = ref('')
let statusTimer: ReturnType<typeof setTimeout> | undefined
function flash(text: string): void {
  status.value = announce.value = text
  clearTimeout(statusTimer)
  statusTimer = setTimeout(() => (status.value = ''), 2500)
}

async function copyPath(path: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(path)
    flash(t('workspace.rail.menu.copied'))
  } catch {
    flash(t('workspace.rail.menu.copyFailed'))
  }
}

/** Pane a checkout's actions anchor to (Explorer root): its focused row, else the active tab's, else the first. */
const anchorOf = (k: RailCheckout | undefined): RailRow | undefined => k && (k.rows.find((r) => r.focused) ?? k.rows.find((r) => r.tabActive) ?? k.rows[0])

const ctxMenu = ref<{ at: DOMRect; trigger: HTMLElement | null; label: string; entries: MenuEntry[]; pick: (id: string) => void } | null>(null)
/** Windows fires a native `contextmenu` right after the ContextMenu / Shift+F10 keydown that already opened the menu. */
const KEY_MENU_ECHO_MS = 300
let keyMenuAt = 0
let menuSeq = 0
const echo = (): boolean => !!ctxMenu.value && performance.now() - keyMenuAt < KEY_MENU_ECHO_MS
const cursorAt = (e: MouseEvent): DOMRect => new DOMRect(e.clientX, e.clientY, 0, 0)

// Layouts and Run detection are async: fetched before the menu shows so its height never changes once measured.
async function showProjectMenu(shownCluster: RailCluster, k: RailCheckout | undefined, at: DOMRect, trigger: HTMLElement | null): Promise<void> {
  const c = fullOf(shownCluster)
  const seq = ++menuSeq
  const dir = k?.path ?? headDir(c)
  const settle = <T,>(p: Promise<T>, fallback: T): Promise<T> => Promise.race([p.catch(() => fallback), new Promise<T>((r) => setTimeout(() => r(fallback), 400))])
  const [layouts] = await Promise.all([
    hasLayouts && dir ? settle(listLayouts(dir), []) : Promise.resolve(null),
    hasRun && dir && !run.detected(dir) ? settle(run.detect(dir), null) : Promise.resolve(null),
  ])
  if (seq !== menuSeq) return
  const all = shown.value
  const at_ = all.findIndex((x) => x.key === c.key)
  const anchor = anchorOf(k ?? c.checkouts.find((x) => x.active) ?? c.checkouts[0])
  const entries = buildProjectMenu(
    {
      mac: isMac,
      deepseek: hasDeepSeek,
      dir,
      home: c.key === 'home',
      live: c.live,
      anchored: !!anchor,
      viewers: { file: hasPreview, changes: hasChanges, log: hasLog },
      scripts: hasScripts,
      run: hasRun && !!dir && run.runnable(dir),
      layouts,
      explorer: hasExplorer,
      env: hasEnvCheck,
      i18n: hasI18nScan,
      perms: hasPermAdvisor,
      buildClean: hasBuildClean,
      ghIssue: hasGhIssues,
      wtSweep: hasWtSweep,
      reveal: hasReveal,
      canUp: at_ > 0,
      canDown: at_ >= 0 && at_ < all.length - 1,
      collapsed: isShut(c),
      kind: dir ? projectKindOf(run.projectsFor(dir), run.detected(dir)) : null,
      notify: dir ? projectNotify.levelOf(dir) : undefined,
    },
    t,
  )
  const name = k && k.path && k.path !== headDir(c) ? `${nameOf(c)}, ${k.branch ?? k.path}` : nameOf(c)
  ctxMenu.value = { at, trigger, label: t('workspace.rail.menu.label', { name }), entries, pick: (id) => void pickProject(id, c, dir, anchor, layouts ?? []) }
}

async function pickProject(id: string, c: RailCluster, dir: string | null, anchor: RailRow | undefined, layouts: SavedLayout[]): Promise<void> {
  const cwd = dir ?? undefined
  if (id.startsWith('new:')) {
    const choice = id.slice(4)
    if (choice === 'browser') workspace.openBrowser('', { cwd })
    else if (choice === 'changes' && dir) workspace.openChanges(dir)
    else if (choice === 'log' && dir) workspace.openLog(dir)
    else if (choice === 'file') {
      const path = await pickFile('any', cwd)
      if (path && /\.html?$/i.test(path)) workspace.openBrowser(path, { cwd })
      else if (path) workspace.openFile(path, undefined, { cwd })
    } else workspace.launch(choice as PtyPreset, cwd)
    return
  }
  if (id.startsWith('notify:')) {
    const level = id.slice(7)
    if (isNotifyLevel(level)) {
      const roots = new Set([dir, c.root, ...c.checkouts.map((k) => k.path)].filter((p): p is string => !!p))
      for (const root of roots) projectNotify.set(root, level)
    }
    return
  }
  if (id.startsWith('layout:')) {
    const layout = layouts.find((l) => `layout:${l.id}` === id)
    if (layout) emit('openLayout', layout)
    return
  }
  switch (id) {
    case 'run':
      if (dir) emit('run', dir)
      break
    case 'scripts':
      if (dir) emit('scripts', dir)
      break
    case 'plan':
      if (dir) ui.planBoard = { dir }
      break
    case 'env':
      if (dir) ui.envCheck = { dir }
      break
    case 'i18n':
      if (dir) ui.i18nScan = { dir }
      break
    case 'perms':
      if (dir) ui.permAdvisor = { dir }
      break
    case 'gh-issue':
      if (dir) useGitToolsStore().openIssue(dir)
      break
    case 'wt-sweep':
      useGitToolsStore().openSweep()
      break
    case 'build-clean':
      if (dir) ui.buildClean = { dir }
      break
    case 'layout-save':
      if (dir) emit('saveLayout', dir, nameOf(c))
      break
    case 'layout-manage':
      if (dir) emit('manageLayouts', dir, nameOf(c))
      break
    case 'explorer':
      if (anchor) emit('explorer', anchor.paneKey)
      break
    case 'copy-path':
      if (dir) await copyPath(dir)
      break
    case 'reveal':
      if (dir) void revealPath(dir)
      break
    case 'move-up':
    case 'move-down':
      await moveCluster(c.key, id === 'move-up' ? -1 : 1)
      break
    case 'toggle':
      toggle(c)
      break
    case 'close-project':
      emit('closeProject', c)
      break
    case 'forget':
      forget(c)
      break
  }
}

const compactFlow = useCompact()

const paneActions = usePaneActions()

function showRowMenu(row: RailRow, at: DOMRect, trigger: HTMLElement | null): void {
  if (selection.value.keys.length > 1 && selectedSet.value.has(row.key)) return showSelectionMenu(at, trigger)
  if (selection.value.keys.length) clearSelection()
  ++menuSeq
  const tab = workspace.tabs.find((x) => x.key === row.tabKey)
  const cwd = workCwd(row.pane) ?? null
  const entries = rowMenu(
    {
      tabRow: row.key.startsWith('tab:'),
      cwd,
      explorer: hasExplorer,
      agent: isTerm(row.pane) && (row.kind === 'agent' || !!row.pane.terminalId),
      linked: !!row.pane.terminalId,
      context: hasCtxSources && isTerm(row.pane) && presetOf(row.pane) === 'claude',
      others: tab ? leaves(tab.root).length - 1 : 0,
      targets: rail.projectTabs(row.tabKey),
      compact: compactFlow.stateOf(row.pane),
      deepseek: hasDeepSeek,
      telegram: paneActions.telegramOf(row.pane),
      telegramOpen: paneActions.telegramOpenOf(row.pane),
      fork: forkOf(row),
    },
    t,
  )
  ctxMenu.value = { at, trigger, label: t('workspace.rail.menu.label', { name: rowName(row) }), entries, pick: (id) => pickRow(id, row, cwd) }
}

function forkOf(row: RailRow): boolean | undefined {
  if (!isTerm(row.pane) || row.kind !== 'agent') return undefined
  const preset = presetOf(row.pane)
  if (preset !== 'claude' && preset !== 'codex') return undefined
  return forkReady({ preset, cwd: workCwd(row.pane) ?? undefined, sessionId: resumeIdOf(row.pane) })
}

const rowName = (row: RailRow): string => rowLines(row, '').first

function pickRow(id: string, row: RailRow, cwd: string | null): void {
  if (id.startsWith('split:')) {
    const [, dir, choice] = id.split(':') as [string, SplitDir, SplitChoice]
    emit('split', row.paneKey, dir, choice)
    return
  }
  if (id.startsWith('move-to:')) {
    const target = id.slice('move-to:'.length)
    if (row.key.startsWith('tab:')) mergeTab(row.tabKey, target)
    else movePane(row.paneKey, rowName(row), target)
    return
  }
  const shared = paneActions.run(
    id,
    { key: row.paneKey, pane: row.pane, name: rowName(row), cwd },
    {
      rename: () => startRename(row.tabKey),
      close: () => closeRow(row),
      closeOthers: () => {
        const tab = workspace.tabs.find((x) => x.key === row.tabKey)
        const others = tab ? leaves(tab.root).filter((k) => k !== row.paneKey) : []
        if (others.length) emit('close', others)
      },
      copy: (path) => void copyPath(path),
    },
  )
  if (shared) return
  switch (id) {
    case 'move-out':
      detach(row.paneKey, rowName(row))
      break
    case 'explorer':
      emit('explorer', row.paneKey)
      break
    case 'fork': {
      const preset = presetOf(row.pane)
      const id = resumeIdOf(row.pane)
      if ((preset === 'claude' || preset === 'codex') && cwd && id) workspace.forkSession(preset, cwd, id, rowName(row))
      break
    }
    case 'context':
      if (cwd) ui.contextSources = { cwd, terminalId: row.pane.terminalId ?? null }
      break
  }
}

function showGroupMenu(group: RailGroup, at: DOMRect, trigger: HTMLElement | null): void {
  ++menuSeq
  ctxMenu.value = {
    at,
    trigger,
    label: t('workspace.tabActions.label', { name: group.title }),
    entries: groupMenu({ folded: group.folded }, t),
    pick: (id) => pickGroup(id, group),
  }
}

function pickGroup(id: string, group: RailGroup): void {
  if (paneActions.run(id, { name: group.title }, { rename: () => startRename(group.tabKey), close: () => closeGroup(group) })) return
  switch (id) {
    case 'open':
      activateGroup(group)
      break
    case 'fold':
    case 'unfold':
      workspace.setFolded(group.tabKey, id === 'fold')
      break
    case 'ungroup': {
      const n = tabLeaves(group.tabKey).length
      workspace.ungroup(group.tabKey)
      flash(t('workspace.paneDrop.ungrouped', { tab: group.title, n }))
      break
    }
  }
}

function onGroupMenu(group: RailGroup, e: MouseEvent): void {
  if (echo()) return
  const el = (e.currentTarget as HTMLElement).querySelector<HTMLElement>('[data-side-group]')
  showGroupMenu(group, cursorAt(e), el)
}

const groupOf = (cluster: RailCluster, el: HTMLElement): RailGroup | undefined =>
  cluster.checkouts.flatMap((k) => k.groups).find((g) => g.key === el.dataset.groupKey)

function showEmptyMenu(e: MouseEvent): void {
  if (props.only || (e.target as Element).closest('[data-group], [data-rail-open-project], [data-rail-filter]')) return
  e.preventDefault()
  if (echo()) return
  ++menuSeq
  const entries = emptyMenu({ open: openable, any: clusters.value.length > 0, autoCollapse: autoCollapse.value }, t)
  if (!entries.length) return
  ctxMenu.value = {
    at: cursorAt(e),
    trigger: null,
    label: t('workspace.rail.menu.empty'),
    entries,
    pick: (id) => {
      if (id === 'open-project') void pickProjectFolder()
      else if (id === 'collapse-others') collapseOthers()
      else if (id === 'auto-collapse') setAutoCollapse(!autoCollapse.value)
      else {
        collapsed.value = id === 'collapse-all' ? new Set([...collapsed.value, ...clusters.value.map((c) => c.key)]) : new Set()
        soloOpen.value = id === 'collapse-all' ? new Set() : new Set(clusters.value.filter(isSolo).map((c) => c.key))
      }
    },
  }
}

function onHeadMenu(c: RailCluster, e: MouseEvent): void {
  if (echo()) return
  const head = (e.currentTarget as HTMLElement).querySelector<HTMLElement>('[data-side-head]')
  void showProjectMenu(c, undefined, cursorAt(e), head)
}

function onCheckoutMenu(c: RailCluster, k: RailCheckout, e: MouseEvent): void {
  if (echo()) return
  void showProjectMenu(c, k, cursorAt(e), e.currentTarget as HTMLElement)
}

function onRowMenu(row: RailRow, e: MouseEvent): void {
  if (echo()) return
  const el = (e.currentTarget as HTMLElement).querySelector<HTMLElement>('[data-side-row]')
  showRowMenu(row, cursorAt(e), el)
}

/** Keyboard: menu under the focused header / checkout line / row. */
function openMenuFromKey(el: HTMLElement): void {
  const cluster = shown.value.find((c) => c.key === el.closest<HTMLElement>('[data-group]')?.dataset.group)
  if (!cluster) return
  const r = el.getBoundingClientRect()
  const at = new DOMRect(r.left + 24, r.bottom, 0, 0)
  keyMenuAt = performance.now()
  if (el.hasAttribute('data-side-head')) void showProjectMenu(cluster, undefined, at, el)
  else if (el.hasAttribute('data-side-group')) {
    const g = groupOf(cluster, el)
    if (g) showGroupMenu(g, at, el)
  } else if (el.hasAttribute('data-side-checkout')) {
    const k = cluster.checkouts.find((x) => x.key === el.dataset.checkoutKey)
    if (k) void showProjectMenu(cluster, k, at, el)
  } else {
    const row = cluster.checkouts.flatMap((k) => k.rows).find((x) => x.key === el.dataset.rowKey)
    if (row) showRowMenu(row, at, el)
  }
}

// Roving focus over headers, checkout lines and rows, in screen order; Alt+↑/↓ on a header reorders projects.
function onKey(e: KeyboardEvent): void {
  const el = document.activeElement as HTMLElement | null
  if (e.key === 'Escape' && selection.value.keys.length && !ctxMenu.value && !e.defaultPrevented) {
    e.preventDefault()
    e.stopPropagation()
    clearSelection()
    announceSelection()
    return
  }
  if (!el?.matches('[data-side-item]')) return
  if (isMenuKey(e)) {
    e.preventDefault()
    e.stopPropagation()
    openMenuFromKey(el)
    return
  }
  const isHeader = el.hasAttribute('data-side-head')
  if (isHeader && e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
    e.preventDefault()
    void moveBy(el, e.key === 'ArrowUp' ? -1 : 1)
    return
  }
  if (e.altKey || e.ctrlKey || e.metaKey) return
  if (e.key === 'F2' && !e.shiftKey && el.dataset.tabKey) {
    e.preventDefault()
    e.stopPropagation()
    startRename(el.dataset.tabKey)
    return
  }
  const items = [...((e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[data-side-item]'))].filter((n) => n.offsetParent && !n.closest('[inert]'))
  const at = items.indexOf(el)
  const cluster = shown.value.find((c) => c.key === el.closest<HTMLElement>('[data-group]')?.dataset.group)
  const group = cluster && el.hasAttribute('data-side-group') ? groupOf(cluster, el) : undefined
  const section = el.closest('[data-group]')
  const memberOf = el.closest<HTMLElement>('[data-rail-member]')?.dataset.railMember
  const after = items[at + 1]
  let next: HTMLElement | undefined
  if (e.key === 'ArrowDown') next = items[(at + 1) % items.length]
  else if (e.key === 'ArrowUp') next = items[(at - 1 + items.length) % items.length]
  else if (e.key === 'Home') next = items[0]
  else if (e.key === 'End') next = items.at(-1)
  else if (e.key === 'ArrowLeft' && cluster) {
    if (isHeader) toggle(cluster, false)
    else if (group && !group.folded) workspace.setFolded(group.tabKey, true)
    else if (memberOf) next = section?.querySelector<HTMLElement>(`[data-side-group][data-tab-key="${CSS.escape(memberOf)}"]`) ?? undefined
    else next = section?.querySelector<HTMLElement>('[data-side-head]') ?? undefined
  } else if (e.key === 'ArrowRight' && cluster && isHeader) {
    if (isShut(cluster)) toggle(cluster, true)
    else if (after?.closest('[data-group]') === section) next = after
  } else if (e.key === 'ArrowRight' && group) {
    if (group.folded) workspace.setFolded(group.tabKey, false)
    else if (after?.closest<HTMLElement>('[data-rail-member]')?.dataset.railMember === group.tabKey) next = after
  } else return
  e.preventDefault()
  if (e.shiftKey && (e.key === 'ArrowDown' || e.key === 'ArrowUp') && el.dataset.rowKey) {
    const wraps = e.key === 'ArrowDown' ? at + 1 >= items.length : at <= 0
    if (wraps) return
    if (next?.dataset.rowKey) {
      selection.value = extendSelect(selection.value, el.dataset.rowKey, next.dataset.rowKey, visibleRowKeys())
      announceSelection()
    }
  }
  next?.focus()
}

/** `dir` null: the Home cluster, whose new tabs start in the default folder. */
const newMenu = ref<{ anchor: DOMRect; cluster: RailCluster; dir: string | null; trigger: HTMLElement } | null>(null)
const projectMenu = ref<{ anchor: DOMRect; cluster: RailCluster; dir: string; trigger: HTMLElement } | null>(null)

function openNew(shownCluster: RailCluster, e: MouseEvent): void {
  const c = fullOf(shownCluster)
  const trigger = e.currentTarget as HTMLElement
  const dir = headDir(c)
  newMenu.value = newMenu.value?.cluster.key === c.key || (!dir && c.key !== 'home') ? null : { anchor: trigger.getBoundingClientRect(), cluster: c, dir, trigger }
}

function openProject(shownCluster: RailCluster, e: MouseEvent): void {
  const c = fullOf(shownCluster)
  const trigger = e.currentTarget as HTMLElement
  const dir = headDir(c)
  projectMenu.value = projectMenu.value?.cluster.key === c.key || !dir ? null : { anchor: trigger.getBoundingClientRect(), cluster: c, dir, trigger }
}

function pickNew(choice: SplitChoice): void {
  if (!newMenu.value) return
  const dir = newMenu.value.dir ?? undefined
  if (choice === 'browser') workspace.openBrowser('', { cwd: dir })
  else if (choice !== 'project') workspace.launch(choice, dir)
}
</script>

<template>
  <nav
    ref="navEl"
    class="flex h-full w-full flex-col gap-1.5 p-1.5"
    :class="flat ? '' : 'ccm-panel rounded-card'"
    :aria-label="t('workspace.rail.title')"
    data-rail
    @keydown="onKey"
    @focusin="onFocusIn"
    @pointerdown="onPointerDown"
    @click.capture="onRowClickCapture"
    @contextmenu="showEmptyMenu"
  >
    <div v-if="!only && (openable || clusters.length > 0)" class="flex shrink-0 items-center gap-1">
    <div v-if="clusters.length > 0" class="relative min-w-0 flex-1" data-rail-filter>
      <Search :size="13" class="pointer-events-none absolute top-1/2 left-2 -translate-y-1/2 text-ink-faint" aria-hidden="true" />
      <input
        ref="filterEl"
        v-model="query"
        type="text"
        class="ccm-field w-full min-w-0 pr-7 pl-7"
        :placeholder="t('railV79.filter')"
        :aria-label="t('railV79.filterLabel')"
        spellcheck="false"
        autocomplete="off"
        data-rail-filter-input
        @keydown="onFilterKey"
      />
      <button
        v-if="query"
        type="button"
        class="absolute top-1/2 right-1 inline-flex size-5 -translate-y-1/2 cursor-pointer items-center justify-center rounded-[5px] text-ink-faint hover:bg-fill-strong hover:text-ink"
        :title="t('railV79.filterClear')"
        :aria-label="t('railV79.filterClear')"
        data-rail-filter-clear
        @click="clearFilter"
      >
        <X :size="12" aria-hidden="true" />
      </button>
    </div>
    <button
      v-if="openable"
      type="button"
      class="ccm-btn-plain inline-flex size-8 shrink-0 items-center justify-center rounded-inner text-ink-muted disabled:text-ink-faint"
      :title="t('workspace.rail.openProject')"
      :aria-label="t('workspace.rail.openProject')"
      :disabled="picking"
      data-rail-open-project
      @click="pickProjectFolder"
    >
      <LoaderCircle v-if="picking" :size="14" class="ccm-spin" aria-hidden="true" />
      <Plus v-else :size="15" aria-hidden="true" />
    </button>
    <button
      v-if="clusters.length > 1"
      type="button"
      class="ccm-btn-plain inline-flex size-8 shrink-0 items-center justify-center rounded-inner"
      :class="autoCollapse ? 'text-accent-ink' : 'text-ink-muted'"
      :title="t('railCollapse.othersHint')"
      :aria-label="t('railCollapse.others')"
      data-rail-collapse-others
      @click="collapseOthers"
    >
      <ChevronsDownUp :size="14" aria-hidden="true" />
    </button>
    </div>
    <div ref="list" class="ccm-scroll min-h-0 flex-1 overflow-y-auto">
    <TransitionGroup
      tag="div"
      name="ccm-list"
      class="relative flex flex-col gap-0.5"
      :role="clusters.length ? 'tree' : undefined"
      :aria-label="clusters.length ? t('workspace.railTree.label') : undefined"
      :aria-multiselectable="clusters.length ? 'true' : undefined"
      :aria-description="clusters.length ? selectHint : undefined"
      @before-leave="pinLeaving"
      @leave="onClusterLeave"
    >
      <template v-for="item in listItems" :key="item.key">
        <RailClusterView
          v-if="item.kind === 'cluster'"
          :key="item.key"
          :cluster="item.cluster"
          :index="item.index"
          :collapsed="!filtering && isShut(item.cluster)"
          :narrow="narrow"
          :new-open="newMenu?.cluster.key === item.cluster.key"
          :menu-open="projectMenu?.cluster.key === item.cluster.key"
          :renaming="renaming"
          @toggle="(open) => toggle(item.cluster, open)"
          @focus="(key) => workspace.activate(key)"
          @close="closeRow"
          @activate-group="activateGroup"
          @fold="(g, folded) => workspace.setFolded(g.tabKey, folded)"
          @close-group="closeGroup"
          @rename="startRename"
          @renamed="onRenamed"
          @context-group="onGroupMenu"
          @new="(e) => openNew(item.cluster, e)"
          @menu="(e) => openProject(item.cluster, e)"
          @forget="forget(item.cluster)"
          @checkout="openCheckout"
          @context-head="(e) => onHeadMenu(item.cluster, e)"
          @context-checkout="(k, e) => onCheckoutMenu(item.cluster, k, e)"
          @context-row="onRowMenu"
        />
        <p v-else-if="item.kind === 'label'" :key="item.key" class="ccm-label px-2 pt-2.5 pb-1 text-2xs font-medium text-ink-faint first:pt-1" role="presentation" data-rail-label>{{ item.text }}</p>
        <button
          v-else
          :key="item.key"
          type="button"
          data-side-item
          data-rail-more
          role="treeitem"
          aria-level="1"
          :aria-expanded="othersOpen"
          tabindex="-1"
          class="flex h-7 w-full min-w-0 cursor-pointer items-center gap-1.5 rounded-inner pl-1 text-left text-xs text-ink-faint hover:bg-fill hover:text-ink"
          @click="toggleOthers"
        >
          <Minus v-if="othersOpen" :size="12" class="shrink-0" aria-hidden="true" />
          <Plus v-else :size="12" class="shrink-0" aria-hidden="true" />
          <span class="min-w-0 truncate">{{ t(othersOpen ? 'railV79.othersHide' : 'railV79.others', { n: item.n }, item.n) }}</span>
        </button>
      </template>
    </TransitionGroup>
    </div>
    <p v-if="filtering && !shown.length" class="shrink-0 px-2 py-1 text-2xs text-ink-muted" role="status" data-rail-filter-empty>{{ t('railV79.noMatch', { q: query.trim() }) }}</p>
    <div v-if="selection.keys.length" class="flex shrink-0 items-center gap-1 rounded-inner bg-accent-soft px-1.5 py-0.5 text-2xs text-ink" :title="selectHint" data-rail-selection>
      <span class="min-w-0 flex-1 truncate font-medium">{{ t('railSelect.count', { n: selection.keys.length }, selection.keys.length) }}</span>
      <button
        type="button"
        class="inline-flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-[5px] text-ink-muted hover:bg-fill-strong hover:text-ink"
        :title="`${t('railSelect.clear')} (Esc)`"
        :aria-label="t('railSelect.clear')"
        data-rail-selection-clear
        @click="clearSelection"
      >
        <X :size="12" aria-hidden="true" />
      </button>
    </div>
    <p v-if="status" class="shrink-0 truncate px-1 text-2xs text-ink-muted" aria-hidden="true" data-rail-status>{{ status }}</p>
    <span class="sr-only" aria-live="polite">{{ announce }}</span>
    <ContextMenu
      v-if="ctxMenu"
      :at="ctxMenu.at"
      :entries="ctxMenu.entries"
      :label="ctxMenu.label"
      :trigger="ctxMenu.trigger"
      @pick="ctxMenu.pick"
      @close="ctxMenu = null"
    />

    <Teleport to="body">
      <Transition name="ccm-menu" @before-leave="retireOverlay">
        <SplitMenu
          v-if="newMenu"
          :anchor="newMenu.anchor"
          :current="null"
          :trigger="newMenu.trigger"
          :title="t('workspace.rail.newIn', { name: nameOf(newMenu.cluster) })"
          @pick="pickNew"
          @close="newMenu = null"
        />
      </Transition>
      <Transition name="ccm-menu" @before-leave="retireOverlay">
        <ProjectMenu
          v-if="projectMenu"
          :anchor="projectMenu.anchor"
          :root="projectMenu.dir"
          :name="nameOf(projectMenu.cluster)"
          :trigger="projectMenu.trigger"
          closable
          @scripts="emit('scripts', projectMenu!.dir)"
          @run="emit('run', projectMenu!.dir)"
          @save="emit('saveLayout', projectMenu!.dir, nameOf(projectMenu!.cluster))"
          @manage="emit('manageLayouts', projectMenu!.dir, nameOf(projectMenu!.cluster))"
          @open="(l) => emit('openLayout', l)"
          @close-project="emit('closeProject', projectMenu!.cluster)"
          @close="projectMenu = null"
        />
      </Transition>
    </Teleport>
  </nav>
</template>
