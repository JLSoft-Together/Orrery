import { computed, inject, type ComputedRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Blocks, Columns2, GitBranch, GitCompareArrows, Globe, History as HistoryIcon, ListOrdered, Mail, MessageSquareText, Paperclip, Play, RotateCw, ScanSearch, Smartphone, SquareTerminal, TriangleAlert } from 'lucide-vue-next'
import { devUrlLabel } from '@features/resources'
import { usePromptsMenu } from '@features/prompts'
import { usePaneAccount } from '@features/accounts'
import type { MenuEntry } from '../../../../core/lib/menu'
import { isMac } from '../../../../core/lib/platform'
import type { LinkOpenOptions, LinkTarget } from '../../../files/lib/fileLinks'
import { PANE_LAYOUT_MENU } from '../../lib/layoutPaneMenu'
import { menuKeys } from '../../lib/paneHeadActions'
import { hasScripts } from '../../lib/projects'
import type { TermHead } from './useTermHead'
import type { TermPaneProps } from './types'

export interface TermMoreInputs {
  head: TermHead
  isShell: ComputedRef<boolean>
  cwd: ComputedRef<string | undefined>
  headWidth: Ref<number | null>
  devUrl: ComputedRef<string | undefined>
  marksOn: Ref<boolean>
  canHistory: ComputedRef<boolean>
  bookmarkEntries: ComputedRef<MenuEntry[]>
  pickBookmark: (id: string) => boolean
  queueCount: ComputedRef<number>
  attachLabel: ComputedRef<string>
  chatLabel: ComputedRef<string>
  chatOn: Ref<boolean>
  openHistory: () => Promise<void>
  toggleAttach: () => void
  toggleChat: () => void
  toggleWorktrees: (anchor?: HTMLElement) => void
  toggleSplit: (anchor?: HTMLElement) => void
  openQueue: () => void
  scanErrors: () => void
  openLink: (target: LinkTarget, opts: Partial<LinkOpenOptions>) => void
  scripts: () => void
  restart: () => void
  reconnect: () => void
}

export function useTermMore(props: TermPaneProps, o: TermMoreInputs) {
  const { t } = useI18n()
  const head = o.head
  const layoutMenu = inject(PANE_LAYOUT_MENU, null)
  const reconnectable = computed(() => props.pane.state === 'error' && !!props.pane.sessionId)
  const promptsMenu = usePromptsMenu()
  const paneAccount = usePaneAccount(() => props.pane)
  const moreEntries = computed<MenuEntry[]>(() => {
    const out: MenuEntry[] = []
    const url = o.devUrl.value
    if (url) out.push({ id: 'dev', label: t('workspace.devServer.open', { host: devUrlLabel(url) }), icon: Globe })
    if (head.compactSuggested.value) out.push({ id: 'compact', label: t('workspace.paneHead.compact.label', { pct: head.compactPct.value }), icon: TriangleAlert, hint: t('workspace.compact.hint') })
    if (head.isNext.value && head.peer.value?.other) out.push({ id: 'peer', label: head.peerAria.value, icon: Mail })
    out.push({ separator: true })
    for (const key of menuKeys(head.headCtx.value, o.headWidth.value)) {
      if (key === 'attach') out.push({ id: 'attach', label: o.attachLabel.value, icon: Paperclip })
      else if (key === 'chat') out.push({ id: 'chat', label: o.chatLabel.value, icon: o.chatOn.value ? SquareTerminal : MessageSquareText })
      else if (key === 'turn') out.push({ id: 'turn', label: head.turnLabel.value, icon: GitCompareArrows })
      else if (key === 'tools') out.push({ id: 'tools', label: t('sessionTools.menu'), icon: Blocks })
      else if (key === 'worktree' && o.cwd.value && props.pane.state === 'running')
        out.push({ id: 'worktree', label: head.branch.value ? t('workspace.paneHead.branch', { branch: head.branch.value }) : t('workspace.wt.title'), icon: GitBranch })
      else if (key === 'split') out.push({ id: 'split', label: t('workspace.splitPane'), icon: Columns2 })
      else if (key === 'phone') out.push({ id: 'phone', label: t('workspace.paneHead.phone.label'), icon: Smartphone })
      else if (key === 'prompts') out.push(promptsMenu.entry.value)
    }
    out.push({ separator: true })
    if (hasScripts && o.cwd.value) out.push({ id: 'scripts', label: t('workspace.scripts.open'), icon: Play })
    if (o.isShell.value) {
      out.push({ id: 'scan', label: t('workspace.termScan.button'), icon: ScanSearch, hint: t('workspace.termScan.hint') })
      if (o.marksOn.value) {
        if (o.canHistory.value) out.push({ id: 'history', label: t('termMarks.history'), icon: HistoryIcon, hint: t('termMarks.historyHint', { key: isMac ? '⌃R' : 'Ctrl+R' }) })
        out.push({ separator: true }, ...o.bookmarkEntries.value)
      }
    } else {
      const n = o.queueCount.value
      out.push({ id: 'queue', label: n ? t('workspace.promptQueue.count', { n }, n) : t('workspace.promptQueue.title'), icon: ListOrdered })
    }
    out.push({ id: 'restart', label: t(reconnectable.value ? 'workspace.reconnect' : 'workspace.restart'), icon: RotateCw })
    out.push(...paneAccount.entries.value)
    const layout = layoutMenu?.entries(props.pane.key) ?? []
    if (layout.length) out.push({ separator: true }, ...layout)
    return out
  })

  function pickMore(id: string, anchor?: HTMLElement): void {
    if (promptsMenu.pick(id)) return
    if (paneAccount.pick(id)) return
    if (layoutMenu?.pick(props.pane.key, id)) return
    if (o.pickBookmark(id)) return
    if (id === 'history') return void o.openHistory()
    if (id === 'attach') o.toggleAttach()
    else if (id === 'chat') o.toggleChat()
    else if (id === 'turn') head.openTurn()
    else if (id === 'tools') head.openTools()
    else if (id === 'worktree') o.toggleWorktrees(anchor)
    else if (id === 'split') o.toggleSplit(anchor)
    else if (id === 'phone') void head.panePhone.send()
    else if (id === 'dev') {
      const url = o.devUrl.value
      if (url) o.openLink({ kind: 'url', url }, {})
    } else if (id === 'compact') head.compactFlow.start(props.pane.key)
    else if (id === 'peer') head.info.goToPeer(head.peer.value?.other)
    else if (id === 'scripts') o.scripts()
    else if (id === 'scan') o.scanErrors()
    else if (id === 'queue') o.openQueue()
    else if (id === 'restart') {
      if (reconnectable.value) o.reconnect()
      else o.restart()
    }
  }

  return { moreEntries, pickMore }
}
