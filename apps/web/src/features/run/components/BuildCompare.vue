<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowDownRight, ArrowUpRight, ClipboardCopy, LoaderCircle, Minus, TriangleAlert, X } from 'lucide-vue-next'
import type { BuildCompareResult, BuildEntry, BuildMetricRow, BuildTrend } from '@ccm/shared'
import AppSelect from '../../../core/components/AppSelect.vue'
import { buildCompare, buildHistory, entryLabel, metricDelta, metricValue, worseFirst } from '../lib/buildCheck'

const props = defineProps<{ root: string }>()
const { t, locale } = useI18n()
const loading = ref(true)
const machine = ref('')
const entries = ref<BuildEntry[]>([])
const aId = ref('')
const bId = ref('')
const out = ref<Extract<BuildCompareResult, { ok: true }> | null>(null)
const error = ref<string | null>(null)
const detail = ref<BuildMetricRow | null>(null)
const copied = ref(false)
let gen = 0

const options = computed(() => entries.value.map((e) => ({ value: e.id, label: `${entryLabel(e)}, ${new Date(e.at).toLocaleString(locale.value)}` })))
const labels = computed(() => ({ yes: t('buildCompare.yes'), no: t('buildCompare.no'), status: { ok: t('buildCheck.status.ok'), warn: t('buildCheck.status.warn'), fail: t('buildCheck.status.fail'), unknown: t('buildCheck.status.unknown') } }))
const rows = computed(() => (out.value ? worseFirst(out.value.rows) : []))
const TREND_ICON = { worse: ArrowUpRight, better: ArrowDownRight, same: Minus, na: Minus }
const TREND_CLASS: Record<BuildTrend, string> = { worse: 'text-st-error', better: 'text-st-done', same: 'text-ink-faint', na: 'text-ink-faint' }

const val = (r: BuildMetricRow, v: number | string | null): string => metricValue(r.id, r.unit, v, locale.value, labels.value) || t('buildCompare.none')

async function load(): Promise<void> {
  loading.value = true
  const r = await buildHistory(props.root)
  loading.value = false
  if (!r.ok) {
    error.value = r.error
    return
  }
  machine.value = r.machine
  entries.value = r.entries
  const [newest, older] = r.entries
  if (newest && older) {
    bId.value = newest.id
    aId.value = older.id
  }
}

async function compare(): Promise<void> {
  const my = ++gen
  detail.value = null
  if (!aId.value || !bId.value || aId.value === bId.value) {
    out.value = null
    return
  }
  const r = await buildCompare(props.root, aId.value, bId.value)
  if (my !== gen) return
  if (r.ok) {
    out.value = r
    error.value = null
  } else {
    out.value = null
    error.value = r.error
  }
}

watch(() => [aId.value, bId.value], compare)
watch(() => props.root, load, { immediate: true })

const summary = computed(() => {
  const worse = rows.value.filter((r) => r.trend === 'worse').map((r) => `${t(`buildCompare.metric.${r.id}`)} ${metricDelta(r, locale.value) || val(r, r.after)}`)
  return worse.length ? t('buildCompare.summaryWorse', { items: worse.join(', ') }) : t('buildCompare.summaryNone')
})

async function copy(): Promise<void> {
  try {
    await navigator.clipboard.writeText(summary.value)
    copied.value = true
    setTimeout(() => (copied.value = false), 1500)
  } catch {
    copied.value = false
  }
}

const SIZE_IDS = ['fileSize', 'compressed', 'size', 'dexMethods']
const showFiles = computed(() => !!detail.value && SIZE_IDS.includes(detail.value.id))
</script>

<template>
  <div class="ccm-scroll flex min-h-0 flex-1 flex-col gap-3 overflow-x-hidden overflow-y-auto p-4" data-build-compare>
    <p class="text-2xs leading-relaxed text-ink-faint">{{ t('buildCompare.hint') }}</p>
    <p v-if="loading" class="flex items-center gap-2 text-xs text-ink-muted" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('buildCompare.loading') }}</p>
    <p v-else-if="entries.length < 2" class="text-xs text-ink-muted" data-build-compare-empty>{{ t('buildCompare.empty') }}</p>
    <template v-else>
      <div class="flex flex-wrap items-end gap-3">
        <label class="flex min-w-0 flex-col gap-1 text-2xs font-semibold text-ink-faint">{{ t('buildCompare.older') }}
          <AppSelect v-model="aId" :options="options" :label="t('buildCompare.older')" size="sm" class="max-w-72" data-build-compare-a />
        </label>
        <label class="flex min-w-0 flex-col gap-1 text-2xs font-semibold text-ink-faint">{{ t('buildCompare.newer') }}
          <AppSelect v-model="bId" :options="options" :label="t('buildCompare.newer')" size="sm" class="max-w-72" data-build-compare-b />
        </label>
        <button v-if="out" type="button" class="ccm-btn ml-auto" data-build-compare-copy @click="copy"><ClipboardCopy :size="13" aria-hidden="true" />{{ copied ? t('buildCompare.copied') : t('buildCompare.copy') }}</button>
      </div>
      <p v-if="error" class="flex items-start gap-1.5 text-xs text-st-error" role="alert"><TriangleAlert :size="14" class="mt-px shrink-0" aria-hidden="true" />{{ t(`buildCheck.error.${error}`) }}</p>
      <table v-if="out" class="w-full table-fixed text-left text-xs" data-build-compare-table>
        <thead>
          <tr class="text-2xs text-ink-faint">
            <th class="w-[26%] py-1 pr-2 font-semibold">{{ t('buildCompare.colMetric') }}</th>
            <th class="py-1 pr-2 font-semibold">{{ t('buildCompare.colBefore') }}</th>
            <th class="py-1 pr-2 font-semibold">{{ t('buildCompare.colAfter') }}</th>
            <th class="w-[17%] py-1 pr-2 font-semibold">{{ t('buildCompare.colChange') }}</th>
            <th class="w-[19%] py-1 font-semibold">{{ t('buildCompare.colTrend') }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-line">
          <tr v-for="r in rows" :key="r.id" class="cursor-pointer align-top hover:bg-fill" :class="r.trend === 'worse' ? 'bg-diff-del-soft font-semibold' : ''" tabindex="0" :data-compare-row="r.id" :data-trend="r.trend" @click="detail = r" @keydown.enter="detail = r" @keydown.space.prevent="detail = r">
            <td class="py-1.5 pr-2 text-ink">{{ t(`buildCompare.metric.${r.id}`) }}</td>
            <td class="min-w-0 py-1.5 pr-2 break-words text-ink-muted tabular-nums">{{ val(r, r.before) }}</td>
            <td class="min-w-0 py-1.5 pr-2 break-words text-ink tabular-nums">{{ val(r, r.after) }}</td>
            <td class="py-1.5 pr-2 tabular-nums" :class="TREND_CLASS[r.trend]">{{ metricDelta(r, locale) }}</td>
            <td class="py-1.5"><span class="inline-flex items-center gap-1" :class="TREND_CLASS[r.trend]"><component :is="TREND_ICON[r.trend]" :size="13" aria-hidden="true" />{{ t(`buildCompare.trend.${r.trend}`) }}</span></td>
          </tr>
        </tbody>
      </table>
      <section v-if="out && detail" class="ccm-group flex min-w-0 flex-col gap-2 p-3 text-xs" data-build-compare-detail>
        <div class="flex items-center gap-2">
          <h3 class="mr-auto text-xs font-semibold text-ink">{{ t('buildCompare.detail') }}: {{ t(`buildCompare.metric.${detail.id}`) }}</h3>
          <button type="button" class="ccm-btn-plain" :title="t('buildCompare.detailClose')" :aria-label="t('buildCompare.detailClose')" @click="detail = null"><X :size="14" aria-hidden="true" /></button>
        </div>
        <p class="text-ink-muted">{{ t('buildCompare.version') }}: {{ out.manifest.versionName[0] ?? '-' }} ({{ out.manifest.versionCode[0] ?? '-' }}) &rarr; {{ out.manifest.versionName[1] ?? '-' }} ({{ out.manifest.versionCode[1] ?? '-' }})</p>
        <p v-if="out.manifest.applicationId[0] !== out.manifest.applicationId[1]" class="text-ink-muted">{{ t('buildCompare.appId') }}: {{ out.manifest.applicationId[0] ?? '-' }} &rarr; {{ out.manifest.applicationId[1] ?? '-' }}</p>
        <template v-if="detail.id === 'permissions'">
          <p class="font-semibold text-ink">{{ t('buildCompare.permAdded') }}</p>
          <p class="break-all font-mono text-ink-muted">{{ out.manifest.permissionsAdded.join(', ') || t('buildCompare.noneListed') }}</p>
          <p class="font-semibold text-ink">{{ t('buildCompare.permRemoved') }}</p>
          <p class="break-all font-mono text-ink-muted">{{ out.manifest.permissionsRemoved.join(', ') || t('buildCompare.noneListed') }}</p>
        </template>
        <template v-else-if="detail.id === 'testAds'">
          <p class="font-semibold text-ink">{{ t('buildCompare.adsBefore') }}</p>
          <p class="break-all font-mono text-ink-muted">{{ out.manifest.testAdsBefore.join(', ') || t('buildCompare.noneListed') }}</p>
          <p class="font-semibold text-ink">{{ t('buildCompare.adsAfter') }}</p>
          <p class="break-all font-mono text-ink-muted">{{ out.manifest.testAdsAfter.join(', ') || t('buildCompare.noneListed') }}</p>
        </template>
        <template v-else-if="showFiles">
          <p class="font-semibold text-ink">{{ t('buildCompare.newFiles', { n: out.addedCount }) }}</p>
          <ul class="min-w-0 divide-y divide-line">
            <li v-for="f in out.added" :key="f.name" class="flex min-w-0 gap-2 py-0.5"><span class="min-w-0 flex-1 break-all font-mono text-ink-muted">{{ f.name }}</span><span class="shrink-0 tabular-nums">{{ metricValue('fileSize', 'bytes', f.compressed, locale, labels) }}</span></li>
          </ul>
          <p class="font-semibold text-ink">{{ t('buildCompare.goneFiles', { n: out.removedCount }) }}</p>
          <ul class="min-w-0 divide-y divide-line">
            <li v-for="f in out.removed" :key="f.name" class="flex min-w-0 gap-2 py-0.5"><span class="min-w-0 flex-1 break-all font-mono text-ink-muted">{{ f.name }}</span><span class="shrink-0 tabular-nums">{{ metricValue('fileSize', 'bytes', f.compressed, locale, labels) }}</span></li>
          </ul>
          <p v-if="out.filesPartial" class="text-2xs text-ink-faint">{{ t('buildCompare.partial') }}</p>
        </template>
        <p v-else class="text-ink-muted">{{ val(detail, detail.before) }} &rarr; {{ val(detail, detail.after) }}</p>
      </section>
      <p class="text-2xs leading-relaxed text-ink-faint" data-build-compare-machine>{{ t('buildCompare.machine', { machine }) }}</p>
    </template>
  </div>
</template>
