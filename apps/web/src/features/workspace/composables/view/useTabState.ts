import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { TerminalStatus } from '@ccm/shared'
import { shown } from '../../../../core/lib/shareMode'
import { dirKey } from '../../../../core/stores/favorites'
import { isMac } from '../../../../core/lib/platform'
import { keyCombo } from '../../../shortcuts/lib/shortcuts'
import { useTelegramLinks } from '@features/telegram'
import { folderName } from '../../../rail/lib/sidebarRows'
import { monogram, projectTone } from '../../../rail/lib/projectRow'
import { projectTabKeys, spaceIndexes, spaceLabel } from '../../../rail/lib/spaces'
import { useRail } from '../../../rail/composables/useRail'
import { groupKeys } from '../../lib/tabGroups'
import { tabExtras, tabSignal, tabSignalLines, type TabExtra, type TabSignalInput, type TabSignalKind } from '../../lib/tabSignals'
import { leaves } from '../../lib/splitLayout'
import { isTerm, presetOf, primaryPaneKey, tabProject, useWorkspaceStore, workCwd, type Pane, type Tab } from '../../stores/workspace'
import type { usePaneInfo } from '../usePaneInfo'

export interface TabStateDeps {
  info: ReturnType<typeof usePaneInfo>
  paneOf: (key: string) => Pane | undefined
  tabZoom: (tab: Tab | null | undefined) => string | null
}

interface TabState {
  status: TerminalStatus
  subagents: number
}

// The tab shows whoever needs the user most: a waiting agent beats a working one.
const RANK: Record<string, number> = { waiting: 4, error: 3, working: 2, idle: 1 }

export function useTabState(o: TabStateDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const rail = useRail()
  const { info, paneOf, tabZoom } = o
  const { describe, viewDetail } = info

  const tabGroupOf = computed(
    () =>
      new Map(
        workspace.tabs.map((tab) => {
          const project = tabProject(tab, (k) => workspace.panes.find((p) => p.key === k))
          return [tab.key, project ? dirKey(project) : '~'] as const
        }),
      ),
  )
  const groupOf = (key: string): string => tabGroupOf.value.get(key) ?? '~'
  const visibleTabKeys = computed(() => groupKeys(projectTabKeys(rail.clusters.value, workspace.tabs, workspace.activeTab?.key ?? null), groupOf))
  const visibleTabs = computed(() => visibleTabKeys.value.map((k) => workspace.tabs.find((t) => t.key === k)).filter((t): t is Tab => !!t))
  const tabSpaces = computed(() => spaceIndexes(workspace.tabs, (t) => tabProject(t, paneOf)))
  const tabDraggable = (): boolean => visibleTabs.value.length > 1

  function computeTabState(tab: Tab): TabState | null {
    const primary = primaryPaneKey(tab.root, paneOf)
    let best: (TabState & { rank: number }) | null = null
    for (const key of [primary, ...leaves(tab.root).filter((k) => k !== primary)]) {
      const pane = paneOf(key)
      const status = info.statusOf(pane)
      if (!status) continue
      const rank = RANK[status] ?? 0
      if (!best || rank > best.rank) best = { status, subagents: info.subagentsOf(pane), rank }
    }
    return best && { status: best.status, subagents: best.subagents }
  }

  function tabAttention(tab: Tab): Pane['attention'] {
    const kinds = leaves(tab.root).map((k) => paneOf(k)?.attention)
    return kinds.includes('waiting') ? 'waiting' : kinds.includes('done') ? 'done' : undefined
  }

  function tabMark(tab: Tab): Pane['attention'] | 'fail' {
    const a = tabAttention(tab)
    return a === 'done' && tabShellCode(tab) !== undefined ? 'fail' : a
  }

  function tabShellCode(tab: Tab): number | undefined {
    return leaves(tab.root).map((k) => paneOf(k)).find((p) => p?.attention === 'done' && !!p.shellLast && p.shellLast.code !== 0)?.shellLast?.code
  }

  function tabEnded(tab: Tab): boolean {
    return leaves(tab.root).every((k) => {
      const s = paneOf(k)?.state
      return s === 'exited' || s === 'error' || s === 'gone'
    })
  }

  const tabTone = (tab: Tab): number => projectTone(rail.clusterOfTab(tab.key) ?? groupOf(tab.key))
  function tabMono(tab: Tab): string {
    const key = rail.clusterOfTab(tab.key) ?? groupOf(tab.key)
    if (key === 'home' || key === '~') return '~'
    return monogram(rail.clusters.value.find((c) => c.key === key)?.name ?? tabName(tab))
  }
  function tabProjectName(tab: Tab): string {
    const c = rail.clusters.value.find((x) => x.key === (rail.clusterOfTab(tab.key) ?? groupOf(tab.key)))
    return c ? (c.key === 'home' ? t('workspace.side.home') : c.name) : ''
  }
  const tabDirty = (tab: Tab): boolean => leaves(tab.root).some((k) => paneOf(k)?.dirty)
  const tabPrimary = (tab: Tab): Pane | undefined => paneOf(primaryPaneKey(tab.root, paneOf))

  const tabNames = computed(() => new Map(visibleTabs.value.map((tab) => [tab.key, info.tabTitle(tab)] as const)))
  const tabName = (tab: Tab): string => tabNames.value.get(tab.key) ?? info.tabTitle(tab)
  const tabStates = computed(() => new Map(visibleTabs.value.map((tab) => [tab.key, computeTabState(tab)] as const)))
  const tabState = (tab: Tab): TabState | null => tabStates.value.get(tab.key) ?? null
  const tabNews = computed(
    () => new Map(visibleTabs.value.filter((tab) => tab !== workspace.activeTab).map((tab) => [tab.key, info.peerNewsOf(leaves(tab.root).map(paneOf))] as const)),
  )
  const tabNewsOf = (tab: Tab) => tabNews.value.get(tab.key) ?? null
  const tabPeerLines = (tab: Tab): string[] => [...new Set(leaves(tab.root).flatMap((k) => info.peerLines(paneOf(k))))]

  function tabStatusText(tab: Tab): string {
    const s = tabState(tab)
    if (!s) return tabEnded(tab) ? t('workspace.ended') : ''
    const status = t(`status.${s.status}`)
    return s.subagents ? `${status}, ${t('workspace.subagentState.count', { n: s.subagents }, s.subagents)}` : status
  }

  function tabSignalInput(tab: Tab): TabSignalInput {
    const s = tabState(tab)
    return {
      status: s?.status,
      attention: tabAttention(tab),
      shellFailed: tabMark(tab) === 'fail',
      peer: !!tabNewsOf(tab),
      telegram: !!telegramWhere(tab),
      dirty: tabDirty(tab),
      zoom: !!tabZoom(tab),
      ended: !s && tabEnded(tab),
    }
  }
  const tabSigs = computed(() => new Map(visibleTabs.value.map((tab) => [tab.key, tabSig0(tab)] as const)))
  function tabSig0(tab: Tab): { signal: TabSignalKind | null; extras: TabExtra[] } {
    const input = tabSignalInput(tab)
    return { signal: tabSignal(input), extras: tabExtras(input) }
  }
  const tabSig = (tab: Tab): { signal: TabSignalKind | null; extras: TabExtra[] } => tabSigs.value.get(tab.key) ?? { signal: null, extras: [] }

  function tabSignalText(tab: Tab, kind: TabSignalKind | TabExtra): string {
    if (kind === 'waiting') return t('status.waiting')
    if (kind === 'error') return tabMark(tab) === 'fail' ? t('shellDone.tabFail', { code: tabShellCode(tab) }) : t('status.error')
    if (kind === 'working') return t('status.working')
    if (kind === 'done') return t('status.completed')
    if (kind === 'peer') return tabNewsOf(tab)?.label ?? ''
    if (kind === 'telegram') return t('telegram.connect.linkedTo', { where: telegramWhere(tab) })
    if (kind === 'dirty') return t('editor.unsaved')
    if (kind === 'zoom') {
      const n = leaves(tab.root).length - 1
      return t('workspace.zoom.tabGlyph', { n }, n)
    }
    return t('workspace.ended')
  }

  function tabSignalTexts(tab: Tab): string[] {
    const sig = tabSig(tab)
    return tabSignalLines(sig.signal, sig.extras, (k) => tabSignalText(tab, k))
  }

  function tabAria(tab: Tab): string {
    const subs = tabState(tab)?.subagents ?? 0
    const running = subs ? t('workspace.subagentState.count', { n: subs }, subs) : ''
    return [tabName(tab), ...tabSignalTexts(tab), running].filter(Boolean).join(', ')
  }

  function agentPaneOf(tab: Tab): Pane | undefined {
    const agents = leaves(tab.root)
      .map((k) => paneOf(k))
      .filter((p): p is Pane => !!p && isTerm(p) && presetOf(p) !== 'shell')
    return agents.find((p) => p.key === tab.focus) ?? agents[0]
  }

  function tabAgentClass(tab: Tab | undefined | null): string {
    if (!tab) return 'ccm-agent-shell'
    const lead = agentPaneOf(tab) ?? paneOf(tab.focus) ?? paneOf(primaryPaneKey(tab.root, paneOf))
    return lead && isTerm(lead) ? `ccm-agent-${presetOf(lead)}` : 'ccm-agent-shell'
  }

  function parkedIn(tab: Tab): string[] {
    return leaves(tab.root).filter((k) => paneOf(k)?.state === 'parked')
  }

  /** The pane whose topic the ✈ shows: the agent's, else (a tab of shells) the focused terminal, since a project folder can be connected too. */
  function telegramPaneOf(tab: Tab): Pane | undefined {
    const agent = agentPaneOf(tab)
    if (agent) return agent
    const terms = leaves(tab.root)
      .map((k) => paneOf(k))
      .filter((p): p is Pane => !!p && isTerm(p))
    return terms.find((p) => p.key === tab.focus) ?? terms[0]
  }

  const telegramLink = useTelegramLinks()
  const telegramWhere = (tab: Tab): string | null => telegramLink(telegramPaneOf(tab))

  const moveTabKeys = `${keyCombo(['Mod', 'Shift', 'PgUp'], isMac)} / PgDn`

  function tabTip(tab: Tab): string | undefined {
    const hints = [t('workspace.tabStrip.renameHint'), tabDraggable() ? t('workspace.tabStrip.reorderHint', { keys: moveTabKeys }) : ''].filter(Boolean).join(', ')
    const dock = tabDraggable() && tab !== workspace.activeTab ? t('workspace.drag.tabHint') : ''
    const subs = tabState(tab)?.subagents ?? 0
    const running = subs ? t('workspace.subagentState.count', { n: subs }, subs) : ''
    const where = telegramWhere(tab)
    return shown([tabName(tab), ...tabSignalTexts(tab), running, ...tabPeerLines(tab), tabDetail(tab), where ? t('telegram.connect.linkedTo', { where }) : '', hints, dock].filter(Boolean).join('\n')) || undefined
  }

  function tabDetail(tab: Tab): string | undefined {
    const keys = leaves(tab.root)
    const project = tabProject(tab, paneOf)
    const space = project ? spaceLabel(folderName(project), tabSpaces.value.get(tab.key) ?? null) : null
    if (keys.length > 1) return [space, ...keys.map((k) => paneOf(k)).filter((p): p is Pane => !!p).map(describe)].filter(Boolean).join('\n')
    const pane = paneOf(keys[0]!)
    return [space, pane && !isTerm(pane) ? viewDetail(pane) : pane && workCwd(pane)].filter(Boolean).join('\n') || undefined
  }

  return {
    groupOf,
    visibleTabKeys,
    visibleTabs,
    tabDraggable,
    tabAttention,
    tabTone,
    tabMono,
    tabProjectName,
    tabPrimary,
    tabNames,
    tabName,
    tabState,
    tabStatusText,
    tabSig,
    tabAria,
    tabTip,
    agentPaneOf,
    tabAgentClass,
    parkedIn,
    telegramPaneOf,
  }
}

export type TabStateApi = ReturnType<typeof useTabState>
