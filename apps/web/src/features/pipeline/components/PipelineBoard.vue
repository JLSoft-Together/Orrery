<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { CornerDownLeft, GitMerge, RefreshCw, Workflow, X } from 'lucide-vue-next'
import { now, relativeTime } from '../../../core/lib/format'
import { statusMeta } from '../../../core/lib/status'
import StatusIcon from '../../../core/components/StatusIcon.vue'
import { usePipelineBoardStore } from '../stores/pipelineBoard'
import { barPercent, cardsOf, COLUMNS, type BoardCard, type Column, type Reason } from '../lib/pipelineBoard'

const emit = defineEmits<{ close: [] }>()
const { t, locale } = useI18n()
const store = usePipelineBoardStore()
const card = ref<HTMLElement | null>(null)
const notice = ref<string | null>(null)

const GLYPH: Record<Column, string> = { waiting: 'waiting', running: 'working', todo: 'idle', done: 'completed' }
const board = computed(() => store.board)
const total = computed(() => board.value.cards.length)

onMounted(async () => {
  await nextTick()
  card.value?.focus()
})

function reasonText(r: Reason): string {
  switch (r.kind) {
    case 'gate':
      return r.note ? t('pipelineG8.reason.gateNote', { gate: r.gate, note: r.note }) : t('pipelineG8.reason.gate', { gate: r.gate })
    case 'failed':
      return r.note ? t('pipelineG8.reason.failedNote', { note: r.note }) : t('pipelineG8.reason.failed')
    default:
      return t(`pipelineG8.reason.${r.kind}`)
  }
}

function diffText(c: BoardCard): string {
  const d = c.diff
  if (!d) return ''
  if (d.merged) return t('pipelineG8.merged')
  return t('pipelineG8.diff', { files: d.files, added: d.added, removed: d.removed, ahead: d.ahead })
}

function goPane(c: BoardCard): void {
  if (!store.focusPane(c)) {
    notice.value = t('pipelineG8.noPane')
    return
  }
  emit('close')
}

function merge(c: BoardCard): void {
  if (store.fillMerge(c)) emit('close')
}

function onKey(e: KeyboardEvent): void {
  if (e.key === 'Escape' && !e.defaultPrevented) {
    e.preventDefault()
    e.stopPropagation()
    emit('close')
  }
}
</script>

<template>
  <Teleport to="body">
    <div class="fixed inset-0 z-50 grid place-items-center ccm-scrim p-4" data-pipeline-layer @pointerdown.self="emit('close')" @keydown="onKey">
      <div ref="card" tabindex="-1" class="ccm-sheet flex h-[min(88vh,780px)] w-[min(96vw,1180px)] flex-col overflow-hidden outline-none" role="dialog" aria-modal="true" :aria-label="t('pipelineG8.title')" data-pipeline-board>
        <header class="flex h-11 shrink-0 items-center gap-2 border-b border-line pr-1.5 pl-3">
          <Workflow :size="14" class="shrink-0 text-ink-muted" aria-hidden="true" />
          <h2 class="min-w-0 truncate text-sm font-semibold text-ink">{{ t('pipelineG8.title') }}</h2>
          <span v-if="store.loaded" class="tabular shrink-0 text-2xs text-ink-faint">{{ t('pipelineG8.count', { n: total }, total) }}</span>
          <span class="flex-1" />
          <span v-if="store.loadedAt" class="hidden shrink-0 text-2xs text-ink-faint sm:inline">{{ t('pipelineG8.updated', { time: relativeTime(store.loadedAt, locale, now) }) }}</span>
          <button type="button" class="ccm-btn-plain shrink-0" :title="t('pipelineG8.refresh')" :aria-label="t('pipelineG8.refresh')" :disabled="store.loading" data-pipeline-refresh @click="store.load()">
            <RefreshCw :size="14" :class="store.loading ? 'ccm-spin' : ''" aria-hidden="true" />
          </button>
          <button type="button" class="ccm-btn-plain shrink-0" :title="t('pipelineG8.close')" :aria-label="t('pipelineG8.close')" @click="emit('close')">
            <X :size="14" aria-hidden="true" />
          </button>
        </header>

        <div v-if="!store.loaded" class="grid flex-1 place-items-center text-xs text-ink-muted" role="status">{{ t('pipelineG8.loading') }}</div>
        <p v-else-if="!total" class="p-4 text-xs text-ink-muted" data-pipeline-empty>{{ t('pipelineG8.empty') }}</p>
        <template v-else>
          <ul class="flex shrink-0 flex-wrap gap-x-4 gap-y-1 border-b border-line px-3 py-2 empty:hidden" :aria-label="t('pipelineG8.projects')">
            <li v-for="p in board.projects.filter((x) => x.total)" :key="p.root" class="flex min-w-0 items-center gap-2 text-2xs" :data-pipeline-project="p.project">
              <span class="min-w-0 truncate font-medium text-ink" :title="p.root">{{ p.project }}</span>
              <span class="shrink-0 text-ink-muted">{{ p.kind }}</span>
              <span class="tabular shrink-0 text-ink-faint">{{ t('pipelineG8.phases', { done: p.done, total: p.total }) }}</span>
              <span class="h-1 w-20 shrink-0 overflow-hidden rounded-full bg-fill" role="progressbar" :aria-valuenow="Math.round((p.done / p.total) * 100)" aria-valuemin="0" aria-valuemax="100" :aria-label="p.project">
                <span class="block h-full bg-st-done" :style="{ width: `${(p.done / p.total) * 100}%` }" />
              </span>
              <span v-if="p.status && p.status !== 'running'" class="shrink-0 text-ink-muted">{{ t(`pipelineG8.pstatus.${p.status}`) }}</span>
            </li>
          </ul>

          <div class="ccm-scroll min-h-0 flex-1 overflow-y-auto overscroll-contain p-3">
            <div class="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-4">
              <section v-for="col in COLUMNS" :key="col" class="flex min-w-0 flex-col gap-2" :aria-label="t(`pipelineG8.col.${col}`)" :data-pipeline-col="col">
                <h3 class="flex items-center gap-1.5 px-1 text-xs font-semibold text-ink">
                  <StatusIcon :status="GLYPH[col]" :size="13" :animate="false" />
                  {{ t(`pipelineG8.col.${col}`) }}
                  <span class="tabular text-2xs font-normal text-ink-faint">{{ board.counts[col] }}</span>
                </h3>
                <p v-if="!board.counts[col]" class="px-1 text-2xs text-ink-faint">{{ t('pipelineG8.none') }}</p>
                <article
                  v-for="c in cardsOf(board, col)"
                  :key="c.id"
                  class="ccm-panel flex min-w-0 flex-col gap-1.5 rounded-card border p-2.5 text-xs"
                  :class="col === 'waiting' ? statusMeta('waiting').border : 'border-line'"
                  :data-pipeline-card="c.id"
                  :data-pipeline-type="c.type"
                >
                  <div class="flex min-w-0 items-center gap-1.5">
                    <button
                      v-if="c.paneKey"
                      type="button"
                      class="flex min-w-0 flex-1 cursor-pointer items-center gap-1.5 rounded-inner text-left hover:text-link focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-focus"
                      :title="t('pipelineG8.goPane', { pane: c.paneLabel ?? c.label })"
                      :aria-label="t('pipelineG8.goPane', { pane: c.paneLabel ?? c.label })"
                      data-pipeline-go
                      @click="goPane(c)"
                    >
                      <span class="min-w-0 truncate font-medium text-ink">{{ c.label }}</span>
                      <CornerDownLeft :size="12" class="shrink-0 text-ink-faint" aria-hidden="true" />
                    </button>
                    <span v-else class="min-w-0 flex-1 truncate font-medium text-ink">{{ c.label }}</span>
                    <span class="shrink-0 rounded-[4px] bg-fill px-1 text-2xs text-ink-muted">{{ t(`pipelineG8.type.${c.type}`) }}</span>
                  </div>
                  <p class="truncate text-2xs text-ink-faint" :title="c.root">{{ c.project }}</p>
                  <p v-if="c.reason" class="text-2xs leading-4" :class="statusMeta('waiting').text" data-pipeline-reason>{{ reasonText(c.reason) }}</p>
                  <p v-else-if="c.note" class="line-clamp-2 text-2xs text-ink-muted">{{ c.note }}</p>
                  <div v-if="barPercent(c.progress) !== null" class="flex items-center gap-2">
                    <span class="h-1.5 min-w-0 flex-1 overflow-hidden rounded-full bg-fill" role="progressbar" :aria-valuenow="barPercent(c.progress)!" aria-valuemin="0" aria-valuemax="100" :aria-label="c.label">
                      <span class="block h-full" :class="col === 'done' ? 'bg-st-done' : col === 'waiting' ? 'bg-st-waiting' : 'bg-st-working'" :style="{ width: `${barPercent(c.progress)}%` }" />
                    </span>
                    <span class="tabular shrink-0 text-2xs text-ink-muted">{{ barPercent(c.progress) }}%</span>
                  </div>
                  <p v-if="c.diff" class="tabular text-2xs text-ink-muted" data-pipeline-diff>{{ diffText(c) }}</p>
                  <button
                    v-if="c.mergeCmd"
                    type="button"
                    class="ccm-btn h-7 w-fit gap-1.5 px-2 text-2xs"
                    :title="t('pipelineG8.mergeHint')"
                    data-pipeline-merge
                    @click="merge(c)"
                  >
                    <GitMerge :size="13" aria-hidden="true" />{{ t('pipelineG8.merge', { n: c.label.replace(/^WP-/, '') }) }}
                  </button>
                </article>
              </section>
            </div>
          </div>
        </template>

        <footer class="flex h-9 shrink-0 items-center gap-2 border-t border-line px-3 text-2xs">
          <span v-if="notice" class="min-w-0 flex-1 truncate text-warning" role="status">{{ notice }}</span>
          <span v-else class="min-w-0 flex-1 truncate text-ink-faint">{{ t('pipelineG8.foot') }}</span>
        </footer>
      </div>
    </div>
  </Teleport>
</template>
