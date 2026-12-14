<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { X } from 'lucide-vue-next'
import { baseName, duration, formatCost } from '../../../core/lib/format'
import { filterByOrigin } from '../../../core/lib/sessionOrigin'
import { useOriginFilterStore } from '../../../core/stores/originFilter'
import { useConnectionStore } from '../../../app/stores/connection'
import { useHistoryStore } from '../../history'
import ToggleSwitch from '../../../core/components/ToggleSwitch.vue'
import { cellKey, cellLabel, rhythmGrid, rhythmLevel } from '../lib/rhythm'

const { t, tm, locale } = useI18n()
const history = useHistoryStore()
const connection = useConnectionStore()
const origin = useOriginFilterStore()

const hideShort = ref(true)
const picked = ref<{ weekday: number; hour: number } | null>(null)

onMounted(() => connection.loadHistory())

const records = computed(() => filterByOrigin(history.sessions, origin.usage, origin.purgedBefore))
const grid = computed(() => rhythmGrid(records.value, hideShort.value))
watch([() => origin.usage, hideShort], () => (picked.value = null))

const weekdays = computed(() => {
  const days = (tm('clock.days') as string[]).map(String)
  return [...days.slice(1), days[0]!]
})
const hourFmt = computed(() => new Intl.DateTimeFormat(locale.value, { hour: 'numeric', hour12: false }))
const hourLabel = (h: number): string => hourFmt.value.format(new Date(2000, 0, 1, h))
const LEVEL = ['bg-fill', 'ccm-rhythm-1', 'ccm-rhythm-2', 'ccm-rhythm-3', 'ccm-rhythm-4'] as const
const cellTitle = (weekday: number, hour: number, n: number): string => t('rhythmV121.cell', { day: weekdays.value[weekday], hour: hourLabel(hour), n }, n)

const peakText = computed(() => (grid.value.peakHour === null ? '' : t('rhythmV121.peak', { hour: hourLabel(grid.value.peakHour) })))
const peakCellText = computed(() => {
  const p = grid.value.peakCell
  return p ? t('rhythmV121.peakCell', { day: weekdays.value[p.weekday], hour: hourLabel(p.hour), n: grid.value.max }) : ''
})

const dateFmt = computed(() => new Intl.DateTimeFormat(locale.value, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', hour12: false }))
const list = computed(() => {
  const p = picked.value
  if (!p) return []
  return grid.value.cells[cellKey(p.weekday, p.hour)]!.map((s) => ({
    ...s,
    when: dateFmt.value.format(s.startedAt),
    ran: duration(new Date(0).toISOString(), s.durationMs) ?? '-',
    work: s.workingMs ? duration(new Date(0).toISOString(), s.workingMs) : null,
    cost: s.costUsd !== undefined ? formatCost(s.costUsd, locale.value) : t('rhythmV121.noCost'),
    project: s.cwd ? baseName(s.cwd) : '',
  }))
})
const listTitle = computed(() => (picked.value ? t('rhythmV121.listTitle', { day: weekdays.value[picked.value.weekday], hour: hourLabel(picked.value.hour) }) : ''))

function pick(weekday: number, hour: number): void {
  const p = picked.value
  picked.value = p && p.weekday === weekday && p.hour === hour ? null : { weekday, hour }
}
const isPicked = (weekday: number, hour: number): boolean => picked.value?.weekday === weekday && picked.value.hour === hour
</script>

<template>
  <section class="mist-card mt-4 rounded-card bg-surface p-4 shadow-card sm:p-5" aria-labelledby="rhythm-title" data-usage-rhythm>
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h3 id="rhythm-title" class="font-semibold">{{ t('rhythmV121.title') }}</h3>
      <ToggleSwitch v-model="hideShort" :label="t('rhythmV121.hideShort')" :info="t('rhythmV121.hideShortInfo', { n: grid.hidden })" class="max-w-full" data-rhythm-hide-short />
    </div>

    <p v-if="!history.loaded" class="mt-3 text-xs text-ink-muted" role="status">{{ t('rhythmV121.loading') }}</p>
    <p v-else-if="!grid.total" class="mt-3 text-xs text-ink-muted">{{ t('rhythmV121.empty') }}</p>
    <template v-else>
      <div class="ccm-scroll mt-3 overflow-x-auto">
        <table class="border-separate border-spacing-[3px] text-2xs text-ink-faint" :aria-label="t('rhythmV121.gridLabel')">
          <thead>
            <tr>
              <th scope="col" class="w-8" />
              <th v-for="h in 24" :key="h" scope="col" class="w-5 text-center font-normal">{{ (h - 1) % 3 === 0 ? hourLabel(h - 1) : '' }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(row, d) in grid.counts" :key="d">
              <th scope="row" class="pr-1 text-left font-normal">{{ weekdays[d] }}</th>
              <td v-for="(n, h) in row" :key="h" class="p-0">
                <button
                  type="button"
                  class="flex size-5 cursor-pointer items-center justify-center rounded-[3px] p-0 text-2xs tabular-nums outline-offset-1"
                  :class="[LEVEL[rhythmLevel(n, grid.max)], rhythmLevel(n, grid.max) >= 3 ? 'text-on-accent' : 'text-ink', isPicked(d, h) ? 'outline-2 outline-ink' : '']"
                  :title="cellTitle(d, h, n)"
                  :aria-label="cellTitle(d, h, n)"
                  :aria-pressed="isPicked(d, h)"
                  :disabled="n === 0"
                  @click="pick(d, h)"
                >
                  {{ cellLabel(n) }}
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-2xs text-ink-muted">
        <span class="font-medium text-ink" data-rhythm-peak>{{ peakText }}</span>
        <span>{{ peakCellText }}</span>
        <span class="flex items-center gap-1" role="img" :aria-label="`${t('rhythmV121.legend')}: ${t('rhythmV121.zero')}, ${t('rhythmV121.less')}, ${t('rhythmV121.more')}`">
          {{ t('rhythmV121.legend') }}: {{ t('rhythmV121.less') }}
          <span v-for="l in 5" :key="l" class="inline-flex size-4 items-center justify-center rounded-[3px] text-2xs tabular-nums" :class="[LEVEL[l - 1], l >= 4 ? 'text-on-accent' : 'text-ink']" aria-hidden="true">{{ l - 1 === 0 ? '0' : l - 1 }}</span>
          {{ t('rhythmV121.more') }}
        </span>
      </div>
      <p class="mt-1 text-2xs text-ink-faint">{{ t('rhythmV121.tzNote') }}<template v-if="grid.skipped"> {{ t('rhythmV121.skipped', { n: grid.skipped }) }}</template></p>

      <div class="mt-4 border-t border-line pt-3" aria-live="polite">
        <p v-if="!picked" class="text-xs text-ink-muted">{{ t('rhythmV121.pick') }}</p>
        <template v-else>
          <div class="flex items-center justify-between gap-2">
            <h4 class="text-sm font-medium">{{ listTitle }}</h4>
            <button type="button" class="ccm-btn h-6 gap-1 px-2 text-xs" @click="picked = null"><X :size="12" aria-hidden="true" />{{ t('rhythmV121.cleared') }}</button>
          </div>
          <ul class="mt-2 divide-y divide-line text-sm" data-rhythm-list>
            <li v-for="s in list" :key="s.id" class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-0.5 py-1.5">
              <div class="min-w-0">
                <p class="truncate font-medium" :title="s.title">{{ s.title || t('rhythmV121.unnamed') }}</p>
                <p v-if="s.project" class="truncate font-mono text-2xs text-ink-faint" :title="s.cwd">{{ s.project }}</p>
              </div>
              <p class="shrink-0 text-xs text-ink-muted tabular">
                {{ s.when }}, {{ s.ran }}<template v-if="s.work">, {{ t('rhythmV121.worked', { d: s.work }) }}</template>, {{ s.cost }}
              </p>
            </li>
          </ul>
        </template>
      </div>
    </template>
  </section>
</template>

<style scoped>
.ccm-rhythm-1 {
  background: color-mix(in oklab, var(--ccm-accent) 25%, var(--ccm-fill));
}
.ccm-rhythm-2 {
  background: color-mix(in oklab, var(--ccm-accent) 50%, var(--ccm-fill));
}
.ccm-rhythm-3 {
  background: color-mix(in oklab, var(--ccm-accent) 75%, var(--ccm-fill));
}
.ccm-rhythm-4 {
  background: var(--ccm-accent);
}
</style>
