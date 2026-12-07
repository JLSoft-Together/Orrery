import { ref, watch, type ComputedRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import { isMac } from '../../../../core/lib/platform'
import { hasPreview } from '../../../../core/lib/preview'
import { useUiStore } from '../../../../core/stores/ui'
import { useTipsStore, type TipAction } from '@features/update'
import { useSwitchAccount } from '@features/accounts'
import { usePromptsStore } from '../../../agent-tools/stores/prompts'
import { useNavigationStore } from '../../../files/stores/navigation'
import { editorKeepsKey, inEditor } from '../../../files/lib/fileEditor'
import { isTyping } from '../../../shortcuts/lib/shortcuts'
import { toggleTermSearch } from '../../../termSearch/registry'
import { groupsOf, type SplitDir } from '../../lib/splitLayout'
import { DROP_TERM_KEYS, workspaceAction } from '../../lib/workspaceKeys'
import { useWorkspaceStore, type Tab } from '../../stores/workspace'
import { usePaneOverview } from '../usePaneOverview'

export interface WorkspaceKeysDeps {
  visible: () => boolean
  isNext: ComputedRef<boolean>
  stageOn: ComputedRef<boolean>
  stageShown: ComputedRef<string[]>
  multiPane: ComputedRef<boolean>
  visibleTabKeys: ComputedRef<string[]>
  visibleTabs: ComputedRef<Tab[]>
  focusOn: Ref<boolean>
  toggleFocusMode: () => void
  quickOpen: Ref<boolean>
  openQuick: () => Promise<void>
  showExplorer: () => Promise<void>
  showSearch: () => Promise<void>
  openMenu: () => Promise<void>
  splitActive: (dir?: SplitDir) => void
  closePanes: (keys: string[]) => void
  moveActiveTab: (step: 1 | -1) => void
  toggleZoom: () => void
  reopenLast: () => Promise<unknown>
  notesRoot: Ref<string | null | undefined>
  activeProject: ComputedRef<string | null>
  toggleDropTerm: () => void
  projectStep: Ref<{ n: number; back: boolean }>
  addGroupNow: () => void
  detachTab: (key: string | null) => void
  announce: (text: string) => void
}

const KEY_TIP: Partial<Record<string, TipAction>> = { newTab: 'newTab', split: 'split', closePane: 'closePane', attention: 'attention', cycleTab: 'tab', mru: 'tab', tab: 'tab', focus: 'focus' }

export function stageNeighbour(shown: readonly string[], active: string | null, dir: string): string | null {
  if (shown.length < 2 || !active) return null
  const at = shown.indexOf(active)
  if (at < 0) return null
  if (dir === 'left') return at > 0 ? shown[at - 1]! : null
  if (dir === 'right') return at < shown.length - 1 ? shown[at + 1]! : null
  return null
}

export function useWorkspaceKeys(o: WorkspaceKeysDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const ui = useUiStore()
  const tips = useTipsStore()
  const prompts = usePromptsStore()
  const nav = useNavigationStore()
  const accountSwitch = useSwitchAccount()

  const overviewCols = ref(3)
  const overview = usePaneOverview(() => o.visibleTabKeys.value, () => overviewCols.value)
  watch(
    () => o.visible(),
    (v) => !v && overview.close(),
  )

  function overviewCommit(): void {
    overview.commit()
  }

  function onGlobalKeyUp(e: KeyboardEvent): void {
    if (overview.isOpen.value && (e.key === 'Control' || e.key === 'Alt' || e.key === 'Meta')) overview.commit()
  }

  function onGlobalKey(e: KeyboardEvent): void {
    if (overview.onKey(e)) return
    if (!o.visible() || e.defaultPrevented) return
    // Alt+↑/↓ on a rail project header reorders projects (WorkspaceSidebar), not pane focus.
    if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown') && (e.target as Element | null)?.closest?.('[data-side-head]')) return
    if (inEditor(e.target) && editorKeepsKey(e, isMac)) return
    const action = workspaceAction(e, isMac, o.multiPane.value || (o.stageOn.value && o.stageShown.value.length > 1), !!workspace.activeTab && groupsOf(workspace.activeTab.root).length > 1, o.isNext.value)
    if (!action || action.t === 'attention' || action.t === 'asked' || action.t === 'shareMode') return
    // The drop-down terminal floats over the active pane: chords aimed at that pane stay with the shell.
    if (!DROP_TERM_KEYS.has(action.t) && (e.target as Element | null)?.closest?.('[data-drop-term]')) return
    // ⌃- is readline undo in a macOS terminal.
    if ((action.t === 'navBack' || action.t === 'navForward') && isMac && (e.target as Element | null)?.closest?.('.xterm')) return
    if (action.t === 'reopen' && !isMac && (inEditor(e.target) || (isTyping(e.target) && !(e.target as Element).closest?.('.xterm')))) return
    e.preventDefault()
    e.stopPropagation()
    const tip = KEY_TIP[action.t]
    if (tip) tips.key(tip)
    switch (action.t) {
      case 'newTab':
        void o.openMenu()
        break
      case 'split':
        o.splitActive(action.dir)
        break
      case 'closePane':
        if (workspace.activeKey) o.closePanes([workspace.activeKey])
        break
      case 'cycleTab':
        workspace.cycleTab(action.step, o.visibleTabKeys.value)
        break
      case 'mru':
        overview.open(action.step)
        break
      case 'tab': {
        const tab = o.visibleTabs.value[action.index]
        if (tab) workspace.activateTab(tab.key)
        break
      }
      case 'focus':
        if (o.stageOn.value) {
          const next = stageNeighbour(o.stageShown.value, workspace.activeKey, action.dir)
          if (next) workspace.activate(next)
        } else workspace.moveFocus(action.dir)
        break
      case 'swap':
        if (!o.stageOn.value) withViewTransition(() => workspace.swapWith(action.dir))
        break
      case 'quickOpen':
        if (o.quickOpen.value) o.quickOpen.value = false
        else if (hasPreview) void o.openQuick()
        break
      case 'explorer':
        if (!o.isNext.value) void o.showExplorer()
        break
      case 'termSearch':
        toggleTermSearch()
        break
      case 'search':
        void o.showSearch()
        break
      case 'focusMode':
        o.announce(t(o.focusOn.value ? 'tabsV93.focusOff' : 'tabsV93.focusOn'))
        o.toggleFocusMode()
        break
      case 'moveTab':
        o.moveActiveTab(action.step)
        break
      case 'zoom':
        if (!o.stageOn.value) o.toggleZoom()
        break
      case 'reopen':
        void o.reopenLast()
        break
      case 'prompts':
        prompts.open = !prompts.open
        break
      case 'recent':
      case 'bookmarks':
        nav.picker = nav.picker ? null : action.t
        break
      case 'navBack':
      case 'navForward':
        nav.step(action.t === 'navBack' ? -1 : 1)
        break
      case 'notes':
        o.notesRoot.value = o.notesRoot.value === undefined ? o.activeProject.value : undefined
        break
      case 'dropTerm':
        o.toggleDropTerm()
        break
      case 'projects':
        if (ui.projectSwitcher) o.projectStep.value = { n: o.projectStep.value.n + 1, back: action.back }
        else ui.projectSwitcher = true
        break
      case 'groupFocus':
        workspace.focusGroup(action.dir)
        break
      case 'groupMove':
        withViewTransition(() => workspace.shiftGroup(action.dir))
        break
      case 'addGroup':
        o.addGroupNow()
        break
      case 'accountNext':
        if (workspace.activeKey) accountSwitch.next(workspace.activeKey)
        break
      case 'detachTab':
        o.detachTab(workspace.activeKey)
        break
    }
  }

  return { overview, overviewCols, overviewCommit, onGlobalKey, onGlobalKeyUp }
}
