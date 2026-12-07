<script setup lang="ts">
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { ChevronRight } from 'lucide-vue-next'
import InfoHint from '../../../core/components/InfoHint.vue'
import TimelineChart from './TimelineChart.vue'
import HeatmapChart from './HeatmapChart.vue'
import ToolStatsCard from './ToolStatsCard.vue'

const { t } = useI18n()
const KEY = 'ccm.history.statsOpen'

function readOpen(): boolean {
  try {
    return localStorage.getItem(KEY) === '1'
  } catch {
    return false
  }
}

const open = ref(readOpen())
watch(open, (v) => {
  try {
    localStorage.setItem(KEY, v ? '1' : '0')
  } catch {
    return
  }
})
</script>

<template>
  <section class="mt-6 border-t border-line pt-3" data-history-stats>
    <button
      type="button"
      class="ccm-btn-plain inline-flex h-8 items-center gap-1.5 px-1.5! text-sm font-semibold"
      :aria-expanded="open"
      aria-controls="history-stats-body"
      data-history-stats-toggle
      @click="open = !open"
    >
      <ChevronRight :size="14" class="transition-transform duration-(--ccm-dur-fast)" :class="open ? 'rotate-90' : ''" aria-hidden="true" />
      {{ t('historyV117.statsOpen') }}
      <span v-if="!open" class="text-xs font-normal text-ink-faint">{{ t('historyV117.statsCollapsed') }}</span>
    </button>
    <div v-if="open" id="history-stats-body">
      <section aria-labelledby="timeline-title" class="mist-section mt-3">
        <TimelineChart />
      </section>
      <section aria-labelledby="heatmap-title" class="mist-section mt-6 border-t border-line pt-5">
        <h3 id="heatmap-title" class="mb-3 inline-flex items-center gap-1 font-semibold">{{ t('history.heatmap.title') }}<InfoHint :text="t('history.heatmap.hint')" :what="t('history.heatmap.title')" /></h3>
        <HeatmapChart />
      </section>
      <section aria-labelledby="toolstats-title" class="mist-section mt-6 border-t border-line pt-5">
        <h3 id="toolstats-title" class="font-semibold">{{ t('toolStats.title') }}</h3>
        <p class="mb-3 text-xs text-ink-muted">{{ t('toolStats.hint') }}</p>
        <ToolStatsCard />
      </section>
    </div>
  </section>
</template>
