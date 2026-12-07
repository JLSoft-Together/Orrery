<script setup lang="ts">
import { computed, inject } from 'vue'
import type { SearchQuery } from '../../../../core/lib/preview'
import { withViewTransition } from '../../../../core/lib/motion'
import ChangesPane from '../../../git/components/ChangesPane.vue'
import LogPane from '../../../git/components/log/LogPane.vue'
import FilePane from '../../../files/components/FilePane.vue'
import RunPane from '../../../run/components/RunPane.vue'
import { workCwd, type Pane } from '../../stores/workspace'
import { WS_VIEW } from '../../composables/view/useWorkspaceView'
import BrowserPane from '../BrowserPane.vue'
import ViewPaneControls from '../ViewPaneControls.vue'

defineProps<{ pane: Pane }>()

const ctx = inject(WS_VIEW)!
const { workspace, isNext, multiPane, tabBoxes, paneStyle, isZoomed, hiddenOf, paneDim, toggleZoom, mouseSplit, mouseClose, mouseFocus, insertFromBrowser, showSearch } = ctx
const visible = computed(() => ctx.props.visible)
</script>

<template>
<div
  v-show="tabBoxes.has(pane.key)"
  class="ccm-pane-ring absolute flex min-h-0 min-w-0 flex-col rounded-card transition-[outline-color,opacity] duration-(--ccm-dur-base) ease-out-quint"
  :class="multiPane ? (pane.key === workspace.activeKey ? 'ccm-pane-active' : 'ccm-pane-idle') : ''"
  :style="[tabBoxes.has(pane.key) ? paneStyle(pane.key) : {}, visible && tabBoxes.has(pane.key) ? { viewTransitionName: `ccm-pane-${pane.key}`, viewTransitionClass: 'ccm-pane' } : {}]"
  :data-pane="pane.key"
  :data-kind="pane.kind"
  :data-next-pane-card="isNext || undefined"
  @pointerdown="mouseFocus(pane.key)"
  @focusin="workspace.activate(pane.key)"
>
  <BrowserPane
    v-if="pane.kind === 'browser'"
    class="min-h-0 flex-1"
    :pane-key="pane.key"
    :url="pane.url ?? ''"
    :cwd="workCwd(pane) ?? workspace.recentDirs[0]"
    :active="visible && tabBoxes.has(pane.key)"
    @navigate="(url) => workspace.update(pane.key, { url })"
    @title="(title) => workspace.update(pane.key, { title })"
    @favicon="(favicon) => workspace.update(pane.key, { favicon })"
    @insert-text="(text, image) => insertFromBrowser(pane.key, text, image)"
    @insert-image="insertFromBrowser(pane.key, null)"
  >
    <template #toolbar-end>
      <ViewPaneControls
        :movable="multiPane"
        :zoomable="multiPane || isZoomed(pane.key)"
        :zoomed="isZoomed(pane.key)"
        :hidden-count="hiddenOf(pane.key)"
        @zoom="toggleZoom(pane.key)"
        @split="(choice) => mouseSplit(choice, pane.key)"
        @close="mouseClose(pane.key)"
      />
    </template>
  </BrowserPane>
  <FilePane
    v-else-if="pane.kind === 'file'"
    class="min-h-0 flex-1"
    :pane-key="pane.key"
    :path="pane.path!"
    :line="pane.line"
    :active="visible && tabBoxes.has(pane.key)"
    @open="(path) => workspace.openFile(path, undefined, { cwd: pane.cwd })"
    @show-diff="(root, path) => withViewTransition(() => workspace.openChanges(root, { select: path, split: { key: pane.key, dir: 'row' } }))"
    @search="(q: SearchQuery) => void showSearch(q)"
    @show-commit="(root, hash) => withViewTransition(() => workspace.openLog(root, { select: hash, split: { key: pane.key, dir: 'row' } }))"
  >
    <template #end>
      <ViewPaneControls
        :movable="multiPane"
        :zoomable="multiPane || isZoomed(pane.key)"
        :zoomed="isZoomed(pane.key)"
        :hidden-count="hiddenOf(pane.key)"
        @zoom="toggleZoom(pane.key)"
        @split="(choice) => mouseSplit(choice, pane.key)"
        @close="mouseClose(pane.key)"
      />
    </template>
  </FilePane>
  <LogPane
    v-else-if="pane.kind === 'log'"
    class="min-h-0 flex-1"
    :pane-key="pane.key"
    :cwd="pane.cwd!"
    :select="pane.select"
    :active="visible && tabBoxes.has(pane.key)"
    @selected="workspace.update(pane.key, { select: undefined })"
    @root="(root) => workspace.update(pane.key, { root })"
    @open="(path, line) => workspace.openFile(path, line, { cwd: pane.root ?? pane.cwd })"
  >
    <template #end>
      <ViewPaneControls
        :movable="multiPane"
        :zoomable="multiPane || isZoomed(pane.key)"
        :zoomed="isZoomed(pane.key)"
        :hidden-count="hiddenOf(pane.key)"
        @zoom="toggleZoom(pane.key)"
        @split="(choice) => mouseSplit(choice, pane.key)"
        @close="mouseClose(pane.key)"
      />
    </template>
  </LogPane>
  <RunPane
    v-else-if="pane.kind === 'run'"
    class="min-h-0 flex-1"
    :pane-key="pane.key"
    :root="pane.cwd!"
    :active="visible && tabBoxes.has(pane.key)"
    @open="(path, line) => workspace.openFile(path, line, { cwd: pane.cwd, split: { key: pane.key, dir: 'row' } })"
    @open-agent="withViewTransition(() => workspace.split(pane.key, 'row', { kind: 'term', preset: 'claude' }))"
  >
    <template #end>
      <ViewPaneControls
        :movable="multiPane"
        :zoomable="multiPane || isZoomed(pane.key)"
        :zoomed="isZoomed(pane.key)"
        :hidden-count="hiddenOf(pane.key)"
        @zoom="toggleZoom(pane.key)"
        @split="(choice) => mouseSplit(choice, pane.key)"
        @close="mouseClose(pane.key)"
      />
    </template>
  </RunPane>
  <ChangesPane
    v-else
    class="min-h-0 flex-1"
    :pane-key="pane.key"
    :cwd="pane.cwd!"
    :select="pane.select"
    :session-filter="pane.sessionFilter"
    :active="visible && tabBoxes.has(pane.key)"
    @selected="workspace.update(pane.key, { select: undefined })"
    @filter="(session) => workspace.update(pane.key, { sessionFilter: session ?? undefined })"
    @open="(path, line) => workspace.openFile(path, line, { cwd: pane.root ?? pane.cwd })"
    @count="(count) => workspace.update(pane.key, { count })"
    @root="(root) => workspace.update(pane.key, { root })"
    @log="(root) => withViewTransition(() => workspace.openLog(root, { split: { key: pane.key, dir: 'row' } }))"
  >
    <template #end>
      <ViewPaneControls
        :movable="multiPane"
        :zoomable="multiPane || isZoomed(pane.key)"
        :zoomed="isZoomed(pane.key)"
        :hidden-count="hiddenOf(pane.key)"
        @zoom="toggleZoom(pane.key)"
        @split="(choice) => mouseSplit(choice, pane.key)"
        @close="mouseClose(pane.key)"
      />
    </template>
  </ChangesPane>
  <Transition
    enter-active-class="transition-opacity duration-(--ccm-dur-base) ease-out-quint"
    enter-from-class="opacity-0"
    leave-active-class="transition-opacity duration-(--ccm-dur-base) ease-out-quint"
    leave-to-class="opacity-0"
  >
    <div v-if="paneDim(pane.key)" class="pointer-events-none absolute inset-0 z-10 rounded-card bg-canvas/45" aria-hidden="true" data-pane-dim />
  </Transition>
</div>
</template>
