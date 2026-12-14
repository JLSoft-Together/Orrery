<script setup lang="ts">
import { computed, inject, ref, type PropType, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowUpRight, Blocks, Briefcase, FileText, FolderOpen, GitBranch, GitCompareArrows, Globe, LoaderCircle, MessageSquareText, Network, Paperclip, SquareTerminal, TriangleAlert } from 'lucide-vue-next'
import { devUrlLabel } from '@features/resources'
import { RemotePhoneChip } from '@features/remote'
import { isAgentPane } from '../../../git/lib/agentCompare'
import { useGitToolsStore } from '../../../git/stores/gitTools'
import { hasWtMerge } from '../../../../core/lib/preview'
import { shown, shownName } from '../../../../core/lib/shareMode'
import { retireOverlay } from '../../../../core/lib/motion'
import { isMac } from '../../../../core/lib/platform'
import ContextMenu from '../../../../core/components/ui/ContextMenu.vue'
import StatusIcon from '../../../../core/components/StatusIcon.vue'
import NextPaneHeader from '../../../next/components/ui/PaneHeader.vue'
import ClashChip from '../../../agent-tools/components/ClashChip.vue'
import HandedOffChip from '../../../agent-tools/components/HandedOffChip.vue'
import OverlapChip from '../../../agent-tools/components/OverlapChip.vue'
import PromptQueueButton from '../../../agent-tools/components/PromptQueueButton.vue'
import LimitResumeChip from '../../../agent-tools/components/LimitResumeChip.vue'
import ContextGauge from '../../../monitor/components/ContextGauge.vue'
import ContextTokens from '../../../monitor/components/ContextTokens.vue'
import SessionLoadChip from './SessionLoadChip.vue'
import WorktreeMenu from '../../../git/components/WorktreeMenu.vue'
import type { LinkOpenOptions, LinkTarget } from '../../../files/lib/fileLinks'
import { headMode, isHeadBlank, zoomKeys } from '../../lib/paneHead'
import { useHeadContext } from '../../composables/term/useHeadContext'
import { useWorkspaceStore, type Pane, type SplitChoice } from '../../stores/workspace'
import { jobSuggestions } from '../../lib/jobLabel'
import JobPopover from '../JobPopover.vue'
import type { TermHeadVm } from '../../composables/term/headVm'
import FileHoverPreview from '../FileHoverPreview.vue'
import PaneControls from '../PaneControls.vue'
import PaneMore from '../PaneMore.vue'
import PresetIcon from '../PresetIcon.vue'
import SubagentOrbit from '../SubagentOrbit.vue'
import AgentStatusChip from '../AgentStatusChip.vue'

const props = defineProps({
  pane: { type: Object as PropType<Pane>, required: true },
  visible: { type: Boolean, required: true },
  focused: { type: Boolean, required: true },
  multi: { type: Boolean, required: true },
  zoomed: { type: Boolean, required: true },
  hiddenCount: { type: Number, required: true },
  vm: { type: Object as PropType<TermHeadVm>, required: true },
})
const emit = defineEmits<{
  zoom: []
  split: [choice: SplitChoice]
  close: []
  pick: [id: string, anchor?: HTMLElement]
  openLink: [target: LinkTarget, opts: Partial<LinkOpenOptions>]
  toggleAttach: []
  toggleChat: []
  fill: []
}>()

const { t } = useI18n()
const REVEAL = 'opacity-0 transition-opacity duration-(--ccm-dur-fast) group-hover/head:opacity-100 group-focus-within/head:opacity-100 focus-visible:opacity-100'
const COMPACT_TONE = { writing: 'bg-fill text-ink-muted', missing: 'bg-warning-soft text-warning', compact: 'bg-accent-soft text-accent-ink' } as const

const barSlot = inject<Ref<HTMLElement | null>>('ccm-pane-bar', ref(null))
const inBar = computed(() => !props.vm.isNext && headMode(props.multi, props.zoomed) === 'bar' && props.visible && !!barSlot.value)
const diffTitle = computed(() => {
  const d = props.vm.diff
  if (!d) return ''
  const base = t('workspace.activity.diffTitle', { files: d.files, ins: d.insertions, del: d.deletions }, d.files)
  return props.pane.terminalId ? [base, props.vm.turnLabel].join('\n') : base
})
const zoomLabel = computed(() => t(props.zoomed ? 'workspace.paneHead.unzoom' : 'workspace.paneHead.zoom', { key: zoomKeys(isMac) }))

const more = ref<InstanceType<typeof PaneMore> | null>(null)
const controls = ref<InstanceType<typeof PaneControls> | null>(null)
const queueButton = ref<InstanceType<typeof PromptQueueButton> | null>(null)
const wtAnchor = ref<DOMRect | null>(null)
const wtButton = ref<HTMLButtonElement | null>(null)
const wtFrom = ref<HTMLElement | null>(null)

function toggleWorktrees(from?: HTMLElement): void {
  if (wtAnchor.value) {
    wtAnchor.value = null
    return
  }
  wtFrom.value = from ?? null
  wtAnchor.value = (wtButton.value ?? from ?? more.value?.button)?.getBoundingClientRect() ?? null
}

function closeWorktrees(): void {
  wtAnchor.value = null
  ;(wtButton.value ?? wtFrom.value)?.focus()
}

function toggleSplit(from?: HTMLElement): void {
  controls.value?.toggleSplit(from)
}

function openQueue(): void {
  queueButton.value?.open(more.value?.button?.getBoundingClientRect())
}

function closeMenus(): void {
  controls.value?.closeSplit()
  wtAnchor.value = null
  more.value?.close()
}

const workspace = useWorkspaceStore()
const jobAt = ref<DOMRect | null>(null)
const jobList = computed(() => jobSuggestions(workspace.panes.map((p) => p.job)))
const headCtx = useHeadContext({
  multi: () => props.multi,
  zoomed: () => props.zoomed,
  split: () => toggleSplit(more.value?.button ?? undefined),
  zoom: () => emit('zoom'),
  close: () => emit('close'),
  job: { set: () => !!props.pane.job, edit: (at) => (jobAt.value = at), clear: () => workspace.setJob(props.pane.key, '') },
  compare: { show: () => hasWtMerge && isAgentPane(props.pane), open: () => useGitToolsStore().openCompare([props.pane.key]) },
})
function saveJob(raw: string): void {
  workspace.setJob(props.pane.key, raw)
  jobAt.value = null
}
function clearJob(): void {
  workspace.setJob(props.pane.key, '')
  jobAt.value = null
}

function onHeadDblClick(e: MouseEvent): void {
  if (!(props.multi || props.zoomed) || !isHeadBlank(e.target, e.currentTarget as Element)) return
  e.preventDefault()
  emit('zoom')
}

defineExpose({ toggleWorktrees, toggleSplit, openQueue, closeMenus })
</script>

<template>
  <Teleport :to="barSlot ?? 'body'" :disabled="!inBar">
    <component
      :is="vm.isNext ? NextPaneHeader : 'header'"
      v-bind="vm.isNext ? { active: multi && focused } : {}"
      class="relative select-none"
      :class="[vm.isNext ? 'ccm-next-head group/head' : 'flex h-7 min-w-0 items-center gap-1.5 px-1 text-xs @max-[420px]:gap-1', multi ? 'cursor-grab' : '', inBar ? 'max-w-full' : '', !vm.isNext && multi && focused ? 'ccm-pane-head-on' : '']"
      :title="multi ? t('workspace.drag.paneHint', { key: isMac ? '⌘' : 'Ctrl' }) : inBar ? vm.headTip : undefined"
      :data-pane-grip="multi || undefined"
      :data-pane-of="pane.key"
      :data-tour="focused ? 'ws-pane' : undefined"
      data-pane-head
      @dblclick="onHeadDblClick"
      @contextmenu="headCtx.onContext"
    >
      <span v-if="vm.peerSweep" :key="vm.peerSweep" class="ccm-peer-sweep-x absolute inset-x-1 top-0 h-0.5" aria-hidden="true" data-pane-peer-sweep />
      <template v-if="!inBar">
        <span class="grid size-[18px] shrink-0 place-items-center rounded-inner bg-[color-mix(in_srgb,var(--ccm-pane-accent)_16%,transparent)]" data-pane-mark aria-hidden="true">
          <PresetIcon :preset="vm.preset" :size="12" class="shrink-0" />
        </span>
        <span
          class="min-w-0 shrink-0 truncate font-semibold transition-colors duration-(--ccm-dur-fast) ease-out-quint @max-[420px]:sr-only"
          :class="multi && !focused ? 'text-ink-muted' : 'text-ink'"
          :title="vm.headTip"
          data-pane-name
          >{{ t(`workspace.preset.${vm.preset}`) }}</span
        >
      </template>
      <span
        v-if="vm.ownProject"
        class="inline-flex min-w-0 shrink items-center gap-1 text-2xs font-medium text-accent-ink @max-[360px]:hidden"
        :title="shown(`${t('splitV97.paneProject', { name: vm.ownProject })}\n${pane.project}`)"
        data-pane-project
        data-pane-chip
      >
        <FolderOpen :size="11" class="shrink-0" aria-hidden="true" /><span class="truncate">{{ vm.ownProject }}</span>
      </span>
      <span
        v-if="pane.job"
        class="inline-flex min-w-0 shrink items-center gap-1 text-2xs font-medium text-ink-muted @max-[360px]:hidden"
        :title="t('jobF6.chip', { label: shownName(pane.job) })"
        data-pane-job
        data-pane-chip
      >
        <Briefcase :size="11" class="shrink-0" aria-hidden="true" /><span class="truncate">{{ shownName(pane.job) }}</span>
      </span>
      <Transition name="ccm-fade">
        <component
          :is="pane.terminalId ? 'button' : 'span'"
          v-if="vm.diff"
          :type="pane.terminalId ? 'button' : undefined"
          class="inline-flex min-w-0 shrink items-center gap-1 rounded-inner text-2xs font-medium tabular-nums @max-[300px]:gap-0.5 @max-[220px]:hidden"
          :class="pane.terminalId ? 'cursor-pointer px-1 hover:bg-fill' : ''"
          :title="diffTitle"
          :aria-label="pane.terminalId ? diffTitle : undefined"
          data-pane-diff
          data-pane-chip
          :data-no-drag="pane.terminalId ? '' : undefined"
          @click="pane.terminalId ? vm.openTurn() : undefined"
        >
          <span class="text-diff-add">+{{ vm.diff.insertions }}</span>
          <span class="text-diff-del">−{{ vm.diff.deletions }}</span>
        </component>
      </Transition>
      <Teleport to="body">
        <Transition name="ccm-menu" @before-leave="retireOverlay">
          <FileHoverPreview v-if="vm.fileHover.preview" :preview="vm.fileHover.preview" @open="vm.fileHover.open" @diff="vm.fileHover.diff" @copy="vm.fileHover.copy" @enter="vm.fileHover.keep" @leave="vm.fileHover.leave" />
        </Transition>
        <ContextMenu v-if="headCtx.open.value" :at="headCtx.open.value.at" :entries="headCtx.entries.value" :label="t('workspace.paneHead.more')" :trigger="headCtx.open.value.trigger" @pick="headCtx.pick" @close="headCtx.open.value = null" />
        <Transition name="ccm-menu" @before-leave="retireOverlay">
          <JobPopover v-if="jobAt" :at="jobAt" :value="pane.job ?? ''" :suggestions="jobList" @save="saveJob" @clear="clearJob" @close="jobAt = null" />
        </Transition>
        <Transition name="ccm-menu" @before-leave="retireOverlay">
          <WorktreeMenu v-if="wtAnchor && vm.cwd" :cwd="vm.cwd" :anchor="wtAnchor" :trigger="wtButton ?? more?.button" @close="closeWorktrees" />
        </Transition>
      </Teleport>
      <div class="ml-auto flex min-w-0 items-center gap-1">
        <span v-if="vm.isNext" class="inline-flex min-w-0 items-center empty:hidden" :class="REVEAL" data-pane-reveal><RemotePhoneChip :pane-key="pane.key" /></span>
        <RemotePhoneChip v-else :pane-key="pane.key" />
        <ClashChip v-if="vm.isNext && pane.terminalId" :terminal-id="pane.terminalId" :can-worktree="!!vm.cwd && pane.state === 'running'" @worktree="wtAnchor || toggleWorktrees()" />
        <HandedOffChip v-if="pane.handedOffAt" :pane-key="pane.key" />
        <SubagentOrbit v-if="vm.isClaude" :agents="vm.orbitAgents" :flat="vm.isNext" data-pane-chip />
        <ContextGauge v-if="vm.context && vm.gaugeShown" class="w-24 shrink-0 @max-[600px]:hidden" :class="inBar ? 'max-lg:hidden' : ''" :tokens="vm.context.tokens" :window="vm.context.window" :pct="vm.context.pct" compact data-pane-chip />
        <ContextTokens v-if="!vm.isNext" class="@max-[600px]:hidden" :class="inBar ? 'max-lg:hidden' : ''" :tokens="vm.mainAgent?.contextTokens" data-pane-chip />
        <SessionLoadChip v-if="vm.isClaude && pane.terminalId && pane.state === 'running'" :terminal-id="pane.terminalId" :class="inBar ? 'max-lg:hidden' : ''" />
        <button
          v-if="vm.cwd && pane.state === 'running' && !vm.demoted.includes('worktree')"
          ref="wtButton"
          type="button"
          class="inline-flex h-5 shrink-[10] cursor-pointer items-center gap-1 rounded-inner bg-[var(--ccm-control)] px-1.5 font-mono text-2xs text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink aria-expanded:bg-fill aria-expanded:text-ink"
          :title="shown([vm.branch ? t('workspace.paneHead.branch', { branch: vm.branch }) : t('workspace.wt.title'), vm.cwd].join('\n'))"
          aria-haspopup="dialog"
          :aria-expanded="!!wtAnchor"
          data-pane-worktrees
          @click="toggleWorktrees()"
        >
          <GitBranch :size="12" class="shrink-0" aria-hidden="true" />
          <span v-if="vm.branch" class="max-w-[16ch] min-w-[4ch] truncate @max-[440px]:sr-only @max-[440px]:min-w-0">{{ vm.branch }}</span>
          <span v-else class="sr-only">{{ t('workspace.wt.title') }}</span>
        </button>
        <button
          v-if="vm.canAttach && vm.pinned.has('attach')"
          type="button"
          class="relative inline-flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-inner text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink aria-pressed:bg-fill aria-pressed:text-ink"
          :class="vm.isNext ? `${REVEAL} aria-pressed:opacity-100` : ''"
          :title="vm.attachLabel"
          :aria-label="vm.attachLabel"
          :aria-pressed="vm.attachOpen"
          data-no-drag
          data-pane-attach
          @click="emit('toggleAttach')"
        >
          <Paperclip :size="12" aria-hidden="true" />
          <span
            v-if="vm.attachCount"
            class="absolute -top-1 -right-1 grid h-3 min-w-3 place-items-center rounded-full bg-accent px-0.5 text-[9px] leading-none font-bold text-on-accent tabular-nums"
            aria-hidden="true"
            >{{ vm.attachCount }}</span
          >
        </button>
        <button
          v-if="vm.canChat && vm.pinned.has('chat')"
          type="button"
          class="inline-flex h-5 shrink-0 cursor-pointer items-center gap-1 rounded-inner px-1 text-2xs font-medium text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink aria-pressed:bg-fill aria-pressed:text-ink"
          :class="vm.isNext ? `${REVEAL} aria-pressed:opacity-100` : ''"
          :title="vm.chatLabel"
          :aria-label="vm.chatLabel"
          :aria-pressed="vm.chatOn"
          data-no-drag
          data-pane-chat-toggle
          @click="emit('toggleChat')"
        >
          <SquareTerminal v-if="vm.chatOn" :size="12" class="shrink-0" aria-hidden="true" />
          <MessageSquareText v-else :size="12" class="shrink-0" aria-hidden="true" />
          <span class="@max-[560px]:hidden" aria-hidden="true">{{ vm.chatOn ? t('chatView.terminal') : t('chatView.chat') }}</span>
        </button>
        <button
          v-if="vm.canTurn && vm.pinned.has('turn')"
          type="button"
          class="relative inline-flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-inner text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink"
          :class="vm.isNext ? REVEAL : ''"
          :title="vm.turnLabel"
          :aria-label="vm.turnLabel"
          data-no-drag
          data-pane-turn
          @click="vm.openTurn"
        >
          <GitCompareArrows :size="12" aria-hidden="true" />
          <span
            v-if="vm.turnCount"
            class="absolute -top-1 -right-1 grid h-3 min-w-3 place-items-center rounded-full bg-accent px-0.5 text-[9px] leading-none font-bold text-on-accent tabular-nums"
            aria-hidden="true"
            data-pane-turn-count
            >{{ vm.turnCount }}</span
          >
        </button>
        <button
          v-if="vm.canTools && vm.pinned.has('tools')"
          type="button"
          class="inline-flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-inner text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink"
          :class="vm.isNext ? REVEAL : ''"
          :title="t('sessionTools.menu')"
          :aria-label="t('sessionTools.menu')"
          data-no-drag
          data-pane-tools
          @click="vm.openTools"
        >
          <Blocks :size="12" aria-hidden="true" />
        </button>
        <span class="grid min-w-6 justify-items-end empty:hidden *:[grid-area:1/1] @max-[300px]:hidden" data-more="compact" data-pane-chip>
          <Transition name="ccm-fade">
            <button
              v-if="vm.compactSuggested"
              type="button"
              class="inline-flex h-5 max-w-full min-w-6 cursor-pointer items-center gap-1 rounded-inner bg-warning-soft px-1.5 text-2xs font-medium whitespace-nowrap text-warning transition-colors duration-(--ccm-dur-fast) ease-out-quint hover:text-ink"
              :title="t('workspace.paneHead.compact.title', { pct: vm.compactPct })"
              :aria-label="t('workspace.paneHead.compact.label', { pct: vm.compactPct })"
              data-compact-suggest
              @click="vm.compactFlow.start(pane.key)"
            >
              <TriangleAlert :size="12" class="shrink-0" aria-hidden="true" />
              <span class="min-w-0 truncate @max-[460px]:hidden">{{ t('workspace.paneHead.compact.label', { pct: vm.compactPct }) }}</span>
            </button>
          </Transition>
        </span>
        <span class="grid min-w-6 justify-items-end empty:hidden *:[grid-area:1/1]" data-pane-chip>
          <Transition name="ccm-fade">
            <span
              v-if="vm.compactStep && pane.state === 'running'"
              :key="vm.compactStep"
              class="inline-flex h-5 max-w-full min-w-6 items-center gap-1 rounded-inner px-1.5 text-2xs font-medium whitespace-nowrap"
              :class="COMPACT_TONE[vm.compactStep]"
              :title="pane.compact?.file"
              :data-compact-step="vm.compactStep"
            >
              <LoaderCircle v-if="vm.compactStep === 'writing'" :size="12" class="ccm-spin shrink-0" aria-hidden="true" />
              <FileText v-else :size="12" class="shrink-0" aria-hidden="true" />
              <span class="min-w-0 truncate @max-[460px]:sr-only">{{ t(`workspace.compact.step.${vm.compactLabel}`) }}</span>
            </span>
          </Transition>
        </span>
        <!-- One grid cell: the old chip fades out under the new one instead of the header reflowing twice. -->
        <span class="grid min-w-6 justify-items-end empty:hidden *:[grid-area:1/1]" data-pane-chip>
          <Transition name="ccm-fade">
            <span
              v-if="vm.sessionChip"
              :key="vm.chipKey"
              class="inline-flex h-5 max-w-full min-w-6 items-center gap-1 rounded-inner px-1.5 text-2xs font-medium whitespace-nowrap"
              :class="[vm.sessionChip.meta.text, vm.sessionChip.meta.chip]"
              :title="vm.chipTitle"
              :data-pane-status="vm.sessionChip.status"
              :data-subagents="vm.sessionChip.subagents || undefined"
            >
              <span class="relative inline-flex shrink-0">
                <StatusIcon :status="vm.sessionChip.badge" :size="12" />
                <Transition name="ccm-fade">
                  <span v-if="vm.peerBadge && vm.peer" class="absolute -top-1 -right-1 inline-flex rounded-full bg-surface p-px" aria-hidden="true" :data-pane-peer-badge="vm.peer.dir">
                    <component :is="vm.peer.glyph" :size="8" :class="vm.peer.tone" />
                  </span>
                  <span v-else-if="vm.peerBadge && vm.coordinating" class="absolute -top-1 -right-1 inline-flex rounded-full bg-surface p-px" aria-hidden="true" :data-pane-coordinating-badge="vm.coordinating.n">
                    <Network :size="8" class="text-ink-faint" />
                  </span>
                </Transition>
              </span>
              <span class="min-w-0 truncate @max-[300px]:sr-only">{{ vm.sessionChip.label }}</span>
              <span v-if="vm.peerBadge && vm.peer" class="sr-only">, {{ vm.peer.label }}</span>
              <span v-else-if="vm.peerBadge && vm.coordinating" class="sr-only">, {{ vm.coordinating.label }}</span>
              <span v-if="vm.activityText" class="max-w-[22ch] min-w-0 truncate font-normal text-ink-muted tabular-nums @max-[620px]:hidden" data-pane-activity>- {{ vm.activityText }}</span>
              <span v-if="vm.isNext && vm.workflowText" class="max-w-[16ch] min-w-0 truncate font-normal text-ink-muted tabular-nums @max-[520px]:hidden" data-agent-status="merged">- {{ vm.workflowText }}</span>
            </span>
            <span
              v-else-if="vm.procChip"
              :key="vm.chipKey"
              class="inline-flex h-5 max-w-full min-w-6 items-center gap-1 rounded-inner px-1.5 text-2xs font-medium whitespace-nowrap"
              :class="vm.procChip.cls"
              :title="vm.procChip.title"
              :data-pane-process="vm.procChip.kind"
            >
              <LoaderCircle v-if="!vm.procChip.status" :size="12" class="ccm-spin shrink-0" aria-hidden="true" />
              <StatusIcon v-else :status="vm.procChip.status" :size="12" class="shrink-0" />
              <span class="min-w-0 truncate" :class="vm.procChip.kind === 'exited' || vm.procChip.kind === 'error' ? '@max-[460px]:sr-only' : 'sr-only'">{{ vm.procChip.label }}</span>
            </span>
          </Transition>
        </span>
        <span class="grid min-w-5 shrink-[1000] justify-items-end empty:hidden *:[grid-area:1/1]" data-pane-chip data-pane-peer-cell>
          <Transition name="ccm-fade">
            <button
              v-if="vm.peer && !vm.peerBadge"
              :key="`p:${vm.peer.kind}:${vm.peer.dir}:${vm.peer.text}`"
              type="button"
              class="inline-flex h-5 max-w-full min-w-5 cursor-pointer items-center justify-center gap-1 rounded-inner px-1 text-2xs font-medium whitespace-nowrap text-ink transition-colors duration-(--ccm-dur-fast) ease-out-quint hover:bg-fill disabled:cursor-default disabled:hover:bg-transparent"
              :disabled="!vm.peer.other"
              :title="vm.peerTip"
              :aria-label="vm.peerAria"
              :data-pane-peer="vm.peer.dir"
              :data-peer-kind="vm.peer.kind"
              data-no-drag
              @click="vm.info.goToPeer(vm.peer.other)"
            >
              <component :is="vm.peer.glyph" :size="12" class="shrink-0" :class="vm.peer.tone" aria-hidden="true" />
              <span class="max-w-[17ch] min-w-0 truncate @max-[720px]:hidden" data-pane-peer-text>{{ vm.peer.text }}</span>
            </button>
            <span
              v-else-if="vm.coordinating && !vm.peerBadge"
              key="coordinating"
              role="img"
              class="inline-flex h-5 min-w-5 items-center justify-center text-ink-faint"
              :title="vm.peerTip || vm.coordinating.label"
              :aria-label="vm.coordinating.label"
              :data-pane-coordinating="vm.coordinating.n"
            >
              <Network :size="12" aria-hidden="true" />
            </span>
          </Transition>
        </span>
        <span class="grid min-w-0 shrink justify-items-end empty:hidden *:[grid-area:1/1]" data-pane-chip data-dev-chip-cell>
          <Transition name="ccm-fade">
            <button
              v-if="vm.devChipUrl"
              :key="vm.devChipUrl"
              type="button"
              class="inline-flex h-5 max-w-full min-w-5 cursor-pointer items-center gap-1 rounded-inner bg-accent-soft px-1.5 text-2xs font-medium whitespace-nowrap text-accent-ink transition-colors duration-(--ccm-dur-fast) ease-out-quint hover:text-ink"
              :title="t('workspace.devServer.chip', { host: devUrlLabel(vm.devChipUrl) })"
              :aria-label="t('workspace.devServer.chip', { host: devUrlLabel(vm.devChipUrl) })"
              data-dev-chip
              data-no-drag
              @click="emit('openLink', { kind: 'url', url: vm.devChipUrl }, {})"
            >
              <Globe :size="12" class="shrink-0" aria-hidden="true" />
              <span class="min-w-0 truncate tabular-nums @max-[520px]:sr-only">{{ devUrlLabel(vm.devChipUrl) }}</span>
              <ArrowUpRight :size="12" class="shrink-0" aria-hidden="true" />
            </button>
          </Transition>
        </span>
        <OverlapChip v-if="vm.cwd && vm.preset !== 'shell'" :cwd="vm.cwd" :branch="vm.branch" :compact="vm.isNext" data-pane-chip />
        <AgentStatusChip v-if="vm.workflowStatus && !(vm.isNext && vm.sessionChip)" :status="vm.workflowStatus" data-pane-chip />
        <LimitResumeChip v-if="!vm.isShell && pane.state === 'running'" :pane-key="pane.key" :hit="vm.limitHit" data-pane-chip />
        <span v-if="!vm.isShell" class="hidden"><PromptQueueButton ref="queueButton" :pane-key="pane.key" :can-fill="vm.canFillQueue" @fill="emit('fill')" /></span>
        <PaneMore ref="more" class="@max-[300px]:min-w-6 @max-[300px]:px-1" :entries="vm.moreEntries" :label="t('workspace.paneHead.more')" @pick="(id, anchor) => emit('pick', id, anchor)" />
        <PaneControls
          ref="controls"
          :zoomable="multi"
          :zoomed="zoomed"
          :hidden-count="hiddenCount"
          :hidden-label="vm.hiddenLabel"
          :hidden-news="!!vm.hiddenNews"
          :zoom-label="zoomLabel"
          :split-shown="!vm.demoted.includes('split')"
          :split-label="t('workspace.splitPane')"
          :close-label="t('workspace.close')"
          :current="pane.preset"
          :reveal="vm.isNext ? REVEAL : ''"
          :tour="focused"
          :fallback="more?.button ?? null"
          @zoom="emit('zoom')"
          @split="(c) => emit('split', c)"
          @close="emit('close')"
        />
      </div>
    </component>
  </Teleport>
</template>
