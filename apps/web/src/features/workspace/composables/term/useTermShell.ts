import { computed, onBeforeUnmount, ref, type ComputedRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { shortPath } from '../../../../core/lib/format'
import { isMac } from '../../../../core/lib/platform'
import { useSettingsStore } from '../../../../core/stores/settings'
import { useChecksStore } from '../../../files/stores/checks'
import { useShellDone } from '../../../shellDone/useShellDone'
import { addCmdHistory, hasCmdHistory, loadCmdHistory, pickMode, removeCmdHistory, type CmdEntry } from '../../lib/cmdHistory'
import { stripVisible } from '../../lib/freqCommands'
import { bufferLines, parseTerminalProblems } from '../../lib/terminalProblems'
import { useFreqCommands } from '../useFreqCommands'
import { useShellMarks, type FinishedCommand } from '../useShellMarks'
import { useTermBookmarks } from '../useTermBookmarks'
import type { TermHandles, TermPaneProps } from './types'

export interface TermShellInputs {
  cwd: ComputedRef<string | undefined>
  isShell: ComputedRef<boolean>
  chatOn: () => boolean
  claimInput: () => void
  commandDone: (id: number) => void
}

export function useTermShell(props: TermPaneProps, h: TermHandles, o: TermShellInputs) {
  const { t } = useI18n()
  const settings = useSettingsStore()
  const paneTitle = (): string => props.pane.title || shortPath(o.cwd.value ?? '') || t('workspace.preset.shell')

  const checks = useChecksStore()
  const scanNotice = ref<string | null>(null)
  let scanTimer: ReturnType<typeof setTimeout> | null = null
  /** One-off read of the scrollback on click (no monitoring); results feed FilePane problems as source `terminal`. */
  function scanErrors(): void {
    if (!h.term) return
    const scan = parseTerminalProblems(bufferLines(h.term.buffer.active), o.cwd.value ?? null)
    checks.setTerminal(props.pane.key, t('workspace.termScan.source', { name: paneTitle() }), scan.errors)
    const n = scan.errors.length
    showNotice(n ? t('workspace.termScan.found', { n, files: t('workspace.termScan.files', { n: scan.files }, scan.files) }, n) : t('workspace.termScan.none'))
  }
  function showNotice(text: string): void {
    scanNotice.value = text
    if (scanTimer) clearTimeout(scanTimer)
    scanTimer = setTimeout(() => (scanNotice.value = null), 4000)
  }
  onBeforeUnmount(() => scanTimer && clearTimeout(scanTimer))

  const marks = useShellMarks({
    paneKey: () => props.pane.key,
    paneTitle,
    cwd: () => o.cwd.value,
    running: () => props.pane.state === 'running',
    visible: () => props.visible,
    focused: () => props.focused,
    write: (data) => h.conn?.write(data),
    notice: showNotice,
    finished: onCommandFinished,
  })
  const bookmarks = useTermBookmarks({ notice: showNotice, mac: isMac })
  const { active: marksOn, menu: markMenu, entries: markEntries } = marks
  const histProject = computed(() => props.pane.project || o.cwd.value || '')
  const historyOpen = ref(false)
  const historyItems = ref<CmdEntry[]>([])
  const historyLoading = ref(false)
  const canHistory = computed(() => hasCmdHistory() && o.isShell.value && marksOn.value && props.pane.state === 'running' && !!histProject.value)

  function onCommandFinished(done: FinishedCommand): void {
    o.commandDone(done.id)
    if (done.exitCode !== 0 && marksOn.value && done.line >= 0) bookmarks.addError(done.line, done.exitCode)
    if (!done.trusted || !hasCmdHistory() || !histProject.value) return
    void addCmdHistory(histProject.value, { cmd: done.command, code: done.exitCode, ms: done.elapsedMs, at: done.endedAt }).then(freq.refresh)
  }

  const freq = useFreqCommands({ project: () => histProject.value, active: () => settings.freqCommands && canHistory.value && props.visible })
  const freqShown = computed(() => props.visible && settings.freqCommands && canHistory.value && stripVisible(freq.chips.value.length, freq.hiddenCount.value) && !o.chatOn())

  function fillFreq(cmd: string, shift = false): void {
    if (!marks.atPrompt() || props.pane.state !== 'running') return showNotice(t('shellMarks.runAgainBusy'))
    o.claimInput()
    if (pickMode(shift, { cmd, code: 0, ms: 0, at: 0 }, true) === 'run') {
      h.conn?.write(cmd + String.fromCharCode(13))
      h.term?.scrollToBottom()
      h.term?.focus()
      return
    }
    h.term?.paste(h.term.modes.bracketedPasteMode ? cmd : cmd.split(/\s*[\r\n]+\s*/).join(' '))
    h.term?.focus()
  }

  async function openHistory(): Promise<void> {
    if (!canHistory.value) return
    const project = histProject.value
    historyOpen.value = true
    historyLoading.value = true
    const items = await loadCmdHistory(project)
    if (historyOpen.value && project === histProject.value) historyItems.value = items
    historyLoading.value = false
  }

  function closeHistory(): void {
    if (!historyOpen.value) return
    historyOpen.value = false
    h.term?.focus()
  }

  function pickHistory(entry: CmdEntry, shift: boolean): void {
    const mode = pickMode(shift, entry, marks.atPrompt() && props.pane.state === 'running')
    historyOpen.value = false
    o.claimInput()
    if (mode === 'run') {
      h.conn?.write(entry.cmd + String.fromCharCode(13))
      h.term?.scrollToBottom()
    } else h.term?.paste(h.term.modes.bracketedPasteMode ? entry.cmd : entry.cmd.split(/\s*[\r\n]+\s*/).join(" "))
    h.term?.focus()
  }

  function dropHistory(entry: CmdEntry): void {
    historyItems.value = historyItems.value.filter((e) => e !== entry)
    void removeCmdHistory(histProject.value, entry)
  }

  function resetMarks(): void {
    marks.reset()
    bookmarks.clear()
    historyOpen.value = false
  }

  const shellDone = useShellDone({ paneKey: () => props.pane.key, paneTitle, visible: () => props.visible })

  return {
    scanNotice,
    scanErrors,
    showNotice,
    marks,
    bookmarks,
    marksOn,
    markMenu,
    markEntries,
    historyOpen,
    historyItems,
    historyLoading,
    canHistory,
    freq,
    freqShown,
    fillFreq,
    openHistory,
    closeHistory,
    pickHistory,
    dropHistory,
    resetMarks,
    shellDone,
  }
}
