<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { Minus, Plus } from 'lucide-vue-next'
import type { ToolSpan } from '@ccm/shared'
import { findTurnAt, hasChatView, type ChatTarget } from '../../chat'
import { duration, now } from '../../../core/lib/format'
import { statusMeta } from '../../../core/lib/status'
import { useAgentsStore } from '../../../core/stores/agents'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useToolSpansStore } from '../../../core/stores/toolSpans'
import StatusIcon from '../../../core/components/StatusIcon.vue'
import { axisTicks, buildTimeline, contentWidth, cullBars, placeBars, ZOOMS, type TimelineBar, type TimelineLane } from '../lib/subTimeline'
import TimelineChatDialog, { type TimelineChatRequest } from './TimelineChatDialog.vue'

const props = defineProps<{ terminalId: string | null }>()
const { t } = useI18n()
const agents = useAgentsStore()
const terminals = useTerminalsStore()
const toolSpans = useToolSpansStore()

const ROW_H = 30
const LABEL_MIN_W = 64
const zoomAt = ref(0)
const viewW = ref(0)
const scrollLeft = ref(0)
const scroller = ref<HTMLElement | null>(null)
const hovered = shallowRef<{ bar: TimelineBar; lane: TimelineLane; x: number; y: number } | null>(null)
const request = shallowRef<TimelineChatRequest | null>(null)
const opening = ref<string | null>(null)
let observer: ResizeObserver | null = null

const source = computed(() => (props.terminalId ? (agents.byTerminal[props.terminalId] ?? []) : agents.list))
const spans = computed<ToolSpan[]>(() => {
  void toolSpans.version
  return toolSpans.spansFor(props.terminalId ?? undefined)
})
const timeline = computed(() => buildTimeline(source.value, spans.value, now.value))
const zoom = computed(() => ZOOMS[zoomAt.value] ?? 1)
const width = computed(() => contentWidth(Math.max(240, viewW.value - 8), zoom.value))
const ticks = computed(() => axisTicks(timeline.value.fromMs, timeline.value.toMs, width.value))
const placed = computed(() =>
  timeline.value.lanes.map((lane) => ({
    lane,
    items: cullBars(placeBars(lane.bars, timeline.value.fromMs, timeline.value.toMs, width.value), scrollLeft.value - 200, scrollLeft.value + viewW.value + 200),
  })),
)

function onScroll(): void {
  scrollLeft.value = scroller.value?.scrollLeft ?? 0
}

onMounted(() => {
  if (!scroller.value) return
  viewW.value = scroller.value.clientWidth
  observer = new ResizeObserver(([entry]) => (viewW.value = entry?.contentRect.width ?? viewW.value))
  observer.observe(scroller.value)
})
onBeforeUnmount(() => observer?.disconnect())

function clock(ms: number): string {
  return new Date(ms).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false })
}

function spanText(bar: TimelineBar): string {
  return duration(new Date(bar.startMs).toISOString(), bar.endMs) ?? ''
}

function nameOf(bar: TimelineBar): string {
  return bar.label || t('agent.subagent')
}

function aria(bar: TimelineBar): string {
  return t('timelineG9.barLabel', { name: nameOf(bar), status: t(statusMeta(bar.status).labelKey), time: spanText(bar) })
}

function chatTargetOf(terminalId: string): ChatTarget | null {
  const term = terminals.byId[terminalId]
  if (!term) return null
  const codex = term.provider === 'codex'
  const session = codex ? (term.codexSessionId ?? (term.id.startsWith('codex:') ? term.id.slice(6) : undefined)) : term.claudeSessionId
  if (!session || term.provider === 'deepseek') return null
  return { key: `timeline:${terminalId}`, agent: codex ? 'codex' : 'claude', session, cwd: term.cwd ?? '' }
}

const canOpen = (lane: TimelineLane): boolean => hasChatView && !!chatTargetOf(lane.terminalId)

function show(bar: TimelineBar, lane: TimelineLane, el: HTMLElement): void {
  const r = el.getBoundingClientRect()
  hovered.value = { bar, lane, x: Math.min(r.left, window.innerWidth - 320), y: r.bottom + 6 }
}

function hide(bar: TimelineBar): void {
  if (hovered.value?.bar.id === bar.id) hovered.value = null
}

async function open(bar: TimelineBar, lane: TimelineLane): Promise<void> {
  const target = chatTargetOf(lane.terminalId)
  if (!target || !hasChatView || opening.value) return
  opening.value = bar.id
  const turn = await findTurnAt(target, bar.startMs)
  opening.value = null
  request.value = { target, turn, label: nameOf(bar) }
}

function barClass(bar: TimelineBar): string {
  const meta = statusMeta(bar.status)
  return `${meta.soft} ${meta.border} ${meta.text}`
}

function toolLine(bar: TimelineBar): string {
  return bar.tools.map((x) => `${x.tool} ${x.count}`).join(', ')
}

function zoomBy(step: number): void {
  const next = Math.min(ZOOMS.length - 1, Math.max(0, zoomAt.value + step))
  zoomAt.value = next
}
</script>

<template>
  <section class="flex min-h-0 min-w-0 flex-col bg-canvas" :aria-label="t('timelineG9.title')" data-agent-timeline>
    <header class="flex h-10 shrink-0 items-center gap-2 border-b border-line px-3">
      <h2 class="min-w-0 truncate text-sm font-semibold text-ink">{{ t('timelineG9.title') }}</h2>
      <span class="tabular shrink-0 text-2xs text-ink-faint">{{ t('timelineG9.summary', { n: timeline.bars }, timeline.bars) }}</span>
      <span class="flex-1" />
      <span class="tabular shrink-0 text-2xs text-ink-faint" aria-live="polite">{{ t('timelineG9.zoom', { n: zoom }) }}</span>
      <button type="button" class="ccm-btn-plain shrink-0" :title="t('timelineG9.zoomOut')" :aria-label="t('timelineG9.zoomOut')" :disabled="zoomAt === 0" data-timeline-zoom-out @click="zoomBy(-1)">
        <Minus :size="14" aria-hidden="true" />
      </button>
      <button type="button" class="ccm-btn-plain shrink-0" :title="t('timelineG9.zoomIn')" :aria-label="t('timelineG9.zoomIn')" :disabled="zoomAt === ZOOMS.length - 1" data-timeline-zoom-in @click="zoomBy(1)">
        <Plus :size="14" aria-hidden="true" />
      </button>
    </header>

    <p v-if="!timeline.bars" class="p-4 text-xs text-ink-muted" data-timeline-empty>{{ t('timelineG9.empty') }}</p>

    <div v-show="timeline.bars" ref="scroller" class="ccm-scroll min-h-0 flex-1 overflow-x-auto overflow-y-auto overscroll-contain" tabindex="0" :aria-label="t('timelineG9.axis')" @scroll.passive="onScroll">
      <div class="relative" :style="{ width: `${width}px` }">
        <div class="sticky top-0 z-10 h-6 border-b border-line bg-canvas" aria-hidden="true">
          <span v-for="tick in ticks" :key="tick.ms" class="tabular absolute top-1 border-l border-line pl-1 text-2xs text-ink-faint" :style="{ left: `${tick.x}px` }">{{ clock(tick.ms) }}</span>
        </div>
        <div v-for="g in placed" :key="g.lane.agentId" class="border-b border-line pb-2" :data-timeline-lane="g.lane.agentId">
          <div class="sticky left-0 flex h-7 w-max max-w-full items-center gap-1.5 px-2 text-xs">
            <StatusIcon :status="g.lane.status" :size="13" />
            <span class="min-w-0 truncate font-medium text-ink">{{ t('timelineG9.laneLabel', { name: g.lane.label || g.lane.agentId.slice(0, 8) }) }}</span>
            <span class="text-2xs text-ink-faint">{{ t(statusMeta(g.lane.status).labelKey) }}</span>
          </div>
          <div class="relative" :style="{ height: `${Math.max(1, g.lane.rows) * ROW_H}px` }">
            <button
              v-for="p in g.items"
              :key="p.bar.id"
              type="button"
              class="absolute flex h-6 cursor-pointer items-center gap-1 overflow-hidden rounded-control border px-1.5 text-2xs focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-focus"
              :class="[barClass(p.bar), canOpen(g.lane) ? '' : 'cursor-default']"
              :style="{ left: `${p.x}px`, width: `${p.w}px`, top: `${p.bar.row * ROW_H + 2}px` }"
              :aria-label="aria(p.bar)"
              :aria-disabled="!canOpen(g.lane) || undefined"
              :aria-busy="opening === p.bar.id || undefined"
              :data-timeline-bar="p.bar.id"
              :data-status="p.bar.status"
              @mouseenter="show(p.bar, g.lane, $event.currentTarget as HTMLElement)"
              @mouseleave="hide(p.bar)"
              @focus="show(p.bar, g.lane, $event.currentTarget as HTMLElement)"
              @blur="hide(p.bar)"
              @click="open(p.bar, g.lane)"
            >
              <StatusIcon :status="p.bar.status" :size="12" :animate="false" />
              <template v-if="p.w >= LABEL_MIN_W">
                <span class="min-w-0 truncate font-medium">{{ nameOf(p.bar) }}</span>
                <span v-if="p.w >= 150" class="tabular shrink-0 text-ink-muted">{{ spanText(p.bar) }}</span>
              </template>
            </button>
          </div>
        </div>
      </div>
    </div>

    <Teleport to="body">
      <div v-if="hovered" class="ccm-sheet pointer-events-none fixed z-50 w-[300px] p-2.5 text-xs" :style="{ left: `${Math.max(8, hovered.x)}px`, top: `${hovered.y}px` }" role="tooltip" data-timeline-tip>
        <p class="flex items-center gap-1.5 font-semibold text-ink">
          <StatusIcon :status="hovered.bar.status" :size="13" :animate="false" />
          <span class="min-w-0 truncate">{{ nameOf(hovered.bar) }}</span>
          <span class="ml-auto shrink-0 text-2xs font-normal" :class="statusMeta(hovered.bar.status).text">{{ t(statusMeta(hovered.bar.status).labelKey) }}</span>
        </p>
        <p v-if="hovered.bar.detail" class="mt-0.5 line-clamp-2 text-ink-muted">{{ hovered.bar.detail }}</p>
        <dl class="mt-1.5 grid grid-cols-[auto_1fr] gap-x-2 gap-y-0.5 text-2xs">
          <dt class="text-ink-faint">{{ t('timelineG9.length') }}</dt>
          <dd class="tabular text-ink">{{ spanText(hovered.bar) }}<span v-if="hovered.bar.running" class="text-ink-faint">, {{ t('timelineG9.running') }}</span></dd>
          <dt class="text-ink-faint">{{ clock(hovered.bar.startMs) }}</dt>
          <dd class="tabular text-ink">{{ t('timelineG9.calls', { n: hovered.bar.calls }, hovered.bar.calls) }}</dd>
          <template v-if="hovered.bar.tools.length">
            <dt class="text-ink-faint">{{ t('timelineG9.tools') }}</dt>
            <dd class="text-ink">{{ toolLine(hovered.bar) }}</dd>
          </template>
        </dl>
        <p class="mt-1.5 text-2xs text-ink-faint">{{ hovered.bar.files.length ? t('timelineG9.files') : t('timelineG9.noFiles') }}</p>
        <ul v-if="hovered.bar.files.length" class="mt-0.5 space-y-0.5 text-2xs">
          <li v-for="f in hovered.bar.files" :key="f.path" class="flex gap-1.5">
            <span class="shrink-0 text-ink-muted">{{ t(`timelineG9.${f.access}`) }}</span>
            <span class="min-w-0 truncate text-ink" :title="f.path">{{ f.path }}</span>
          </li>
          <li v-if="hovered.bar.filesMore" class="text-ink-faint">{{ t('timelineG9.filesMore', { n: hovered.bar.filesMore }) }}</li>
        </ul>
        <p class="mt-1.5 text-2xs text-ink-faint">{{ canOpen(hovered.lane) ? t('timelineG9.open') : t('timelineG9.noChat') }}</p>
      </div>
    </Teleport>

    <TimelineChatDialog :request="request" @close="request = null" />
  </section>
</template>
