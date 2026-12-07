<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Columns2, LoaderCircle } from 'lucide-vue-next'
import StatusIcon from '../../../../core/components/StatusIcon.vue'
import { statusMeta } from '../../../../core/lib/status'
import { waitDisplay } from '../../../../core/lib/wait'
import { useTurnChanges } from '@features/git'
import { useMenuQueueStore } from '@features/click-menu'
import type { RailRow } from '../../../rail/lib/railModel'
import { STAGE_BADGE, STAGE_WORD } from '../../lib/stageList'
import { usePaneInfo } from '../../composables/usePaneInfo'
import { workCwd } from '../../stores/workspace'

const props = defineProps<{ row: RailRow; project?: string; shown: boolean; focused: boolean; beside: boolean }>()
const emit = defineEmits<{ pick: [key: string, side: boolean]; side: [key: string]; grab: [e: PointerEvent, key: string, name: string] }>()

const { t } = useI18n()
const info = usePaneInfo()
const menus = useMenuQueueStore()
const turns = useTurnChanges()

const badge = computed(() => STAGE_BADGE[props.row.state])
const tone = computed(() => statusMeta(badge.value).text)
const word = computed(() => t(`stageV118.state.${STAGE_WORD[props.row.state]}`))
const name = computed(() => (props.project ? `${props.row.ordinal}, ${props.project}` : props.row.ordinal))
const question = computed(() => {
  if (props.row.state !== 'asked') return null
  const q = menus.entries.find((m) => m.paneKey === props.row.paneKey)?.question?.trim()
  if (q) return q
  const s = info.sessionOf(props.row.pane)
  return s?.status === 'waiting' ? (waitDisplay(s.waitingFor, undefined, t)?.text ?? null) : null
})
const diff = computed(() => {
  const d = info.activityOf(props.row.pane)?.diff
  return d && d.files > 0 ? d : null
})
const diffTitle = computed(() => (diff.value ? t('workspace.activity.diffTitle', { files: diff.value.files, ins: diff.value.insertions, del: diff.value.deletions }, diff.value.files) : ''))
const label = computed(() => [word.value, name.value, props.row.task, question.value].filter(Boolean).join(', '))

function onClick(e: MouseEvent): void {
  emit('pick', props.row.paneKey, e.ctrlKey || e.metaKey)
}

function openDiff(): void {
  const pane = props.row.pane
  if (pane.terminalId) turns.open(pane.terminalId, workCwd(pane) ?? undefined)
}
</script>

<template>
  <div
    class="group/srow relative flex min-w-0 flex-col rounded-inner px-2 py-1 transition-colors duration-(--ccm-dur-fast)"
    :class="[shown ? 'bg-selection text-ink' : 'text-ink-muted hover:bg-fill hover:text-ink', row.state === 'asked' ? 'outline-1 -outline-offset-1 outline-st-waiting' : '']"
    data-stage-row
    :data-pane="row.paneKey"
    :data-state="row.state"
    :data-shown="shown || undefined"
    @pointerdown="emit('grab', $event, row.paneKey, name)"
  >
    <span v-if="focused" class="pointer-events-none absolute inset-y-1 left-0 w-0.5 rounded-full bg-accent" aria-hidden="true" />
    <button
      type="button"
      class="absolute inset-0 cursor-pointer rounded-inner outline-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-focus"
      :aria-label="label"
      :aria-current="focused ? 'true' : undefined"
      :aria-pressed="shown"
      :title="beside ? `${label}\n${t('stageV118.openBesideHint')}` : label"
      data-stage-pick
      @click="onClick"
    />
    <span class="pointer-events-none flex min-w-0 items-center gap-2 text-xs">
      <span class="inline-flex w-[4.25rem] shrink-0 items-center gap-1 font-medium" :class="tone" data-stage-state>
        <LoaderCircle v-if="row.state === 'starting'" :size="12" class="ccm-spin" aria-hidden="true" />
        <StatusIcon v-else :status="badge" :size="12" :animate="false" />
        <span class="truncate">{{ word }}</span>
      </span>
      <span class="min-w-0 flex-1 truncate" :class="focused ? 'font-semibold' : ''" data-stage-name>{{ name }}</span>
      <button
        v-if="diff"
        type="button"
        class="pointer-events-auto relative z-10 shrink-0 cursor-pointer rounded-[4px] px-1 text-[11px] tabular-nums hover:bg-fill-strong disabled:cursor-default"
        :title="diffTitle"
        :aria-label="diffTitle"
        :disabled="!row.pane.terminalId"
        data-stage-diff
        @pointerdown.stop
        @click.stop="openDiff"
      >
        <span class="text-diff-add">+{{ diff.insertions }}</span> <span class="text-diff-del">-{{ diff.deletions }}</span>
      </button>
      <button
        v-if="beside && !shown"
        type="button"
        class="pointer-events-auto absolute top-1 right-1 z-10 inline-flex h-5 cursor-pointer items-center gap-1 rounded-[5px] bg-raised px-1.5 text-[11px] text-ink-muted opacity-0 shadow-sm transition-opacity duration-(--ccm-dur-fast) group-hover/srow:opacity-100 group-focus-within/srow:opacity-100 hover:bg-fill-strong hover:text-ink focus-visible:opacity-100"
        :title="t('stageV118.openBesideHint')"
        data-stage-beside
        @pointerdown.stop
        @click.stop="emit('side', row.paneKey)"
      >
        <Columns2 :size="11" aria-hidden="true" />{{ t('stageV118.openBeside') }}
      </button>
    </span>
    <span v-if="question" class="pointer-events-none mt-0.5 truncate pl-[4.75rem] text-[11px] text-st-waiting" data-stage-question>{{ question }}</span>
  </div>
</template>
