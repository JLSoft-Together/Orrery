<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Hourglass, X } from 'lucide-vue-next'
import { now } from '../../../core/lib/format'
import { isMac } from '../../../core/lib/platform'
import { shown, shownName } from '../../../core/lib/shareMode'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { displayTitle } from '../../../core/lib/title'
import StatusIcon from '../../../core/components/StatusIcon.vue'
import { usePaneInfo } from '../../workspace/composables/usePaneInfo'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { shortcutText } from '../../shortcuts/lib/shortcuts'
import { formatWaitMs, waitMinutes, type WaitRow } from '../lib/waitQueue'
import { useInboxStore } from '../stores/inbox'
import { useWaitQueueStore } from '../stores/waitQueue'

const { t } = useI18n()
const queue = useWaitQueueStore()
const inbox = useInboxStore()
const terminals = useTerminalsStore()
const workspace = useWorkspaceStore()
const info = usePaneInfo()

const keys = computed(() => shortcutText('wsOldestWait', isMac))

function titleOf(r: WaitRow): string {
  const x = r.terminalId ? terminals.byId[r.terminalId] : undefined
  if (x) return shownName(displayTitle(x))
  const pane = r.paneKey ? workspace.panes.find((p) => p.key === r.paneKey) : undefined
  return pane ? info.titleOf(pane) : ''
}

function minutesText(r: WaitRow): string {
  const m = waitMinutes(r.since, now.value)
  return m === null ? '' : t('waitQueue.minutes', { n: m })
}

function questionText(r: WaitRow): string {
  return shown(r.question) || t(`v104.inbox.reason.${r.reason}`)
}

function projectText(r: WaitRow): string {
  return r.project ? shownName(r.project) : ''
}
</script>

<template>
  <aside
    v-if="queue.open"
    class="ccm-sheet fixed top-14 right-3 bottom-12 z-40 flex w-[min(320px,calc(100vw-24px))] flex-col overflow-hidden"
    :aria-label="t('waitQueue.title')"
    data-wait-queue
    @keydown.esc.stop="queue.setOpen(false)"
  >
    <header class="flex h-10 shrink-0 items-center gap-2 border-b border-line pr-1.5 pl-3">
      <Hourglass :size="14" class="shrink-0 text-ink-muted" aria-hidden="true" />
      <h2 class="min-w-0 flex-1 truncate text-sm font-semibold text-ink">{{ t('waitQueue.title') }}</h2>
      <kbd class="hidden shrink-0 rounded-sm border border-line px-1 text-2xs font-normal text-ink-faint sm:inline-flex" :title="t('waitQueue.jumpTip', { keys })" data-wait-kbd>{{ keys }}</kbd>
      <button type="button" class="ccm-btn-plain shrink-0" :title="t('waitQueue.close')" :aria-label="t('waitQueue.close')" data-wait-close @click="queue.setOpen(false)">
        <X :size="14" aria-hidden="true" />
      </button>
    </header>
    <div class="ccm-scroll min-h-0 flex-1 overflow-x-hidden overflow-y-auto py-1" role="list" :aria-label="t('waitQueue.list')" data-wait-list>
      <p v-if="!queue.rows.length" class="px-4 py-6 text-center text-xs text-ink-muted" data-wait-empty>{{ t('waitQueue.empty') }}</p>
      <div v-for="(r, i) in queue.rows" :key="r.id" role="listitem" class="mx-1">
        <button
          type="button"
          class="ccm-press flex w-full min-w-0 cursor-pointer items-start gap-2 rounded-inner px-2 py-1.5 text-left hover:bg-fill focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent"
          :data-wait-row="r.id"
          :data-wait-oldest="i === 0 ? '' : undefined"
          @click="inbox.reveal(r.item)"
        >
          <StatusIcon status="waiting" :size="14" class="mt-0.5 shrink-0" />
          <span class="flex min-w-0 flex-1 flex-col">
            <span class="flex min-w-0 items-baseline gap-1.5">
              <span class="truncate text-xs font-medium text-ink">{{ titleOf(r) }}</span>
              <span v-if="projectText(r)" class="shrink-0 truncate text-2xs text-ink-faint">{{ projectText(r) }}</span>
            </span>
            <span class="line-clamp-2 text-2xs break-words text-ink-muted" :title="questionText(r)">{{ questionText(r) }}</span>
          </span>
          <span class="mt-0.5 shrink-0 text-2xs font-medium text-st-waiting tabular" data-wait-min>{{ minutesText(r) }}</span>
        </button>
      </div>
    </div>
    <footer class="shrink-0 border-t border-line px-3 py-2" data-wait-today>
      <p class="text-2xs font-semibold text-ink-faint">{{ t('waitQueue.today') }}</p>
      <p v-if="!queue.today.length" class="pt-0.5 text-2xs text-ink-muted">{{ t('waitQueue.todayEmpty') }}</p>
      <ul v-else class="pt-0.5">
        <li v-for="d in queue.today" :key="d.project" class="flex min-w-0 items-baseline gap-2 text-2xs" data-wait-total>
          <span class="min-w-0 flex-1 truncate text-ink-muted">{{ d.project ? shownName(d.project) : t('waitQueue.noProject') }}</span>
          <span class="shrink-0 text-ink tabular">{{ formatWaitMs(d.ms) }}</span>
        </li>
      </ul>
    </footer>
  </aside>
</template>
