<script setup lang="ts">
import { computed } from 'vue'
import { TrendingUp } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { burnLabel, ETA_MIN_SPAN_MIN, etaSummaryOf, type EtaInput } from '../lib/quotaEta'
import { resetRelative } from '../lib/quotaBar'

const props = defineProps<{ five: EtaInput | null; seven: EtaInput | null; nowMs: number }>()

const { t } = useI18n()
const sum = computed(() => etaSummaryOf(props.five, props.seven, props.nowMs))
const etaText = computed(() =>
  sum.value.etaMs === null
    ? ''
    : resetRelative(props.nowMs + sum.value.etaMs, props.nowMs, {
        d: t('v105.quota.unitD'),
        h: t('v105.quota.unitH'),
        min: t('v105.quota.unitMin'),
        lessThanMin: t('v105.quota.lessThanMin'),
      }) || t('v105.quota.lessThanMin'),
)
</script>

<template>
  <div v-if="props.five || props.seven" class="flex flex-col gap-0.5 text-2xs" data-quota-eta-lines>
    <span v-if="sum.noData" class="text-ink-faint" data-quota-eta-nodata>{{ t('v117.quota.etaNoData', { n: ETA_MIN_SPAN_MIN }) }}</span>
    <template v-else>
      <span v-if="sum.perHour !== null" class="flex items-baseline justify-between gap-2 tabular-nums" data-quota-burn>
        <span class="text-ink-muted">{{ t('v117.quota.burn') }}</span>
        <b class="font-semibold">{{ t('v117.quota.burnValue', { rate: burnLabel(sum.perHour) }) }}</b>
      </span>
      <span v-if="sum.etaMs !== null" class="flex items-baseline justify-between gap-2 tabular-nums" data-quota-eta>
        <span class="text-ink-muted">{{ t('v117.quota.eta') }}</span>
        <b class="inline-flex items-center gap-1 font-semibold text-warning"><TrendingUp :size="11" aria-hidden="true" />~{{ etaText }}</b>
      </span>
    </template>
  </div>
</template>
