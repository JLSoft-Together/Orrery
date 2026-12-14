<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Paperclip } from 'lucide-vue-next'
import { Terminal } from '@xterm/xterm'
import { UnicodeGraphemesAddon } from '@xterm/addon-unicode-graphemes'
import { SearchAddon } from '@xterm/addon-search'
import '@xterm/xterm/css/xterm.css'
import type { IDisposable } from '@xterm/xterm'
import { fontEntry, termFontStack } from '../../../core/lib/fonts'
import { isMac } from '../../../core/lib/platform'
import { useSettingsStore } from '../../../core/stores/settings'
import ContextMenu from '../../../core/components/ui/ContextMenu.vue'
import type { LinkOpenOptions, LinkTarget } from '../../files/lib/fileLinks'
import { useUiGenStore } from '../../next/stores/uiGen'
import { useTipsStore } from '@features/update'
import { installReplacementIme } from '../lib/termIme'
import { parseOsc7, parseOsc9 } from '../lib/shellCwd'
import { termScrollback } from '../lib/heavyLoad'
import { useSleepStore } from '../stores/sleep'
import { presetOf, useWorkspaceStore, workCwd, type Pane, type SplitChoice } from '../stores/workspace'
import ChatView from '../../chat/ChatView.vue'
import AttachmentsPanel from '../../agent-tools/components/AttachmentsPanel.vue'
import ContextMeter from '../../agent-tools/components/ContextMeter.vue'
import TurnCard from '../../agent-tools/components/TurnCard.vue'
import TermMenuBar from '../../click-menu/components/TermMenuBar.vue'
import type { TermHandles } from '../composables/term/types'
import { useTermView } from '../composables/term/useTermView'
import { useTermLinks } from '../composables/term/useTermLinks'
import { useTermFind } from '../composables/term/useTermFind'
import { useTermChat } from '../composables/term/useTermChat'
import { useTermClickMenu } from '../composables/term/useTermClickMenu'
import { useTermDevServer } from '../composables/term/useTermDevServer'
import { useTermShell } from '../composables/term/useTermShell'
import { useTermAttach } from '../composables/term/useTermAttach'
import { useTermHead } from '../composables/term/useTermHead'
import { useTermQueue } from '../composables/term/useTermQueue'
import { usePtySession } from '../composables/term/usePtySession'
import { useTermMore } from '../composables/term/useTermMore'
import { termKeyHandler } from '../composables/term/useTermKeys'
import { termHeadVm } from '../composables/term/headVm'
import CmdHistoryPicker from './CmdHistoryPicker.vue'
import FreqCommands from './FreqCommands.vue'
import TermFind from './TermFind.vue'
import PaneAsk from './term/PaneAsk.vue'
import PaneHeader from './term/PaneHeader.vue'
import TermLayers from './term/TermLayers.vue'

const props = defineProps<{ pane: Pane; visible: boolean; focused: boolean; multi: boolean; zoomed: boolean; hiddenCount: number; dim: boolean; grouped?: boolean }>()
const emit = defineEmits<{ split: [choice: SplitChoice]; close: []; openLink: [target: LinkTarget, opts: Partial<LinkOpenOptions>]; scripts: []; zoom: [] }>()

const { t } = useI18n()
const workspace = useWorkspaceStore()
const settings = useSettingsStore()
const uiGen = useUiGenStore()
const isNext = computed(() => uiGen.isNext)
const tips = useTipsStore()
const sleep = useSleepStore()

const host = ref<HTMLElement | null>(null)
const rootEl = ref<HTMLElement | null>(null)
const header = ref<InstanceType<typeof PaneHeader> | null>(null)
const h: TermHandles = { term: null, conn: null }
let linkProvider: IDisposable | null = null
let headObserver: ResizeObserver | null = null
const headWidth = ref<number | null>(null)
const queued = ref(false)

const cwd = computed(() => workCwd(props.pane))
// What runs in the pane now (a shell can be running `claude`); spawn and restart keep `pane.preset`.
const preset = computed(() => presetOf(props.pane))
const isShell = computed(() => preset.value === 'shell')
const openLink = (target: LinkTarget, opts: Partial<LinkOpenOptions>): void => emit('openLink', target, opts)

const view = useTermView(props, h, host)
const links = useTermLinks(props, h, { cwd: () => cwd.value, openLink })
const { linkHint } = links
const { findOpen, find, findSeed, searchAddon, openFind, closeFind } = useTermFind(props, h, view.output)

const { chatOn, canChat, chatTarget, chatLabel, toggleChat } = useTermChat(props, h, { preset, cwd, findOpen })

const { termMenu, menuMouse } = useTermClickMenu(props, h, host, preset)
const dev = useTermDevServer(props, {
  shell: () => isShell.value,
  cwd: () => cwd.value,
  idle: () => head.ended.value || head.parked.value,
  marksOn: () => shell.marksOn.value,
  runningId: () => shell.marks.runningId(),
  addServer: (label) => shell.bookmarks.addServer(label),
})
const shell = useTermShell(props, h, { cwd, isShell, chatOn: () => chatOn.value, claimInput: () => pty.claimInput(), commandDone: dev.onCommandDone })
const { scanNotice, marks, marksOn, markMenu, markEntries, historyOpen, historyItems, historyLoading, freq, freqShown, fillFreq, closeHistory, pickHistory, dropHistory } = shell
const attach = useTermAttach(props, h, { preset, cwd, claimInput: () => pty.claimInput() })
const { attachments, attachOpen, dropping, att, onDragEnter, onDragOver, onDragLeave, onDrop } = attach
const head = useTermHead(props, { preset, isShell, cwd, queued, canAttach: attach.canAttach, canChat, headWidth })
const { session, mainAgent, ended, parked, meterOn, meterOver, canMeterCompact, compactFlow } = head
const queue = useTermQueue(props, h, { isShell, session, idle: () => att.idle(), notice: shell.showNotice })
const pty = usePtySession(props, h, {
  output: view.output,
  queued,
  status: () => session.value?.status,
  menuShown: () => !!termMenu.menu.value,
  menuBusy: () => termMenu.busy.value,
  menuSchedule: () => termMenu.schedule(),
  idle: () => att.idle(),
  ready: (msg) => marks.attach(msg.si, msg.replay),
  resetMarks: shell.resetMarks,
  feed: dev.feedDev,
  resetDev: dev.resetDev,
  clearLinks: links.clearLinks,
  onCmd: (msg) => shell.shellDone.onCmd(msg),
})
const { booting, bootMs, wake } = pty
const { moreEntries, pickMore } = useTermMore(props, {
  head,
  isShell,
  cwd,
  headWidth,
  devUrl: dev.lastUrl,
  marksOn,
  canHistory: shell.canHistory,
  bookmarkEntries: shell.bookmarks.entries,
  pickBookmark: (id) => shell.bookmarks.pick(id),
  queueCount: queue.queueCount,
  attachLabel: attach.attachLabel,
  chatLabel,
  chatOn,
  openHistory: shell.openHistory,
  toggleAttach: () => attachments.toggle(props.pane.key),
  toggleChat,
  toggleWorktrees: (anchor) => header.value?.toggleWorktrees(anchor),
  toggleSplit: (anchor) => header.value?.toggleSplit(anchor),
  openQueue: () => header.value?.openQueue(),
  scanErrors: shell.scanErrors,
  openLink,
  scripts: () => emit('scripts'),
  restart: () => pty.restart(),
  reconnect: pty.reconnect,
})
const vm = termHeadVm(head, {
  preset,
  cwd,
  isShell,
  fileHover: links.fileHover,
  devChipUrl: dev.devChipUrl,
  moreEntries,
  canAttach: attach.canAttach,
  attachLabel: attach.attachLabel,
  attachOpen,
  attachCount: attach.attachCount,
  canChat,
  chatOn,
  chatLabel,
  limitHit: queue.limitHit,
  canFillQueue: queue.canFillQueue,
})
const onKey = termKeyHandler(h, {
  parked,
  isShell,
  preset,
  marksOn,
  canHistory: shell.canHistory,
  wake,
  claimInput: pty.claimInput,
  toggleBookmark: () => shell.bookmarks.toggle(),
  jumpBookmark: (dir) => shell.bookmarks.jump(dir),
  jumpMark: (dir) => marks.jump(dir),
  openHistory: shell.openHistory,
  openFind,
  noteSubmit: () => att.noteSubmit(),
  paste: attach.paste,
  copySelection: links.copySelection,
})

// Clicking into another pane has a chord (Alt+Arrows): counted for the shortcut tip.
function onPointerDown(): void {
  if (props.multi && !props.focused) tips.mouse('focus')
  workspace.activate(props.pane.key)
}

// Menus are placed from a rect taken at open time: a hidden pane or a resized window would leave them floating.
function dropMenus(): void {
  header.value?.closeMenus()
  marks.closeMenu()
}

function close(): void {
  emit('close')
}

onMounted(() => {
  const term = new Terminal({
    allowProposedApi: true,
    cursorBlink: false,
    cursorStyle: 'bar',
    // The chosen face may still be loading; applyCodeFont swaps it in once it is.
    fontFamily: termFontStack(fontEntry('code', 'system')),
    fontSize: settings.codeFontSize,
    lineHeight: 1.25,
    scrollback: termScrollback(sleep.isLean(props.pane.key)),
    smoothScrollDuration: 0,
    // CLIs paint with ANSI black/dim colours that vanish on the dark well; xterm lifts them per cell.
    minimumContrastRatio: 4.5,
    // Apps that track the mouse (full-screen TUIs) get drags; Shift-drag (xterm default) / Option-drag on macOS still selects.
    macOptionClickForcesSelection: true,
    allowTransparency: view.skyWell(),
    theme: view.theme(),
    // OSC 8 links (Claude Code prints sign-in URLs this way): xterm's default handler opens about:blank, which the app denies.
    linkHandler: {
      activate: (event, uri) => {
        if (!(isMac ? event.metaKey : event.ctrlKey) || !/^https?:\/\//i.test(uri)) return
        emit('openLink', { kind: 'url', url: uri }, {})
      },
      hover: (_event, uri) => links.hoverLink(uri),
      leave: links.leaveLink,
    },
  })
  h.term = term
  view.loadFit(term)
  // Graphemes, not unicode11: Vietnamese NFD output from Claude otherwise drifts the cursor.
  term.loadAddon(new UnicodeGraphemesAddon())
  term.unicode.activeVersion = '15-graphemes'
  term.open(host.value!)
  term.attachCustomKeyEventHandler(onKey)
  installReplacementIme(term)
  term.onWriteParsed(() => att.schedule())
  termMenu.attach(term)
  menuMouse.install()
  term.parser.registerOscHandler(7, (data) => (pty.onShellCwd(parseOsc7(data)), true))
  // Not consumed (false): xterm still turns the sequence into a link.
  term.parser.registerOscHandler(8, links.onOsc8)
  term.parser.registerOscHandler(52, links.onOsc52)
  term.parser.registerOscHandler(9, (data) => {
    const dir = parseOsc9(data)
    if (dir) pty.onShellCwd(dir)
    return !!dir
  })
  marks.install(term)
  shell.bookmarks.install(term)
  linkProvider = links.provider(term)
  term.onData(pty.onInput)
  term.onBinary((data) => h.conn?.writeBinary(data))
  term.onResize(({ cols, rows }) => h.conn?.resize(cols, rows))
  term.textarea?.addEventListener('focus', () => {
    term.options.cursorBlink = true
    workspace.activate(props.pane.key)
  })
  term.textarea?.addEventListener('blur', () => {
    term.options.cursorBlink = false
  })
  host.value!.addEventListener('contextmenu', links.onContextMenu)
  host.value!.addEventListener('copy', links.onCopy, true)
  view.setRenderer(props.visible)
  view.refit()
  void view.applyCodeFont()
  const search = new SearchAddon({ highlightLimit: 1000 })
  term.loadAddon(search)
  searchAddon.value = search
  view.observe(host.value!)
  if (rootEl.value) {
    headObserver = new ResizeObserver((entries) => {
      const w = Math.round(entries[0]?.contentRect.width ?? 0)
      if (w > 0 && w !== headWidth.value) headWidth.value = w
    })
    headObserver.observe(rootEl.value)
  }
  window.addEventListener('resize', dropMenus)

  view.output.setVisible(props.visible)
  pty.start()
})

watch(
  () => props.visible,
  async (visible) => {
    view.setRenderer(visible)
    if (visible) pty.promote()
    if (!visible) {
      view.output.setVisible(false)
      return dropMenus()
    }
    const written = view.showBacklog()
    await nextTick()
    if (props.focused) h.term?.focus()
    await written
    if (!props.visible) return
    view.refit()
    view.repaint()
  },
)

// Browser → agent: lands in the input line only; the user presses Enter.
watch(
  () => workspace.insertRequest,
  async (req) => {
    if (!req || req.paneKey !== props.pane.key || props.pane.state !== 'running') return
    await att.idle()
    if (props.pane.state !== 'running') return
    if (req.image) attach.insertImage()
    else h.term?.paste(req.text)
    h.term?.focus()
  },
)

watch(
  () => sleep.isLean(props.pane.key),
  (lean) => {
    if (h.term) h.term.options.scrollback = termScrollback(lean)
  },
)

watch(
  () => props.focused,
  (focused) => {
    if (focused && props.visible) h.term?.focus()
  },
)

// Leaving the view only detaches; a pane gone from the store was closed, so its process goes too.
onBeforeUnmount(() => {
  view.stopObserving()
  pty.stopTimers()
  window.removeEventListener('resize', dropMenus)
  linkProvider?.dispose()
  if (!workspace.panes.some((p) => p.key === props.pane.key)) {
    pty.killSession()
    attachments.drop(props.pane.key)
  }
  headObserver?.disconnect()
  h.conn?.close()
  marks.dispose()
  shell.bookmarks.dispose()
  view.releaseOutput()
  view.dropRenderer()
  h.term?.dispose()
})
</script>

<template>
  <section
    ref="rootEl"
    class="@container flex min-h-0 min-w-0 flex-col transition-opacity duration-(--ccm-dur-base) ease-out-quint"
    :class="[`ccm-agent-${preset}`, isNext ? 'ccm-next-pane gap-0' : 'gap-1.5', multi && !focused ? 'ccm-pane-idle' : '', isNext ? 'ccm-pane-ring' : '', isNext && multi && focused ? 'ccm-pane-active' : '']"
    :data-next-pane-card="isNext || undefined"
    :data-pane="pane.key"
    :style="visible ? `view-transition-name: ccm-pane-${pane.key}; view-transition-class: ccm-pane` : undefined"
    :aria-label="t(`workspace.preset.${preset}`)"
    @pointerdown="onPointerDown"
  >
    <PaneHeader
      ref="header"
      :pane="pane"
      :visible="visible"
      :focused="focused"
      :multi="multi"
      :zoomed="zoomed"
      :hidden-count="hiddenCount"
      :vm="vm"
      @zoom="emit('zoom')"
      @split="(c) => emit('split', c)"
      @close="close"
      @pick="pickMore"
      @open-link="openLink"
      @toggle-attach="attachments.toggle(pane.key)"
      @toggle-chat="toggleChat"
      @fill="queue.fillQueued"
    />
    <PaneAsk v-if="vm.waiting && vm.askText" :text="vm.askText" />
    <ContextMeter v-if="meterOn && (!isNext || meterOver)":tokens="mainAgent?.contextTokens" :limit="settings.contextWarnTokens" :can-compact="canMeterCompact" @compact="compactFlow.start(pane.key)" />
    <div class="flex min-h-0 flex-1 gap-1.5" data-pane-body @dragenter="onDragEnter" @dragover="onDragOver" @dragleave="onDragLeave" @drop="onDrop">
    <div
      class="ccm-pane-ring ccm-sky-well relative flex min-h-0 min-w-0 flex-1 flex-col rounded-card bg-well shadow-card transition-[outline-color] duration-(--ccm-dur-fast) ease-out-quint"
      :class="!isNext && multi && focused ? 'ccm-pane-active' : ''"
      data-pane-well
      :data-term-clear="(isNext && uiGen.clearTerm) || undefined"
    >
      <!-- Dimmed when the process has ended; the well fades, the terminal text itself never animates. -->
      <!-- Shell command marks sit in the left padding, outside the cell grid. -->
      <div class="relative min-h-0 w-full flex-1 overflow-hidden rounded-card p-2 pr-0.5 transition-opacity duration-(--ccm-dur-slow) ease-out-quint" :class="[ended ? 'opacity-60' : '', marksOn ? 'pl-4' : '']">
        <div ref="host" class="size-full" data-code-zoom :title="linkHint" />
        <div v-if="menuMouse.hover.value" class="pointer-events-none absolute rounded-inner bg-accent/20" :style="{ left: menuMouse.hover.value.left + 'px', top: menuMouse.hover.value.top + 'px', width: menuMouse.hover.value.width + 'px', height: menuMouse.hover.value.height + 'px' }" data-term-menu-hover />
      </div>
      <Transition name="ccm-fade">
        <FreqCommands v-if="freqShown" :chips="freq.chips.value" :hidden-count="freq.hiddenCount.value" @fill="fillFreq" @pin="freq.pin" @hide="freq.hide" @show-hidden="freq.showHidden" />
      </Transition>
      <TermMenuBar v-if="termMenu.menu.value" :class="chatOn && canChat ? 'relative z-12 rounded-b-card bg-well' : ''" :menu="termMenu.menu.value" :busy="termMenu.busy.value" @pick="termMenu.pick" />
      <Transition name="ccm-fade">
        <div v-if="chatOn && canChat" class="absolute inset-0 z-11 overflow-hidden rounded-card bg-well" :class="termMenu.menu.value ? 'rounded-b-none' : ''" data-pane-chat>
          <ChatView :target="chatTarget" :active="visible && chatOn" :agent-label="t(`workspace.preset.${preset}`)" @open-file="(path) => emit('openLink', { kind: 'file', path }, {})" />
        </div>
      </Transition>
      <TermLayers :booting="booting" :boot-ms="bootMs" :preset="preset" :parked="parked" :resume="!!pane.resume" :dim="dim" :scan-notice="scanNotice" @wake="wake" />
      <ContextMenu v-if="markMenu" :at="markMenu.at" :entries="markEntries" :label="t('shellMarks.menuLabel')" :trigger="markMenu.trigger" @pick="marks.pick" @close="marks.closeMenu" />
      <CmdHistoryPicker v-if="historyOpen" :items="historyItems" :loading="historyLoading" @pick="pickHistory" @remove="dropHistory" @close="closeHistory" />
      <TermFind v-if="findOpen" ref="find" :addon="searchAddon" :seed="findSeed" class="absolute top-1 right-2 z-10" @close="closeFind" />
      <span v-if="vm.waiting" class="pointer-events-none absolute inset-0 z-14 rounded-card border-2 border-st-waiting" aria-hidden="true" data-pane-waiting-frame />
      <span
        v-if="pane.attention"
        :key="`${pane.attention}:${visible}`"
        class="ccm-flash pointer-events-none absolute inset-0 rounded-card"
        :class="pane.attention === 'waiting' ? 'text-st-waiting' : 'text-st-done'"
        aria-hidden="true"
      />
      <Transition name="ccm-fade">
        <div
          v-if="dropping"
          class="pointer-events-none absolute inset-0 z-20 flex items-center justify-center rounded-card bg-accent-soft outline-2 -outline-offset-2 outline-focus outline-dashed"
          data-drop-overlay
        >
          <span class="ccm-sheet inline-flex items-center gap-2 px-3 py-2 text-sm font-medium text-ink"><Paperclip :size="15" aria-hidden="true" />{{ t('attach.drop') }}</span>
        </div>
      </Transition>
    </div>
    <AttachmentsPanel
      v-if="attachOpen"
      :pane-key="pane.key"
      :images-supported="att.imagesSupported.value"
      :erase-for="att.eraseFor"
      :remove="att.remove"
      @close="attachments.toggle(pane.key, false)"
      @open="(path) => emit('openLink', { kind: 'file', path }, {})"
    />
    </div>
    <TurnCard v-if="meterOn" :cwd="session?.cwd" :status="session?.status" @open="(path) => emit('openLink', { kind: 'file', path }, {})" />
  </section>
</template>
