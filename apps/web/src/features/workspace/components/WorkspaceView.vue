<script setup lang="ts">
import { defineAsyncComponent, provide } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../core/lib/motion'
import ExplorerPanel from '../../files/components/ExplorerPanel.vue'
import SplitHint from '../../next/components/canvas/SplitHint.vue'
import WorkspaceSidebar from '../../rail/components/WorkspaceSidebar.vue'
import RailColumn from '../../rail/components/RailColumn.vue'
import { SIDE_MIN } from '../../rail/lib/sideWidth'
import { useWorkspaceView, WS_VIEW } from '../composables/view/useWorkspaceView'
import SideResizer from './SideResizer.vue'
import { RAIL_COLUMN_W, SIDE_NARROW } from './view/useSidePanels'
import PaneCanvas from './view/PaneCanvas.vue'
import StageList from './stage/StageList.vue'
import StageDropZone from './stage/StageDropZone.vue'
import WorkspaceEmpty from './view/WorkspaceEmpty.vue'
import WorkspaceOverlays from './view/WorkspaceOverlays.vue'
import WorkspaceTabBar from './view/WorkspaceTabBar.vue'
import InterruptedBanner from './InterruptedBanner.vue'

const DropTerminal = defineAsyncComponent(() => import('./DropTerminal.vue'))

/** The view is on screen: App hides it with v-show for other views and in compact mode. */
const props = defineProps<{ visible: boolean }>()

const { t } = useI18n()
const ctx = useWorkspaceView(props)
provide(WS_VIEW, ctx)
const {
  workspace,
  isNext,
  focusOn,
  stageOn,
  sidebarOpen,
  sideWidth,
  sideMax,
  sideDragging,
  explorerOpen,
  explorerWidth,
  explorerMax,
  explorerDragging,
  resizeSide,
  commitSide,
  resetSide,
  resizeExplorer,
  commitExplorer,
  resetExplorer,
  sideEvents,
  onDragDown,
  dragSource,
  nextLayout,
  dropMounted,
  dropOpen,
  dropCwd,
  explorerPanel,
  activeProject,
  activeFile,
  openFromExplorer,
  openSplitFromExplorer,
  onExplorerRenamed,
  onExplorerTrashed,
} = ctx
const { hint: splitHint } = nextLayout
</script>

<template>
  <main class="flex h-[calc(100dvh-var(--ccm-header-h,52px))] min-h-0 w-full" :class="isNext ? 'gap-(--ccm-gap-shell)' : 'gap-3 px-3 pt-2 pb-3 sm:px-4'" :data-ws-focus="focusOn || undefined">
    <aside
      v-if="(workspace.tabs.length || stageOn) && !focusOn"
      class="relative hidden shrink-0 flex-col gap-1.5 md:flex"
      :class="sideDragging ? 'select-none' : ''"
      :style="{ width: `${sidebarOpen ? sideWidth : RAIL_COLUMN_W}px` }"
      data-tour="ws-sidebar"
    >
      <RailColumn v-if="!sidebarOpen" v-on="sideEvents" />
      <StageList v-else-if="stageOn" class="min-h-0 flex-1" />
      <WorkspaceSidebar v-else class="min-h-0 flex-1" :narrow="sideWidth < SIDE_NARROW" v-on="sideEvents" />
      <SideResizer
        v-if="sidebarOpen"
        v-model:dragging="sideDragging"
        :width="sideWidth"
        :min="SIDE_MIN"
        :max="sideMax"
        :label="t('workspace.side.panel')"
        @resize="resizeSide"
        @commit="commitSide"
        @reset="resetSide"
      />
    </aside>
    <div
      class="relative flex min-h-0 min-w-0 flex-1 flex-col gap-(--ccm-gap-shell)"
      :class="[sideDragging || explorerDragging ? 'pointer-events-none' : '', dragSource ? 'cursor-grabbing select-none' : '']"
      @pointerdown="onDragDown"
    >
    <WorkspaceTabBar />
    <InterruptedBanner />

    <Transition name="ccm-fade">
      <WorkspaceEmpty v-if="!workspace.tabs.length" />
    </Transition>

    <SplitHint v-if="isNext && splitHint && workspace.tabs.length" :total="splitHint.total" :count="splitHint.keys.length" @split="nextLayout.splitHinted" @skip="nextLayout.skipHint" />
    <!-- Every pane lives here flat, placed by its box: splitting or switching tabs never remounts a terminal. -->
    <PaneCanvas />
    <StageDropZone v-if="stageOn" />
    <DropTerminal v-if="dropMounted" :open="dropOpen && visible" :cwd="dropCwd" @hide="dropOpen = false" />
    </div>
    <aside
      v-if="workspace.tabs.length && explorerOpen && !focusOn && !isNext"
      class="relative hidden shrink-0 flex-col md:flex"
      :class="explorerDragging ? 'select-none' : ''"
      :style="{ width: `${explorerWidth}px` }"
      data-explorer-panel
    >
      <div class="ccm-panel flex min-h-0 flex-1 flex-col rounded-card p-1.5">
        <ExplorerPanel ref="explorerPanel" :root="activeProject" :active-path="activeFile" :visible="visible" @open="openFromExplorer" @open-diff="(root, path) => withViewTransition(() => workspace.openChanges(root, { select: path }))" @open-log="(root) => withViewTransition(() => workspace.openLog(root))" @open-split="openSplitFromExplorer" @terminal="(dir) => withViewTransition(() => workspace.open('shell', dir))" @run="(dir) => withViewTransition(() => workspace.openRun(dir))" @renamed="onExplorerRenamed" @trashed="onExplorerTrashed" />
      </div>
      <SideResizer
        v-model:dragging="explorerDragging"
        edge="left"
        :width="explorerWidth"
        :min="SIDE_MIN"
        :max="explorerMax"
        :label="t('workspace.explorer.title')"
        @resize="resizeExplorer"
        @commit="commitExplorer"
        @reset="resetExplorer"
      />
    </aside>

    <WorkspaceOverlays />
  </main>
</template>

<style>
.ccm-tab-edge { background: var(--mono, var(--ccm-agent-claude)); }
.ccm-tab-edge[data-tone='0'] { --mono: var(--ccm-agent-claude); }
.ccm-tab-edge[data-tone='1'] { --mono: var(--ccm-agent-codex); }
.ccm-tab-edge[data-tone='2'] { --mono: var(--ccm-agent-browser); }
.ccm-tab-edge[data-tone='3'] { --mono: var(--ccm-agent-file); }
.ccm-tab-edge[data-tone='4'] { --mono: var(--ccm-success); }
.ccm-tab-edge[data-tone='5'] { --mono: var(--ccm-peer); }
.ccm-tab-edge[data-tone='6'] { --mono: var(--ccm-warning); }
.ccm-tab-edge[data-tone='7'] { --mono: var(--ccm-accent); }
</style>
