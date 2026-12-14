<script setup lang="ts">
import { computed, defineAsyncComponent, inject } from 'vue'
import { useI18n } from 'vue-i18n'
import { isMac } from '../../../../core/lib/platform'
import ContextMenu from '../../../../core/components/ui/ContextMenu.vue'
import DragGhost from '../../../next/components/canvas/DragGhost.vue'
import QuickOpen from '../../../files/components/QuickOpen.vue'
import ScriptsDialog from '../../../run/components/ScriptsDialog.vue'
import TermSearchPanel from '../../../termSearch/TermSearchPanel.vue'
import { WS_VIEW } from '../../composables/view/useWorkspaceView'
import LayoutsDialog from '../LayoutsDialog.vue'
import PaneIcon from '../PaneIcon.vue'
import PaneOverview from '../PaneOverview.vue'
import ProjectSwitcher from '../ProjectSwitcher.vue'
import ShortcutTip from '../ShortcutTip.vue'
import AgentChoiceDialog from './AgentChoiceDialog.vue'
import CloseConfirmDialog from './CloseConfirmDialog.vue'
import RunCloseDialog from './RunCloseDialog.vue'
import { useHandoffMoveStore } from '../../../agent-tools/stores/handoffMove'

const PromptPicker = defineAsyncComponent(() => import('../../../agent-tools/components/PromptPicker.vue'))
const NavPicker = defineAsyncComponent(() => import('../../../files/components/NavPicker.vue'))
const NotesPanel = defineAsyncComponent(() => import('../../../agent-tools/components/NotesPanel.vue'))
const PlanBoard = defineAsyncComponent(() => import('../../../agent-tools/components/PlanBoard.vue'))
const HandoffMoveDialog = defineAsyncComponent(() => import('../../../agent-tools/components/HandoffMoveDialog.vue'))
const EnvCheckDialog = defineAsyncComponent(() => import('../../../run/components/EnvCheckDialog.vue'))
const I18nScanDialog = defineAsyncComponent(() => import('../../../run/components/I18nScanDialog.vue'))
const PermAdvisorDialog = defineAsyncComponent(() => import('../../../agent-tools/components/PermAdvisorDialog.vue'))
const ApkSizeDialog = defineAsyncComponent(() => import('../../../devices/components/ApkSizeDialog.vue'))
const ReleaseCheckDialog = defineAsyncComponent(() => import('../../../run/components/ReleaseCheckDialog.vue'))
const StringsDialog = defineAsyncComponent(() => import('../../../run/components/StringsDialog.vue'))
const LibUpdatesDialog = defineAsyncComponent(() => import('../../../run/components/LibUpdatesDialog.vue'))
const ContextSourcesDialog = defineAsyncComponent(() => import('../../../agent-tools/components/ContextSourcesDialog.vue'))
const TelegramLinkDialog = defineAsyncComponent(() => import('../../../telegram/components/TelegramLinkDialog.vue'))

const swapKeyName = isMac ? '⌘' : 'Ctrl'

const { t } = useI18n()
const handoffMove = useHandoffMoveStore()
const ctx = inject(WS_VIEW)!
const {
  workspace,
  isNext,
  dragSource,
  ghostStyle,
  dragPane,
  dragLabel,
  dropWord,
  nextGhost,
  dragPointer,
  dragAnnounce,
  tabCtx,
  closeDialog,
  closing,
  closingDirty,
  closingBusy,
  closeErrors,
  closeSaving,
  closeOut,
  confirmPending,
  saveAndClose,
  runCloseDialog,
  runClose,
  runCloseBusy,
  confirmRunClose,
  prompts,
  nav,
  ui,
  notesRoot,
  planRoot,
  envRoot,
  i18nRoot,
  permRoot,
  stringsRoot,
  releaseRoot,
  ctxTarget,
  overview,
  overviewCols,
  projectStep,
  quickOpen,
  quickRoot,
  onQuickPick,
  scriptsFromQuick,
  scripts,
  scriptsReturn,
  closeScripts,
  focusActivePane,
  runScript,
  layoutsFor,
  lastLayouts,
  captureFor,
  openLayout,
  agentChoices,
  pickAgent,
} = ctx
const visible = computed(() => ctx.props.visible)
</script>

<template>
<Teleport to="body">
  <div
    v-if="dragSource && !isNext"
    class="pointer-events-none fixed z-50 inline-flex h-7 max-w-[40ch] items-center gap-1.5 rounded-inner bg-control px-2 text-xs text-ink shadow-control"
    :style="ghostStyle"
    aria-hidden="true"
    data-drag-ghost
  >
    <PaneIcon v-if="dragPane" :pane="dragPane" :size="13" class="shrink-0" />
    <span class="min-w-0 truncate font-medium">{{ dragLabel }}</span>
    <span v-if="dropWord" class="shrink-0 text-accent-ink">- {{ dropWord }}</span>
    <span v-else-if="dragSource.kind === 'pane'" class="shrink-0 text-ink-faint">- {{ swapKeyName }} = {{ t('workspace.drag.swap') }}</span>
  </div>
</Teleport>
<DragGhost
  v-if="isNext && nextGhost"
  :x="dragPointer.x"
  :y="dragPointer.y"
  :agent="nextGhost.agent"
  :agent-tone="nextGhost.tone"
  :title="nextGhost.title"
  :status="nextGhost.status"
  :status-label="nextGhost.statusLabel"
  :hint="nextGhost.hint"
/>
<p class="sr-only" aria-live="polite">{{ dragAnnounce }}</p>
<ContextMenu v-if="tabCtx" :at="tabCtx.at" :entries="tabCtx.entries" :label="tabCtx.label" :trigger="tabCtx.trigger" @pick="tabCtx.pick" @close="tabCtx = null" />

<CloseConfirmDialog
  ref="closeDialog"
  :closing="closing"
  :dirty="closingDirty"
  :busy="closingBusy"
  :errors="closeErrors"
  :saving="closeSaving"
  :out="closeOut"
  @cancel="workspace.cancelClose()"
  @confirm="confirmPending()"
  @save="saveAndClose"
/>
<RunCloseDialog ref="runCloseDialog" :cluster="runClose?.cluster ?? null" :busy="runCloseBusy" @cancel="runClose = null" @confirm="confirmRunClose" />

<PromptPicker v-if="prompts.open && visible" @close="prompts.open = false" />
<NavPicker v-if="nav.picker && visible" @close="nav.picker = null" />
<NotesPanel v-if="notesRoot !== undefined && visible" :root="notesRoot" @close="notesRoot = undefined" />
<HandoffMoveDialog v-if="handoffMove.request && visible" />
<PlanBoard v-if="ui.planBoard && visible" :root="planRoot" @close="ui.planBoard = null" />
<EnvCheckDialog v-if="ui.envCheck && visible" :root="envRoot" @close="ui.envCheck = null" />
<I18nScanDialog v-if="ui.i18nScan && visible" :root="i18nRoot" @close="ui.i18nScan = null" />
<PermAdvisorDialog v-if="ui.permAdvisor && visible" :root="permRoot" @close="ui.permAdvisor = null" />
<ApkSizeDialog v-if="ui.apkSize && visible" :path="ui.apkSize.path" :root="ui.apkSize.root" @close="ui.apkSize = null" />
<StringsDialog v-if="ui.stringsTable && visible" :root="stringsRoot" :focus="ui.stringsTable.focus" @close="ui.stringsTable = null" />
<ReleaseCheckDialog v-if="ui.releaseCheck && visible" :root="releaseRoot" @close="ui.releaseCheck = null" />
<LibUpdatesDialog v-if="ui.libUpdates && visible" :path="ui.libUpdates.path" :root="ui.libUpdates.root" @close="ui.libUpdates = null" />
<TelegramLinkDialog v-if="ui.telegramLink && visible" :cwd="ui.telegramLink.cwd" :session="ui.telegramLink.session" :name="ui.telegramLink.name" @close="ui.telegramLink = null" />
<ContextSourcesDialog v-if="ui.contextSources && visible" :cwd="ctxTarget.cwd" :terminal-id="ctxTarget.terminalId" @close="ui.contextSources = null" />
<Teleport to="body">
  <Transition name="ccm-dialog">
    <PaneOverview
      v-if="overview.isOpen.value && visible"
      :cards="overview.cards.value"
      :index="overview.index.value"
      :query="overview.query.value"
      :matches="overview.matches.value"
      @pick="overview.commit"
      @columns="overviewCols = $event"
    />
  </Transition>
</Teleport>
<ProjectSwitcher :open="ui.projectSwitcher && visible" :step="projectStep" @close="ui.projectSwitcher = false" />
<TermSearchPanel />
<QuickOpen :open="quickOpen" :root="quickRoot" @close="quickOpen = false" @open="onQuickPick" @scripts="scriptsFromQuick" />
<ScriptsDialog
  :open="!!scripts"
  :dirs="scripts?.dirs ?? []"
  :query="scripts?.query"
  :return-to="scriptsReturn"
  @close="closeScripts"
  @focus-lost="focusActivePane"
  @run="runScript"
/>
<LayoutsDialog
  :open="!!layoutsFor"
  :root="lastLayouts.root"
  :name="lastLayouts.name"
  :mode="lastLayouts.mode"
  :capture="captureFor"
  @close="layoutsFor = null"
  @open="openLayout"
/>

<AgentChoiceDialog :choices="agentChoices" @cancel="agentChoices = null" @pick="pickAgent" />
<ShortcutTip :visible="visible" />
</template>
