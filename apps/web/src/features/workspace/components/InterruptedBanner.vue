<script setup lang="ts">
import { computed, defineAsyncComponent } from 'vue'
import { useI18n } from 'vue-i18n'
import { TriangleAlert, X } from 'lucide-vue-next'
import { dismissInterrupted, interrupted, interruptedOpen } from '../composables/useInterrupted'

const InterruptedDialog = defineAsyncComponent(() => import('./InterruptedDialog.vue'))

const { t } = useI18n()
const count = computed(() => interrupted.value?.panes.length ?? 0)
</script>

<template>
  <div v-if="count" class="flex shrink-0 items-center gap-2 rounded-control bg-surface px-3 py-1.5 text-xs shadow-card" role="status" data-interrupted-banner>
    <TriangleAlert :size="14" class="shrink-0 text-warning" aria-hidden="true" />
    <p class="min-w-0 flex-1 truncate text-ink" :title="t('interruptedF5.bannerHint')">{{ t('interruptedF5.banner', { n: count }, count) }}</p>
    <button type="button" class="ccm-btn h-7 text-xs" data-interrupted-review @click="interruptedOpen = true">{{ t('interruptedF5.review') }}</button>
    <button type="button" class="ccm-btn-plain shrink-0" :title="t('interruptedF5.dismiss')" :aria-label="t('interruptedF5.dismiss')" data-interrupted-dismiss @click="dismissInterrupted">
      <X :size="14" aria-hidden="true" />
    </button>
  </div>
  <InterruptedDialog v-if="interruptedOpen && count" />
</template>
