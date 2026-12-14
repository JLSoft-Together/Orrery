<script setup lang="ts">
import { computed, inject } from 'vue'
import { useI18n } from 'vue-i18n'
import EmptyPanesArt from '../../../../core/components/illustrations/EmptyPanesArt.vue'
import PaletteHint from '../../../next/components/PaletteHint.vue'
import { restoreMode, uncleanExit } from '../../lib/workspaceRestore'
import { WS_VIEW } from '../../composables/view/useWorkspaceView'
import LaunchPicker from '../LaunchPicker.vue'
import ProjectSets from '../ProjectSets.vue'
import RestorePicker from '../RestorePicker.vue'

const { t } = useI18n()
const { workspace, isNext, launch, restoreLast, emptyPicker, openBrowserTab, openFileTab } = inject(WS_VIEW)!

const lastSummary = computed(() => {
  const snap = workspace.last
  if (!snap) return null
  return {
    tabs: snap.tabs.length,
    panes: snap.panes.length,
    agents: snap.panes.filter((p) => p.resume).length,
  }
})
</script>

<template>
<div class="ccm-scroll flex min-h-0 flex-1 flex-col items-center overflow-y-auto py-6">
  <div class="my-auto flex w-full max-w-[400px] flex-col gap-3">
    <div class="flex flex-col items-center gap-1 px-1 text-center" data-ws-empty>
      <div class="hidden text-accent-ink [@media(min-height:520px)]:block"><EmptyPanesArt /></div>
      <h2 class="text-base font-semibold text-ink">{{ t('v115empty.panes.title') }}</h2>
      <p class="text-sm text-ink-muted" :class="isNext ? '' : 'mt-1'">{{ isNext ? t('v107gon.tabs.empty') : t('workspace.empty.body') }}</p>
      <button type="button" class="ccm-btn ccm-btn-primary mt-2" data-ws-empty-new @click="launch(undefined)">{{ t('v115empty.panes.action') }}</button>
      <PaletteHint variant="line" class="mt-1" data-ws-empty-palette />
    </div>
    <RestorePicker
      v-if="lastSummary && restoreMode !== 'off'"
      :projects="workspace.lastProjects"
      :tabs="lastSummary.tabs"
      :agents="lastSummary.agents"
      :unclean="uncleanExit"
      :at="workspace.last?.at"
      @restore="restoreLast"
      @dismiss="workspace.dismissLast()"
    />
    <ProjectSets />
    <div class="ccm-group p-2">
      <LaunchPicker ref="emptyPicker" data-tour="ws-new" @launch="launch" @browser="openBrowserTab" @open-file="openFileTab" />
    </div>
  </div>
</div>
</template>
