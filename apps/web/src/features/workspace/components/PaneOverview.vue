<script setup lang="ts">
import { nextTick, ref, watch, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, CircleCheck, Clock, Pause, Play, Search } from 'lucide-vue-next'
import { duration, now } from '../../../core/lib/format'
import type { OverviewState } from '../lib/paneOverview'
import type { OverviewCard } from '../composables/usePaneOverview'
import { usePaneInfo } from '../composables/usePaneInfo'
import PaneIcon from './PaneIcon.vue'

const props = defineProps<{ cards: readonly OverviewCard[]; index: number; query: string; matches: readonly boolean[] }>()
const emit = defineEmits<{ pick: [index: number]; columns: [n: number] }>()

const { t } = useI18n()
const info = usePaneInfo()
const grid = ref<HTMLElement | null>(null)

const GLYPH: Record<OverviewState, Component> = { failed: CircleAlert, asked: Clock, working: Play, done: CircleCheck, idle: Pause }
const TINT: Record<OverviewState, string> = {
  failed: 'ccm-chip-error text-st-error',
  asked: 'ccm-chip-waiting text-st-waiting',
  working: 'ccm-chip-working text-st-working',
  done: 'ccm-chip-quiet text-st-done',
  idle: 'ccm-chip-quiet text-ink-muted',
}

function chipText(card: OverviewCard): string {
  if (card.view) return card.kind
  const pane = card.pane
  const session = info.sessionOf(pane)
  if (card.state === 'asked') {
    const time = duration(session?.statusSince, now.value)
    return time ? t('paneOverview.waiting', { time }) : (info.stateText(pane) ?? t('workspace.rail.state.asked'))
  }
  if (card.state === 'working') {
    const act = info.activityOf(pane)
    const time = duration(act?.since, now.value)
    if (act?.tool && time) return t('workspace.activity.tool', { tool: act.tool, time })
    if (time) return t('workspace.activity.working', { time })
  }
  if (card.state === 'done') return t('paneOverview.doneUnseen')
  return info.stateText(pane) ?? t('workspace.rail.state.idle')
}

function measure(): void {
  const el = grid.value
  if (!el) return
  const rows = [...el.querySelectorAll<HTMLElement>('[data-overview-card]')]
  const top = rows[0]?.offsetTop
  const n = rows.filter((r) => r.offsetTop === top).length
  emit('columns', Math.max(1, n))
}

watch(
  () => props.index,
  async () => {
    await nextTick()
    grid.value?.querySelector<HTMLElement>('[data-on="1"]')?.scrollIntoView?.({ block: 'nearest' })
  },
)
watch(
  () => grid.value,
  (el) => el && measure(),
  { flush: 'post' },
)
</script>

<template>
  <div class="ccm-scrim pointer-events-none fixed inset-0 z-50 flex items-start justify-center px-4 pt-[10vh]" data-pane-overview>
    <div class="ccm-sheet pointer-events-auto flex w-full max-w-[58rem] flex-col gap-3 p-4" role="dialog" :aria-label="t('paneOverview.title')">
      <div class="flex h-9 items-center gap-2 rounded-inner bg-fill px-3 text-sm" data-overview-query>
        <Search :size="15" class="shrink-0 text-ink-faint" aria-hidden="true" />
        <span v-if="query" class="min-w-0 flex-1 truncate text-ink">{{ query }}</span>
        <span v-else class="min-w-0 flex-1 truncate text-ink-faint">{{ t('paneOverview.filter') }}</span>
      </div>
      <div
        v-if="cards.length"
        ref="grid"
        role="listbox"
        :aria-label="t('paneOverview.title')"
        class="grid max-h-[min(66vh,34.5rem)] grid-cols-[repeat(auto-fill,minmax(16rem,1fr))] gap-2 overflow-y-auto p-0.5"
      >
        <div
          v-for="(card, i) in cards"
          :key="card.key"
          role="option"
          :aria-selected="i === index"
          :data-overview-card="card.key"
          :data-on="i === index ? '1' : undefined"
          :data-dim="matches[i] ? undefined : '1'"
          class="flex h-32 min-w-0 cursor-pointer flex-col gap-1.5 rounded-card bg-surface p-2 outline-2 -outline-offset-2 outline-transparent transition-[opacity,outline-color] duration-(--ccm-dur-fast) data-dim:opacity-35 data-on:outline-accent"
          @click="emit('pick', i)"
        >
          <div class="h-[3.75rem] min-w-0 shrink-0 overflow-hidden rounded-inner bg-fill px-2 py-1 font-mono text-2xs leading-[1.2] text-ink-muted" :data-view="card.view ? '1' : undefined">
            <p v-for="(line, k) in card.lines" :key="k" class="truncate whitespace-pre">{{ line }}</p>
          </div>
          <div class="flex min-w-0 items-center gap-1.5">
            <PaneIcon :pane="card.pane" :size="14" class="shrink-0" />
            <span class="min-w-0 flex-1 truncate text-sm font-semibold text-ink">{{ card.title }}</span>
          </div>
          <span class="ccm-chip inline-flex h-5 max-w-full min-w-0 items-center gap-1 self-start rounded-full px-2 text-2xs font-medium" :class="TINT[card.state]" :data-overview-state="card.state">
            <component :is="GLYPH[card.state]" :size="12" class="shrink-0" aria-hidden="true" />
            <span class="min-w-0 truncate">{{ chipText(card) }}</span>
          </span>
        </div>
      </div>
      <p v-if="!matches.includes(true)" class="py-6 text-center text-sm text-ink-muted" data-overview-empty>{{ t('paneOverview.empty') }}</p>
      <p class="text-center text-2xs text-ink-muted">{{ t('paneOverview.hint') }}</p>
    </div>
  </div>
</template>
