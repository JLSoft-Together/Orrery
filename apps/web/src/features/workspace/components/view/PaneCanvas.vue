<script setup lang="ts">
import { computed, inject, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import DropOverlay from '../../../next/components/canvas/DropOverlay.vue'
import FileDropLayer from '../../../next/components/canvas/FileDropLayer.vue'
import { ratioLabel } from '../../lib/layoutSnap'
import { isTerm, workCwd } from '../../stores/workspace'
import { WS_VIEW } from '../../composables/view/useWorkspaceView'
import TermPane from '../TermPane.vue'
import SleepCard from '../SleepCard.vue'
import { useSleepStore } from '../../stores/sleep'
import GroupFrames from './GroupFrames.vue'
import ViewerPane from './ViewerPane.vue'

const { t } = useI18n()
const ctx = inject(WS_VIEW)!
const {
  workspace,
  isNext,
  canvas,
  groupFramesRef,
  groupFrames,
  groupAdd,
  groupAddProject,
  groupToTab,
  groupClose,
  groupFocus,
  groupUnfold,
  groupRename,
  showGroupMenu,
  startExternalDrag,
  tabBoxes,
  paneStyle,
  multiPane,
  isZoomed,
  hiddenOf,
  paneDim,
  paneFrame,
  toggleZoom,
  mouseSplit,
  mouseClose,
  openLink,
  openScripts,
  tabDividers,
  divStyle,
  dividerLive,
  startDrag,
  onDividerKey,
  onDividerDblClick,
  dragSource,
  dragVeil,
  dropPreview,
  nextDropLabel,
  nextLayout,
} = ctx
const visible = computed(() => ctx.props.visible)
const sleep = useSleepStore()
watch(
  () => workspace.activeKey,
  (key) => {
    if (key) sleep.wake([key])
  },
)
</script>

<template>
<div v-show="workspace.tabs.length" ref="canvas" class="relative min-h-0 flex-1">
  <GroupFrames
    ref="groupFramesRef"
    :frames="groupFrames"
    @add="groupAdd"
    @add-project="groupAddProject"
    @to-tab="(p) => groupToTab(p, groupFrames.find((f) => f.project === p)?.name ?? p)"
    @close="groupClose"
    @focus="groupFocus"
    @unfold="groupUnfold"
    @rename="groupRename"
    @menu="showGroupMenu"
    @grab="(e, f, el) => workspace.activeTab && startExternalDrag(e, { kind: 'group', key: f.project, tab: workspace.activeTab.key, name: f.name }, el)"
  />
  <template v-for="pane in workspace.panes" :key="pane.key">
    <SleepCard
      v-if="isTerm(pane) && sleep.isAsleep(pane.key)"
      v-show="tabBoxes.has(pane.key)"
      class="absolute"
      :style="tabBoxes.has(pane.key) ? paneStyle(pane.key) : undefined"
      :pane="pane"
    />
    <TermPane
      v-else-if="isTerm(pane)"
      v-show="tabBoxes.has(pane.key)"
      class="absolute"
      :style="tabBoxes.has(pane.key) ? paneStyle(pane.key) : undefined"
      :pane="pane"
      :visible="visible && tabBoxes.has(pane.key)"
      :focused="pane.key === workspace.activeKey"
      :multi="multiPane"
      :zoomed="isZoomed(pane.key)"
      :hidden-count="hiddenOf(pane.key)"
      :dim="paneDim(pane.key)"
      :grouped="paneFrame.has(pane.key)"
      @zoom="toggleZoom(pane.key)"
      @split="(choice) => mouseSplit(choice, pane.key)"
      @close="mouseClose(pane.key)"
      @open-link="(target, opts) => openLink(pane, target, opts)"
      @scripts="openScripts([workCwd(pane)!])"
    />
    <!-- Viewer panes carry their own toolbar; the wrapper only places, focuses and rings them. -->
    <ViewerPane v-else :pane="pane" />
  </template>
  <div
    v-for="d in tabDividers"
    :key="`${workspace.activeTab?.key}:${d.path}`"
    class="group/div absolute z-10 flex touch-none items-center justify-center outline-none ccm-focus"
    :class="d.dir === 'row' ? 'cursor-col-resize' : 'cursor-row-resize'"
    :style="divStyle(d)"
    role="separator"
    tabindex="0"
    :aria-orientation="d.dir === 'row' ? 'vertical' : 'horizontal'"
    :aria-valuenow="Math.round(d.ratio * 100)"
    aria-valuemin="15"
    aria-valuemax="85"
    :aria-label="t('workspace.resize')"
    :title="isNext ? t('mist.drag.divider.hint') : undefined"
    :data-split-divider="isNext ? d.dir : undefined"
    :data-dragging="isNext && dividerLive === d.path ? '' : undefined"
    @pointerdown.prevent="startDrag(d, $event)"
    @keydown="onDividerKey(d, $event)"
    @dblclick="onDividerDblClick(d)"
  >
    <span
      class="rounded-full bg-transparent transition-colors duration-(--ccm-dur-fast) group-hover/div:bg-accent group-focus-visible/div:bg-accent group-active/div:bg-accent"
      :class="d.dir === 'row' ? 'h-full w-0.5' : 'h-0.5 w-full'"
    />
    <span v-if="isNext" class="mist-div-grip" aria-hidden="true"><i /><i /><i /></span>
    <span v-if="isNext && dividerLive === d.path" class="mist-div-ratio" aria-hidden="true" data-divider-ratio>{{ ratioLabel(d.ratio) }}</span>
  </div>
  <!-- While a pane or tab is dragged: dividers, webviews and terminals stay out of the way. -->
  <div v-if="dragSource" class="absolute inset-0 z-20 cursor-grabbing" aria-hidden="true" />
  <div v-if="dragVeil" class="mist-drag-veil absolute z-[25]" :style="paneStyle(dragVeil)" aria-hidden="true" data-drag-veil>
    <span>{{ t('mist.drag.dragging') }}</span>
  </div>
  <DropOverlay v-if="isNext" :preview="dropPreview" :label="nextDropLabel" compass />
  <FileDropLayer v-if="isNext" :canvas="canvas" :enabled="visible" @drop="nextLayout.dropFile" />
  <div
    v-if="dropPreview && !isNext"
    class="pointer-events-none absolute z-30 rounded-card border-2 border-accent bg-accent-soft motion-safe:transition-[left,top,width,height] motion-safe:duration-(--ccm-dur-fast)"
    :style="{ left: `${dropPreview.left}px`, top: `${dropPreview.top}px`, width: `${dropPreview.width}px`, height: `${dropPreview.height}px` }"
    aria-hidden="true"
    data-drop-preview
    :data-edge="dropPreview.edge ?? 'swap'"
  />
</div>
</template>
