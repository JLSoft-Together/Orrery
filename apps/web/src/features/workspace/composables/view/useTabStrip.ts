import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import type { MenuEntry } from '../../../../core/lib/menu'
import { isMac } from '../../../../core/lib/platform'
import { useSettingsStore } from '../../../../core/stores/settings'
import { shortcutText } from '../../../shortcuts/lib/shortcuts'
import { useTipsStore } from '@features/update'
import { isMenuKey } from '../../../rail/lib/railMenu'
import { useRail } from '../../../rail/composables/useRail'
import { useCompact } from '../../../agent-tools/composables/useCompact'
import { moveTargetOf, tabMenu } from '../../lib/tabMenu'
import { fitTabs, groupStarts, withinGroup } from '../../lib/tabGroups'
import { stepSlot, tabMoveIndex } from '../../lib/tabStrip'
import { leaves } from '../../lib/splitLayout'
import { useWorkspaceStore, type Tab } from '../../stores/workspace'
import { usePaneActions } from '../usePaneActions'
import { useTabStripVisuals } from '../../components/view/useTabStripVisuals'
import { useTabFlashRename } from '../../components/view/useTabFlashRename'
import type { TabStateApi } from './useTabState'

export interface TabCtxMenu {
  at: DOMRect
  trigger: HTMLElement | null
  label: string
  entries: MenuEntry[]
  pick: (id: string) => void
}

export interface TabStripDeps {
  tabs: TabStateApi
  visible: () => boolean
  announce: (text: string) => void
  closePanes: (keys: string[]) => void
  focusActivePane: () => void
  tabZoom: (tab: Tab | null | undefined) => string | null
  toggleZoom: (key?: string | null) => void
  unzoomTab: (tab: Tab) => void
  toggleDim: () => void
}

const KEY_MENU_ECHO_MS = 300

export function useTabStrip(o: TabStripDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const settings = useSettingsStore()
  const tips = useTipsStore()
  const rail = useRail()
  const compactFlow = useCompact()
  const paneActions = usePaneActions()
  const { visibleTabs, visibleTabKeys, groupOf, tabNames, tabName, tabState, tabAttention, agentPaneOf, telegramPaneOf, parkedIn, tabStatusText } = o.tabs

  const tabRow = ref<HTMLElement | null>(null)
  const tabStrip = ref<HTMLElement | null>(null)
  const tabWidths = ref(new Map<string, number>())
  const stripAvail = ref(0)
  const measuredNames = new Map<string, string>()
  const plusWrap = ref<HTMLElement | null>(null)
  const tabFit = computed(() => fitTabs({ keys: visibleTabKeys.value, widths: tabWidths.value, active: workspace.activeTab?.key ?? null, avail: stripAvail.value }))
  const shownTabKeys = computed(() => tabFit.value.shown)
  const shownTabs = computed(() => shownTabKeys.value.map((k) => visibleTabs.value.find((t) => t.key === k)).filter((t): t is Tab => !!t))
  const hiddenTabs = computed(() => tabFit.value.hidden.map((k) => visibleTabs.value.find((t) => t.key === k)).filter((t): t is Tab => !!t))
  const groupStartKeys = computed(() => groupStarts(shownTabKeys.value, groupOf))
  const hiddenNeeds = computed(() => hiddenTabs.value.some((tab) => tabAttention(tab) === 'waiting' || tabState(tab)?.status === 'waiting'))

  function measureStrip(): void {
    const row = tabRow.value
    if (!row) return
    const next = new Map(tabWidths.value)
    let changed = false
    tabStrip.value?.querySelectorAll<HTMLElement>('[data-tab-item]').forEach((el) => {
      const key = el.dataset.tabItem
      if (!key) return
      const name = tabNames.value.get(key) ?? ''
      const same = measuredNames.get(key) === name
      measuredNames.set(key, name)
      const w = same ? Math.max(el.offsetWidth, next.get(key) ?? 0) : el.offsetWidth
      if (w && next.get(key) !== w) {
        next.set(key, w)
        changed = true
      }
    })
    if (changed) tabWidths.value = next
    const avail = row.clientWidth - (plusWrap.value?.offsetWidth ?? 32) - 8
    if (avail !== stripAvail.value) stripAvail.value = avail
  }
  const rowObserver = new ResizeObserver(measureStrip)
  onBeforeUnmount(() => rowObserver.disconnect())

  const { tabPill, pillReady, stripFade, onStripWheel, measureFade } = useTabStripVisuals(tabStrip, () => [workspace.activeTab?.key, shownTabKeys.value.join(), o.visible()])

  watch(
    tabRow,
    (el, old) => {
      if (old) rowObserver.unobserve(old)
      if (el) rowObserver.observe(el)
      measureStrip()
    },
    { flush: 'post' },
  )
  watch([shownTabKeys, tabNames, () => o.visible()], measureStrip, { flush: 'post' })

  const tabButton = (key: string): HTMLElement | null => tabStrip.value?.querySelector<HTMLElement>(`[data-tab="${CSS.escape(key)}"]`) ?? null

  const { labelFlash, tabFlash, renaming, renameWidth, startRename, onRenameDone } = useTabFlashRename({
    visibleTabs,
    visibleTabKeys,
    tabNames,
    tabState,
    tabAttention,
    tabButton,
    announce: o.announce,
  })

  const tabCtx = ref<TabCtxMenu | null>(null)
  let keyMenuAt = 0

  const projectMates = (tab: Tab): Tab[] => visibleTabs.value.filter((x) => x.key !== tab.key && rail.sameProject(tab.key, x.key))

  function closeTab(tab: Tab): void {
    if (leaves(tab.root).length === 1) tips.mouse('closePane')
    o.closePanes(leaves(tab.root))
  }

  function onTabClick(tab: Tab): void {
    if (tab !== workspace.activeTab) tips.mouse('tab')
    workspace.activateTab(tab.key)
  }

  function openTabMenu(tab: Tab, at: DOMRect): void {
    const mates = projectMates(tab)
    const entries = tabMenu(
      {
        active: tab === workspace.activeTab,
        panes: leaves(tab.root).length,
        targets: mates.map((x) => ({ key: x.key, name: tabName(x) })),
        others: mates.length,
        compact: compactFlow.stateOf(agentPaneOf(tab)),
        zoomed: !!o.tabZoom(tab),
        zoomKeys: shortcutText('wsZoom', isMac),
        dim: settings.dimInactive,
        parked: parkedIn(tab).length,
        telegram: paneActions.telegramOf(agentPaneOf(tab)),
        telegramOpen: paneActions.telegramOpenOf(telegramPaneOf(tab)),
      },
      t,
    )
    const key = tab.key
    tabCtx.value = { at, trigger: tabButton(key), label: t('workspace.tabActions.label', { name: tabName(tab) }), entries, pick: (id) => pickTabAction(id, key) }
  }

  function onTabContext(tab: Tab, e: MouseEvent): void {
    e.preventDefault()
    if (renaming.value === tab.key || (tabCtx.value && performance.now() - keyMenuAt < KEY_MENU_ECHO_MS)) return
    openTabMenu(tab, new DOMRect(e.clientX, e.clientY, 0, 0))
  }

  function openTabMenuFromKey(tab: Tab): void {
    const r = tabButton(tab.key)?.getBoundingClientRect()
    if (!r) return
    keyMenuAt = performance.now()
    openTabMenu(tab, new DOMRect(r.left + 12, r.bottom, 0, 0))
  }

  function openOverflow(e: MouseEvent): void {
    const trigger = e.currentTarget as HTMLElement
    tabCtx.value = {
      at: trigger.getBoundingClientRect(),
      trigger,
      label: t('tabsV93.moreMenu'),
      entries: hiddenTabs.value.map((tab) => ({ id: tab.key, label: tabName(tab), hint: tabStatusText(tab) || undefined })),
      pick: (id) => workspace.activateTab(id),
    }
  }

  function pickTabAction(id: string, key: string): void {
    const tab = workspace.tabs.find((x) => x.key === key)
    if (!tab) return
    const target = moveTargetOf(id)
    if (target) return mergeTabInto(tab, target)
    const agent = agentPaneOf(tab)
    const shared = paneActions.run(
      id,
      { key: agent?.key, pane: telegramPaneOf(tab), name: tabName(tab) },
      {
        rename: () => startRename(tab),
        close: () => closeTab(tab),
        closeOthers: () => {
          const keys = projectMates(tab).flatMap((x) => leaves(x.root))
          if (keys.length) o.closePanes(keys)
        },
      },
    )
    if (shared) return
    switch (id) {
      case 'wake':
        workspace.wake(parkedIn(tab))
        break
      case 'open':
        workspace.activateTab(tab.key)
        break
      case 'zoom':
        o.toggleZoom(tab.focus)
        break
      case 'unzoom':
        o.unzoomTab(tab)
        break
      case 'dim':
        o.toggleDim()
        break
      case 'ungroup': {
        const name = tabName(tab)
        const n = leaves(tab.root).length
        withViewTransition(() => workspace.ungroup(tab.key))
        o.announce(t('workspace.paneDrop.ungrouped', { tab: name, n }))
        break
      }
    }
  }

  function mergeTabInto(tab: Tab, targetKey: string): void {
    const to = workspace.tabs.find((x) => x.key === targetKey)
    if (!to || to === tab || !rail.sameProject(tab.key, to.key)) return
    const names = { tab: tabName(tab), target: tabName(to) }
    withViewTransition(() => workspace.mergeTab(tab.key, to.focus, 'right'))
    o.announce(t('workspace.paneDrop.merged', names))
    void nextTick(o.focusActivePane)
  }

  function reorderTab(key: string, slot: number): void {
    const own = withinGroup(shownTabKeys.value, groupOf, key, slot)
    const to = tabMoveIndex(
      workspace.tabs.map((x) => x.key),
      own.list,
      key,
      own.slot,
    )
    const tab = workspace.tabs.find((x) => x.key === key)
    if (to === null || !tab) return
    const hadFocus = !!(document.activeElement as HTMLElement | null)?.closest?.('[data-tab]')
    workspace.moveTab(key, to)
    const keys = visibleTabKeys.value
    o.announce(t('workspace.tabStrip.moved', { name: tabName(tab), n: keys.indexOf(key) + 1, total: keys.length }))
    void nextTick(() => {
      const el = tabButton(key)
      if (hadFocus) el?.focus()
      else el?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
    })
  }

  function moveActiveTab(step: 1 | -1): void {
    const tab = workspace.activeTab
    const slot = tab ? stepSlot(shownTabKeys.value, tab.key, step) : null
    if (tab && slot !== null) reorderTab(tab.key, slot)
  }

  function onTabKey(e: KeyboardEvent, tab: Tab, index: number): void {
    if (isMenuKey(e)) {
      e.preventDefault()
      e.stopPropagation()
      openTabMenuFromKey(tab)
      return
    }
    if (e.key === 'F2' && !e.ctrlKey && !e.altKey && !e.metaKey && !e.shiftKey) {
      e.preventDefault()
      startRename(tab)
      return
    }
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return
    e.preventDefault()
    const n = shownTabs.value.length
    const next = shownTabs.value[(index + (e.key === 'ArrowRight' ? 1 : -1) + n) % n]
    if (!next) return
    workspace.activateTab(next.key)
    ;(e.currentTarget as HTMLElement).parentElement?.parentElement?.querySelector<HTMLElement>(`[data-tab="${next.key}"]`)?.focus()
  }

  return {
    tabRow,
    tabStrip,
    plusWrap,
    shownTabKeys,
    shownTabs,
    hiddenTabs,
    groupStartKeys,
    hiddenNeeds,
    tabPill,
    pillReady,
    stripFade,
    onStripWheel,
    measureFade,
    labelFlash,
    tabFlash,
    renaming,
    renameWidth,
    startRename,
    onRenameDone,
    tabCtx,
    closeTab,
    onTabClick,
    onTabContext,
    openTabMenuFromKey,
    openOverflow,
    reorderTab,
    moveActiveTab,
    onTabKey,
  }
}

export type TabStripApi = ReturnType<typeof useTabStrip>
