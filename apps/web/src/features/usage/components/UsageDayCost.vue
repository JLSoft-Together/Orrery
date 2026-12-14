<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { formatCost } from '../../../core/lib/format'
import { useHistoryStore } from '../../history'
import { reportedDayCost } from '../../workspace/lib/sessionChip'
import { useUsageStore } from '../stores/usage'

const { t, locale } = useI18n()
const usage = useUsageStore()
const history = useHistoryStore()

const estimate = computed(() => (usage.todayCost > 0 ? formatCost(usage.todayCost, locale.value) : null))
const reported = computed(() => (history.loaded ? reportedDayCost(history.sessions, usage.today) : null))
</script>

<template>
  <div class="mist-card rounded-card bg-surface px-4 py-3 shadow-card" data-usage-day-cost>
    <h3 class="text-sm font-semibold">{{ t('dayCostV121.title') }}</h3>
    <ul class="mt-1 space-y-0.5 text-xs text-ink-muted">
      <li v-if="estimate">{{ t('dayCostV121.estimate', { value: estimate }) }}</li>
      <li v-if="reported && reported.priced > 0">{{ t('dayCostV121.reported', { value: formatCost(reported.usd, locale), n: reported.priced, total: reported.total }) }}</li>
      <li v-if="!estimate && !(reported && reported.priced > 0)">{{ t('dayCostV121.none') }}</li>
    </ul>
  </div>
</template>
