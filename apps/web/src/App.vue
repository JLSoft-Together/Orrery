<script setup lang="ts">
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref, watch, type ComponentPublicInstance } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAppToasts } from './app/composables/useAppToasts'
import { useBugReportPrompts } from './features/agent-tools/composables/useBugReportPrompts'
import { useBreakReminder } from './core/composables/useBreakReminder'
import { useNotifications } from './app/composables/useNotifications'
import { startClock } from './core/lib/format'
import { HistoryView, useAwayStore } from '@features/history'
import { useConnectionStore } from './app/stores/connection'
import { useSettingsStore } from './core/stores/settings'
import { useUiStore } from './core/stores/ui'
import { useWorkspaceStore } from './features/workspace/stores/workspace'
import { useTaskbarBadge } from './features/notify/useTaskbarBadge'
import { useTrayWaiting } from './features/notify/useTrayWaiting'
import { GitToolsHost, installChecklistRun, useCiEvents } from '@features/git'
import { gateDeepSeekAgent, warmDeepSeek } from './features/deepseek'
import AppHeader from './app/components/AppHeader.vue'
import NextShell from './features/next/components/NextShell.vue'
import ExplorerDrawer from './features/next/components/explorer/ExplorerDrawer.vue'
import { useUiGenStore } from './features/next/stores/uiGen'
import { CommandPalette } from '@features/palette'
import OnboardingTour from './features/settings/components/OnboardingTour.vue'
import ToastHost from './core/components/ToastHost.vue'
import { useTurnReviewHostStore } from './features/agent-tools/stores/turnReviewHost'
import { hasBuildClean } from '@features/disk'
import { WhatsNewDialog, useUpdateStore } from '@features/update'
import NextInvite from './features/next/components/NextInvite.vue'
import { lazyOverlay } from './core/lib/lazyOverlay'
import { useResourcesStore } from '@features/resources'
import { useActivityFeedStore } from '@features/activity'
import ZoomHud from './app/components/ZoomHud.vue'
import { useWheelZoom } from './features/workspace/composables/useWheelZoom'
import WorkspaceFooter from './features/workspace/components/WorkspaceFooter.vue'
import CompactView from './features/monitor/components/CompactView.vue'
import { UsageView } from '@features/usage'
import { desktop, hasDeepSeek, hasExtensions, hasTerminals, titleBar } from './core/lib/desktop'
import { hasDevices } from '@features/devices'
import { hasDiskMap } from '@features/disk'
import { hasDiskClean } from '@features/disk'
import { useDiskCleanStore } from '@features/disk'
import { useRevealInWorkspace } from './features/workspace/composables/useRevealInWorkspace'
import { handleOrrery, installOrreryApi } from './core/composables/useOrreryApi'
import { installRemotePhone } from '@features/remote'
import { installRemoteSummary } from '@features/remote'
import { installTelegramInbound } from '@features/telegram'
import { useInboxGlobal } from './features/click-menu/composables/useInboxGlobal'
import { useWaitQueueStore } from './features/click-menu/stores/waitQueue'
import { usePipelineBoardStore } from './features/pipeline'
import ShareBar from './features/shareMode/ShareBar.vue'
import { useShareModeKey } from './features/shareMode/useShareModeKey'
import { useRemoteStore } from '@features/remote'
import { useTurnCheckpoints } from './features/git/composables/useTurnCheckpoints'
import { isMac } from './core/lib/platform'
import { captureInterrupted, dismissInterrupted, startTailWriter } from './features/workspace/composables/useInterrupted'
import { restoreMode, restoreWith, startupRun, uncleanExit } from './features/workspace/lib/workspaceRestore'
import { ExtensionsView } from '@features/extensions'

// xterm + addons (~400 KB) load only when the workspace is first opened.
const MonitorView = defineAsyncComponent(() => import('./features/monitor/components/MonitorView.vue'))
const WorkspaceView = defineAsyncComponent(() => import('./features/workspace/components/WorkspaceView.vue'))
const DevicesView = defineAsyncComponent(() => import('./features/devices/components/DevicesView.vue'))
const DiskView = defineAsyncComponent(() => import('./features/disk/components/DiskView.vue'))
const DevToolsDialog = defineAsyncComponent(() => import('./features/resources/components/DevToolsDialog.vue'))
const TurnReviewHost = defineAsyncComponent(() => import('./features/agent-tools/components/TurnReviewHost.vue'))
const SessionToolsSheet = defineAsyncComponent(() => import('./features/agent-tools/components/SessionToolsSheet.vue'))
const BuildCleanDialog = defineAsyncComponent(() => import('./features/disk/components/BuildCleanDialog.vue'))

const { t } = useI18n()
const connection = useConnectionStore()
const ui = useUiStore()
const turnReviewHost = useTurnReviewHostStore()
useSettingsStore()
const uiGen = useUiGenStore()
useTurnCheckpoints()
useNotifications()
useTaskbarBadge()
useTrayWaiting()
useCiEvents()
useBreakReminder()
useAppToasts()
useBugReportPrompts()
useWheelZoom()
useAwayStore().install()
const update = useUpdateStore()
update.start()
const resources = useResourcesStore()
const activityFeed = useActivityFeedStore()
const waitQueue = useWaitQueueStore()
const pipelineBoard = usePipelineBoardStore()

// Opened only by a menu / shortcut / palette entry; OnboardingTour and WhatsNewDialog stay eager because they open themselves at launch, CommandPalette because it owns Ctrl+K.
const recap = lazyOverlay(() => import('./features/history/components/RecapDialog.vue'), () => ui.recapOpen)
const diagnostics = lazyOverlay(() => import('./features/resources/components/DiagnosticsDialog.vue'), () => ui.diagnosticsOpen)
const waitPanel = lazyOverlay(() => import('./features/click-menu/components/WaitQueuePanel.vue'), () => waitQueue.open)
const pipelineDialog = lazyOverlay(() => import('./features/pipeline/components/PipelineBoard.vue'), () => pipelineBoard.open)
const activityDialog = lazyOverlay(() => import('./features/activity/components/ActivityDialog.vue'), () => activityFeed.open)
const resourcesDialog = lazyOverlay(() => import('./features/resources/components/ResourcesDialog.vue'), () => resources.open)
const shortcuts = lazyOverlay(() => import('./features/shortcuts/ShortcutsDialog.vue'), () => ui.shortcutsOpen)
const updateDialog = lazyOverlay(() => import('./features/update/components/UpdateDialog.vue'), () => update.dialogOpen)

// Windows toast buttons reach the app through agent-monitor://; a session running in a pane opens that pane.
const reveal = useRevealInWorkspace()
desktop?.onFocus?.((terminalId) => reveal.show(terminalId))
// Chords pressed while a browser pane's page has focus come back from the main process; replay them on the
// window (not inside .xterm) so the workspace / palette handlers see them as usual.
desktop?.onForwardKey?.((key) => {
  window.dispatchEvent(new KeyboardEvent('keydown', { ...key, bubbles: true, cancelable: true }))
})
desktop?.onSelect?.((terminalId) => {
  ui.setView('monitor')
  ui.focusTerminal(terminalId)
})

const showWorkspace = computed(() => hasTerminals && !ui.compact && ui.view === 'workspace')
const showFooter = computed(() => !uiGen.isNext && (showWorkspace.value || (!ui.compact && ui.view === 'monitor')))
const workspaceOpened = ref(false)
watch(showWorkspace, (shown) => shown && (workspaceOpened.value = true), { immediate: true })
const remote = useRemoteStore()
if (hasTerminals && !ui.compact) {
  useInboxGlobal()
  useShareModeKey()
  void remote.start()
  installRemotePhone()
  installChecklistRun()
  installRemoteSummary()
  installTelegramInbound()
  watch(() => remote.connected > 0, (phone) => phone && (workspaceOpened.value = true), { immediate: true })
  const panes = useWorkspaceStore()
  watch(() => panes.panes.length > 0, (has) => has && (workspaceOpened.value = true), { immediate: true })
}
const diskCleanOn = hasDiskClean && hasDiskMap
watch(
  () => ui.buildClean,
  (req) => {
    if (!req || !diskCleanOn) return
    useDiskCleanStore().openFor(req.dir)
    ui.buildClean = null
    ui.setView('disk')
  },
)

const workspace = useWorkspaceStore()
// Warm the launch gate's cache in the background (three short codewhale runs, only when it is installed).
if (hasDeepSeek) window.setTimeout(() => warmDeepSeek(ui.compact ? null : 4_000), 0)
installOrreryApi()
handleOrrery('session.open', async (req, caller) => {
  const setupBlocked = hasDeepSeek && req.preset === 'deepseek' && (await gateDeepSeekAgent())
  // Only open_session has a host ticket behind its id; a link's id is just a request id, so its pane mints its own session id.
  const result = workspace.openSession(caller.source === 'mcp' ? req : { ...req, id: undefined }, { source: caller.source, setupBlocked })
  if (!result.ok) return result
  if (caller.source === 'mcp') workspaceOpened.value = true
  else ui.setView('workspace')
  return result
})

// Only the first window of an app start: reopen the last workspace in the background, or flag a crash for the picker.
if (hasTerminals && !ui.compact)
  void startupRun().then(async ({ first, unclean }) => {
    if (!first) return
    const auto = restoreMode.value === 'auto' && workspace.last && !workspace.panes.length
    if (captureInterrupted(unclean && !auto, workspace.last)) {
      const stop = watch(() => workspace.last, (l) => {
        if (l) return
        stop()
        dismissInterrupted()
      })
    }
    if (auto) {
      await restoreWith(workspace.lastMovedDirs, undefined, (run, gone) => workspace.restoreLast(run, gone))
      workspaceOpened.value = true
    } else uncleanExit.value = unclean
    startTailWriter(() => workspace.panes)
  })

// The outgoing view lingers for its fade; it must not keep the #main skip target or take clicks.
function retireView(el: Element): void {
  el.removeAttribute('id')
  el.setAttribute('inert', '')
}

const header = ref<ComponentPublicInstance | null>(null)
const footer = ref<ComponentPublicInstance | null>(null)
const headerH = ref(0)
const footerH = ref(0)
const heightOf = (el: Element): number => Math.ceil(el.getBoundingClientRect().height)
const headerObserver = new ResizeObserver(([entry]) => {
  if (entry) headerH.value = heightOf(entry.target)
})
const footerObserver = new ResizeObserver(([entry]) => {
  if (entry) footerH.value = heightOf(entry.target)
})
watch(
  [headerH, footerH, showFooter, () => uiGen.isNext, () => ui.compact],
  () =>
    document.documentElement.style.setProperty(
      '--ccm-header-h',
      uiGen.isNext
        ? ui.compact
          ? '0px'
          : titleBar
            ? 'calc(var(--ccm-next-titlebar, 36px) + 38px)'
            : '50px'
        : `${headerH.value + (showFooter.value ? footerH.value : 0)}px`,
    ),
  { flush: 'post', immediate: true },
)
watch(header, (cur, prev) => {
  const old = prev?.$el as Element | undefined
  const el = cur?.$el as Element | undefined
  if (old) headerObserver.unobserve(old)
  if (el) headerObserver.observe(el)
})
watch(footer, (cur, prev) => {
  const old = prev?.$el as Element | undefined
  const el = cur?.$el as Element | undefined
  if (old) footerObserver.unobserve(old)
  if (el) footerObserver.observe(el)
  else footerH.value = 0
})

// The mac menu leaves Cmd+W to the page; the workspace closes a pane with it, every other view closes the window.
function onCloseKey(e: KeyboardEvent): void {
  if (!isMac || !e.metaKey || e.shiftKey || e.altKey || e.ctrlKey || e.code !== 'KeyW' || showWorkspace.value) return
  e.preventDefault()
  window.close()
}

const viewsInNext = ref(uiGen.isNext)
watch(
  () => uiGen.isNext,
  (v) => (viewsInNext.value = v),
  { flush: 'post' },
)

onMounted(() => {
  startClock()
  window.addEventListener('keydown', onCloseKey)
  connection.start()
})
onBeforeUnmount(() => {
  headerObserver.disconnect()
  footerObserver.disconnect()
  window.removeEventListener('keydown', onCloseKey)
})
</script>

<template>
  <div class="flex min-h-dvh flex-col overflow-x-hidden">
    <a
      href="#main"
      class="sr-only z-50 rounded-inner bg-surface px-3 py-2 text-sm shadow-pop focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
    >
      {{ t('app.skipToContent') }}
    </a>
    <AppHeader v-if="!uiGen.isNext" ref="header" />
    <!-- Views share one grid cell so the switch is a crossfade in place, never the old view pushing the new one down. -->
    <NextShell v-if="uiGen.isNext" />
    <div v-else id="ccm-classic-host" class="contents" />
    <Teleport :to="viewsInNext ? '[data-next-canvas]' : '#ccm-classic-host'" defer>
      <div class="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)] *:[grid-area:1/1]">
        <Transition name="ccm-view" @before-leave="retireView">
          <CompactView v-if="ui.compact" id="main" key="compact" />
          <MonitorView v-else-if="ui.view === 'monitor'" id="main" key="monitor" />
          <UsageView v-else-if="ui.view === 'usage'" id="main" key="usage" />
          <HistoryView v-else-if="ui.view === 'history'" id="main" key="history" />
          <ExtensionsView v-else-if="ui.view === 'extensions' && hasExtensions" id="main" key="extensions" />
          <DevicesView v-else-if="ui.view === 'devices' && hasDevices" id="main" key="devices" />
          <DiskView v-else-if="ui.view === 'disk' && hasDiskMap" id="main" key="disk" />
        </Transition>
        <!-- Kept mounted once opened: switching views must not tear down the terminals' xterm state. -->
        <Transition name="ccm-view">
          <WorkspaceView v-if="workspaceOpened" v-show="showWorkspace" :id="showWorkspace ? 'main' : undefined" :visible="showWorkspace" />
        </Transition>
      </div>
      <ExplorerDrawer v-if="uiGen.isNext && workspaceOpened" />
    </Teleport>
    <WorkspaceFooter v-if="showFooter" ref="footer" />
    <CommandPalette />
    <component :is="recap.Comp" v-if="recap.mounted.value" />
    <DevToolsDialog v-if="ui.devTools" :tool="ui.devTools" @close="ui.devTools = null" />
    <component :is="diagnostics.Comp" v-if="diagnostics.mounted.value" />
    <component :is="resourcesDialog.Comp" v-if="resourcesDialog.mounted.value" />
    <component :is="activityDialog.Comp" v-if="activityDialog.mounted.value" />
    <component :is="waitPanel.Comp" v-if="waitPanel.mounted.value && showWorkspace" />
    <component :is="pipelineDialog.Comp" v-if="pipelineDialog.mounted.value && pipelineBoard.open" @close="pipelineBoard.close()" />
    <BuildCleanDialog v-if="ui.buildClean && hasBuildClean && !diskCleanOn":dir="ui.buildClean.dir" @close="ui.buildClean = null" />
    <SessionToolsSheet v-if="ui.sessionTools" :key="`${ui.sessionTools.dir}|${ui.sessionTools.paneKey ?? ''}`" :dir="ui.sessionTools.dir" :pane-key="ui.sessionTools.paneKey" :session-id="ui.sessionTools.sessionId" @close="ui.sessionTools = null" />
    <GitToolsHost />
    <OnboardingTour />
    <WhatsNewDialog />
    <NextInvite />
    <component :is="updateDialog.Comp" v-if="updateDialog.mounted.value" />
    <ToastHost />
    <TurnReviewHost v-if="turnReviewHost.request" />
    <ShareBar />
    <component :is="shortcuts.Comp" v-if="shortcuts.mounted.value" />
    <ZoomHud />
  </div>
</template>
