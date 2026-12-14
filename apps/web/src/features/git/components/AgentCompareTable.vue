<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Asterisk, CircleCheck, CircleHelp, CircleX, Clock, GitMerge, Hexagon, LoaderCircle, Minus, Square, Star } from 'lucide-vue-next'
import { formatUsd } from '../../../core/lib/attention'
import { compactNumber } from '../../../core/lib/format'
import { presetOf } from '../../workspace/stores/workspace'
import { LOG_LINES, spanText, type Cell, type Row, type RowId, type TestOutcome } from '../lib/agentCompare'
import type { CompareSide } from '../composables/useCompareSides'

const props = defineProps<{ sides: CompareSide[]; rows: Row[]; tests: Record<string, TestOutcome>; winner: string | null; busy: boolean }>()
const emit = defineEmits<{ keep: [key: string] }>()
const { t, locale } = useI18n()

const TEST_LOOK = {
  idle: { icon: Minus, tone: 'text-ink-faint' },
  running: { icon: LoaderCircle, tone: 'text-st-working' },
  pass: { icon: CircleCheck, tone: 'text-st-done' },
  fail: { icon: CircleX, tone: 'text-st-error' },
  timeout: { icon: Clock, tone: 'text-st-waiting' },
  stopped: { icon: Square, tone: 'text-st-idle' },
  lost: { icon: CircleHelp, tone: 'text-st-stale' },
} as const

function testText(o: TestOutcome | undefined): string {
  if (!o) return t('compareF7.test.idle')
  if (o.state === 'fail') return t('compareF7.test.fail', { code: o.code ?? '?' })
  if (o.state === 'timeout') return t('compareF7.test.timeoutState')
  return t(`compareF7.test.${o.state}`)
}

function cellText(id: RowId, cell: Cell, side: CompareSide): string {
  if (id === 'lines') {
    const c = side.cmp?.ok ? side.cmp : null
    return c ? `+${c.added} -${c.removed}` : t('compareF7.noData')
  }
  if (cell.value === null) return t('compareF7.noData')
  if (id === 'time') return spanText(cell.value)
  if (id === 'tokens') return compactNumber(cell.value, locale.value)
  if (id === 'cost') return formatUsd(cell.value)
  return String(cell.value)
}

const header = computed(() =>
  props.sides.map((s) => {
    const preset = presetOf(s.pane)
    const c = s.cmp
    const note = !c ? '' : c.ok ? (c.merged ? t('compareF7.merged', { base: c.base }) : t('compareF7.base', { base: c.base })) : t('compareF7.cmpError', { detail: c.detail ?? c.error })
    return { side: s, preset, icon: preset === 'codex' ? Hexagon : Asterisk, tone: preset === 'codex' ? 'text-agent-codex' : 'text-agent-claude', note, error: !!c && !c.ok }
  }),
)

const numberRows = computed(() => props.rows.filter((r) => r.id !== 'test'))
</script>

<template>
  <div class="min-w-0" data-agent-compare-table>
    <table class="w-full table-fixed border-collapse text-xs">
      <thead>
        <tr class="border-b border-line">
          <th scope="col" class="w-32 py-2 pr-2 text-left font-normal text-ink-faint"></th>
          <th v-for="h in header" :key="h.side.key" scope="col" class="px-2 py-2 text-left align-top font-normal" :data-compare-side="h.side.letter">
            <div class="flex min-w-0 items-center gap-1.5">
              <span class="ccm-chip shrink-0 font-semibold">{{ h.side.letter }}</span>
              <component :is="h.icon" :size="13" class="shrink-0" :class="h.tone" aria-hidden="true" />
              <span class="min-w-0 truncate font-medium text-ink" :title="h.side.wt.path">{{ h.side.wt.branch }}</span>
              <span v-if="winner === h.side.key" class="flex shrink-0 items-center gap-0.5 text-st-done" data-compare-winner>
                <Star :size="12" aria-hidden="true" />{{ t('compareF7.best') }}
              </span>
            </div>
            <p class="mt-0.5 truncate text-2xs" :class="h.error ? 'text-st-error' : 'text-ink-faint'" :title="h.note">{{ h.note }}</p>
          </th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in numberRows" :key="row.id" class="border-b border-line/60" :data-compare-row="row.id">
          <th scope="row" class="py-1.5 pr-2 text-left font-normal text-ink-muted">{{ t(`compareF7.row.${row.id}`) }}</th>
          <td v-for="(cell, i) in row.cells" :key="sides[i]!.key" class="px-2 py-1.5 tabular" :class="cell.value === null ? 'text-ink-faint' : 'text-ink'">
            <span v-if="row.id === 'lines' && sides[i]!.cmp?.ok"><span class="text-diff-add">+{{ (sides[i]!.cmp as { added: number }).added }}</span> <span class="text-diff-del">-{{ (sides[i]!.cmp as { removed: number }).removed }}</span></span>
            <span v-else>{{ cellText(row.id, cell, sides[i]!) }}</span>
            <span v-if="cell.best" class="ml-1 inline-flex items-center gap-0.5 text-st-done"><Star :size="10" aria-hidden="true" />{{ t('compareF7.best') }}</span>
          </td>
        </tr>
        <tr class="border-b border-line/60" data-compare-row="test">
          <th scope="row" class="py-1.5 pr-2 text-left align-top font-normal text-ink-muted">{{ t('compareF7.row.test') }}</th>
          <td v-for="s in sides" :key="s.key" class="px-2 py-1.5 align-top">
            <span class="inline-flex items-center gap-1" :class="TEST_LOOK[tests[s.key]?.state ?? 'idle'].tone" role="status" :data-compare-test="tests[s.key]?.state ?? 'idle'">
              <component :is="TEST_LOOK[tests[s.key]?.state ?? 'idle'].icon" :size="13" :class="tests[s.key]?.state === 'running' ? 'ccm-spin' : ''" aria-hidden="true" />{{ testText(tests[s.key]) }}
            </span>
            <span v-if="tests[s.key]?.ms != null && tests[s.key]?.state !== 'running'" class="ml-1 text-2xs text-ink-faint tabular">{{ spanText(tests[s.key]!.ms!) }}</span>
            <details v-if="tests[s.key] && tests[s.key]!.state !== 'running'" class="mt-1">
              <summary class="cursor-pointer text-2xs text-ink-faint">{{ t('compareF7.test.log', { n: LOG_LINES }) }}</summary>
              <pre class="ccm-scroll mt-1 max-h-40 overflow-auto whitespace-pre-wrap break-all rounded-inner bg-well px-2 py-1.5 font-mono text-2xs text-well-ink">{{ tests[s.key]!.log || t('compareF7.test.noLog') }}</pre>
            </details>
          </td>
        </tr>
        <tr>
          <th scope="row"></th>
          <td v-for="s in sides" :key="s.key" class="px-2 py-2">
            <button type="button" class="ccm-btn h-7 gap-1 text-xs" :disabled="busy || !s.cmp?.ok" :data-compare-keep="s.letter" @click="emit('keep', s.key)">
              <GitMerge :size="13" aria-hidden="true" />{{ t('compareF7.keep.button', { side: s.letter }) }}
            </button>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
