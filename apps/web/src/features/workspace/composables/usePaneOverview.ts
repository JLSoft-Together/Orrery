import { computed, ref, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { shown } from '../../../core/lib/shareMode'
import { folderName, projectOf } from '../../rail/lib/sidebarRows'
import { isTerm, presetOf, useWorkspaceStore, workCwd, type Pane } from '../stores/workspace'
import { leaves } from '../lib/splitLayout'
import { snapshotOf } from '../lib/paneSnapshots'
import {
  OVERVIEW_LINES,
  matchCards,
  moveGrid,
  nextQuery,
  overviewState,
  settle,
  sortCards,
  startIndex,
  stepMatch,
  tailLines,
  type GridDir,
  type OverviewState,
} from '../lib/paneOverview'
import { usePaneInfo } from './usePaneInfo'

export interface OverviewCard {
  key: string
  tabKey: string
  pane: Pane
  project: string
  title: string
  kind: string
  state: OverviewState
  lines: string[]
  view: boolean
}

const ARROWS: Record<string, GridDir> = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down' }

export function usePaneOverview(tabKeys: () => readonly string[], columns: () => number) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const info = usePaneInfo()
  const cards = shallowRef<OverviewCard[]>([])
  const index = ref(0)
  const query = ref('')
  const isOpen = ref(false)
  const matches = computed(() => matchCards(cards.value, query.value))

  function build(): OverviewCard[] {
    const out: OverviewCard[] = []
    for (const key of tabKeys()) {
      const tab = workspace.tabs.find((x) => x.key === key)
      if (!tab) continue
      for (const paneKey of leaves(tab.root)) {
        const pane = workspace.panes.find((p) => p.key === paneKey)
        if (!pane) continue
        const term = isTerm(pane)
        const project = folderName(projectOf(tab.project ?? workCwd(pane)) ?? '')
        const kind = term ? t(`workspace.preset.${presetOf(pane)}`) : t(`paneOverview.kind.${pane.kind ?? 'browser'}`)
        const title = term ? (project ? `${project} ${kind}` : info.titleOf(pane)) : info.titleOf(pane)
        const lines = term ? tailLines(snapshotOf(pane.key, OVERVIEW_LINES * 4)).map((l) => shown(l)) : [info.viewDetail(pane) ?? info.viewLabel(pane)]
        out.push({ key: pane.key, tabKey: key, pane, project, title, kind, state: overviewState(info.railStateOf(pane) ?? 'idle'), lines, view: !term })
      }
    }
    return sortCards(out)
  }

  function open(step: 1 | -1): void {
    const list = build()
    if (list.length < 2) return
    const recent = workspace.recentTabs(tabKeys())
    const previous = recent.length > 1 ? workspace.tabs.find((x) => x.key === recent[step > 0 ? 1 : recent.length - 1])?.focus : undefined
    cards.value = list
    query.value = ''
    index.value = startIndex(
      list.map((c) => c.key),
      workspace.activeKey,
      previous ?? null,
      step,
    )
    isOpen.value = true
  }

  function close(): void {
    isOpen.value = false
    cards.value = []
    query.value = ''
  }

  function commit(at = index.value): void {
    const target = isOpen.value ? cards.value[at] : undefined
    close()
    if (target && target.key !== workspace.activeKey) workspace.activate(target.key)
  }

  function move(step: 1 | -1): void {
    index.value = stepMatch(matches.value, index.value, step)
  }

  function select(at: number): void {
    if (cards.value[at]) index.value = at
  }

  function onKey(e: KeyboardEvent): boolean {
    if (!isOpen.value) return false
    e.preventDefault()
    e.stopPropagation()
    if (e.repeat && e.key !== 'Tab' && !ARROWS[e.key] && e.key !== 'Backspace') return true
    if (e.key === 'Escape') close()
    else if (e.key === 'Enter') commit()
    else if (e.key === 'Tab') move(e.shiftKey ? -1 : 1)
    else if (ARROWS[e.key]) index.value = moveGrid(matches.value, index.value, ARROWS[e.key]!, columns())
    else {
      const next = nextQuery(query.value, e)
      if (next !== null && next !== query.value) {
        query.value = next
        index.value = settle(matches.value, index.value)
      }
    }
    return true
  }

  return { isOpen, cards, index, query, matches, open, close, commit, move, select, onKey }
}
