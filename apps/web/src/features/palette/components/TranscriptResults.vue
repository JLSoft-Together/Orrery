<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { CornerDownLeft, FileText, LoaderCircle, MessageSquareText, Play, Wrench } from 'lucide-vue-next'
import { highlightSegments, promptSearchTerms, type TranscriptHitKind } from '@ccm/shared'
import { relativeTime, now } from '../../../core/lib/format'
import { keyCombo } from '../../shortcuts/lib/shortcuts'
import { isMac } from '../../../core/lib/platform'
import type { TranscriptStatus } from '../composables/useTranscriptSearch'
import type { TranscriptProjectGroup } from '../lib/transcriptSearch'

const props = defineProps<{
  query: string
  groups: TranscriptProjectGroup[]
  count: number
  active: number
  status: TranscriptStatus
  filesDone: number
  filesTotal: number
  chat: boolean
}>()
const emit = defineEmits<{ hover: [index: number]; choose: [index: number, alt: boolean] }>()
const { t, locale } = useI18n()

const ICONS: Record<TranscriptHitKind, typeof FileText> = { text: MessageSquareText, tool: Wrench, file: FileText }
const terms = computed(() => promptSearchTerms(props.query))
const minute = computed(() => Math.floor(now.value / 60_000))

const statusText = computed(() => {
  const s = props.status
  if (s === 'searching') return t('paletteF3.status.searching', { done: props.filesDone, total: props.filesTotal })
  if (s === 'done') return t('paletteF3.status.done', { n: props.filesDone })
  if (s === 'timeout') return t('paletteF3.status.timeout', { done: props.filesDone, total: props.filesTotal })
  return t(`paletteF3.status.${s}`)
})
const emptyText = computed(() => (props.status === 'done' || props.status === 'timeout' ? t('paletteF3.empty', { q: props.query }) : null))
const ago = (iso: string): string | null => {
  const ms = Date.parse(iso)
  return Number.isFinite(ms) ? relativeTime(ms, locale.value, (minute.value + 1) * 60_000) : null
}
const shortId = (id: string): string => id.slice(0, 8)
</script>

<template>
  <div class="flex flex-col" data-transcript-results>
    <p class="flex items-center gap-2 px-3 pt-2 pb-1 text-2xs text-ink-faint" role="status" aria-live="polite" data-transcript-status>
      <LoaderCircle v-if="status === 'searching'" :size="12" class="shrink-0 animate-spin motion-reduce:animate-none" aria-hidden="true" />
      <span class="min-w-0 truncate">{{ statusText }}</span>
    </p>
    <p v-if="!count && emptyText" class="px-3 py-10 text-center text-sm text-ink-muted">{{ emptyText }}</p>
    <div v-for="g in groups" :key="g.key" role="group" :aria-label="g.name" class="pt-3">
      <p class="truncate px-3 pb-1 text-2xs font-medium text-ink-faint" :title="g.cwd">{{ g.name }}</p>
      <div v-for="sg in g.sessions" :key="`${sg.session.agent}:${sg.session.sessionId}`" class="pb-1">
        <p class="flex min-w-0 items-center gap-2 px-3 pt-1 pb-0.5 text-2xs text-ink-muted" data-transcript-session>
          <span class="min-w-0 truncate font-medium text-ink">{{ sg.session.title ?? shortId(sg.session.sessionId) }}</span>
          <span class="shrink-0">{{ t(`paletteF3.agent.${sg.session.agent}`) }}</span>
          <span v-if="ago(sg.session.lastAt)" class="ml-auto shrink-0 tabular">{{ ago(sg.session.lastAt) }}</span>
        </p>
        <div class="flex flex-col gap-0.5">
          <div
            v-for="row in sg.rows"
            :id="`palette-opt-${row.index}`"
            :key="row.index"
            role="option"
            :data-index="row.index"
            :aria-selected="row.index === active"
            class="flex cursor-pointer items-start gap-3 rounded-inner px-3 py-1.5"
            :class="row.index === active ? 'bg-accent text-on-accent' : 'text-ink'"
            data-transcript-row
            @mousemove="emit('hover', row.index)"
            @click="emit('choose', row.index, $event.shiftKey)"
          >
            <span class="inline-flex size-7 shrink-0 items-center justify-center" :title="t(`paletteF3.kind.${row.hit.kind}`)">
              <component :is="ICONS[row.hit.kind]" :size="15" :class="row.index === active ? 'text-on-accent' : 'text-ink-faint'" aria-hidden="true" />
              <span class="sr-only">{{ t(`paletteF3.kind.${row.hit.kind}`) }}</span>
            </span>
            <span class="min-w-0 flex-1">
              <span
                v-for="(line, li) in row.hit.lines"
                :key="li"
                class="block truncate"
                :class="li === 0 ? 'text-sm' : ['mt-0.5 text-2xs', row.index === active ? 'text-on-accent' : 'text-ink-faint']"
                ><template v-for="(p, pi) in highlightSegments(line, terms)" :key="pi"
                  ><mark v-if="p.hit" class="bg-transparent font-semibold" :class="row.index === active ? 'text-on-accent' : 'text-accent-ink'">{{ p.text }}</mark
                  ><template v-else>{{ p.text }}</template></template
                ></span
              >
            </span>
            <span v-if="row.index === active" class="hidden shrink-0 items-center gap-2 self-center text-2xs text-on-accent sm:inline-flex">
              <span class="inline-flex items-center gap-1"
                ><Play :size="12" aria-hidden="true" />{{ t('paletteF3.resume') }}
                <kbd class="rounded-inner bg-on-accent/20 px-1 font-sans">{{ keyCombo(['Shift', 'Enter'], isMac) }}</kbd></span
              >
              <span class="inline-flex items-center gap-1"
                >{{ chat ? (row.hit.turn === null ? t('paletteF3.openEnd') : t('paletteF3.open')) : t('paletteF3.resume') }}
                <kbd class="inline-flex items-center rounded-inner bg-on-accent/20 px-1 py-px"><CornerDownLeft :size="12" aria-hidden="true" /></kbd></span
              >
            </span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
