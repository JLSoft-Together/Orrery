<script setup lang="ts">
import { computed, defineAsyncComponent, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleStop, Rocket } from 'lucide-vue-next'
import { useRunStore } from '../stores/run'
import { hasReleaseBuild, liveRelease } from '../lib/releaseBuild'

const ReleaseToolsDialog = defineAsyncComponent(() => import('./ReleaseToolsDialog.vue'))
const props = defineProps<{ root: string }>()
const { t } = useI18n()
const run = useRunStore()
const open = ref(false)
const opened = ref(false)
const live = computed(() => liveRelease(run.sessionsFor(props.root)))

function show(): void {
  opened.value = true
  open.value = true
}
</script>

<template>
  <template v-if="hasReleaseBuild">
    <button v-if="live" type="button" class="ccm-btn-plain shrink-0 text-st-error" :title="t('releaseTools.stopTitle')" :aria-label="t('releaseTools.stopTitle')" data-release-stop-head @click="run.stop(live.id, root)">
      <CircleStop :size="14" aria-hidden="true" />
      <span class="hidden text-xs @2xl:inline">{{ t('releaseTools.stop') }}</span>
    </button>
    <button type="button" class="ccm-btn-plain shrink-0" :title="t('releaseTools.buttonTitle')" :aria-label="t('releaseTools.buttonTitle')" data-release-open @click="show">
      <Rocket :size="14" aria-hidden="true" />
      <span class="hidden text-xs @2xl:inline">{{ t('releaseTools.button') }}</span>
    </button>
    <ReleaseToolsDialog v-if="opened" :open="open" :root="root" @close="open = false" />
  </template>
</template>
