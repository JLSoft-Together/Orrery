<script setup lang="ts">
import { computed, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import { Clock, Moon, Pause, Play, Sun } from 'lucide-vue-next'
import { useAttachmentsStore } from '../../agent-tools/stores/attachments'
import { usePaneInfo } from '../composables/usePaneInfo'
import { PtyConnection } from '../lib/ptyClient'
import { useSleepStore } from '../stores/sleep'
import { useWorkspaceStore, type Pane } from '../stores/workspace'

const props = defineProps<{ pane: Pane }>()
const { t } = useI18n()
const workspace = useWorkspaceStore()
const attachments = useAttachmentsStore()
const info = usePaneInfo()
const sleep = useSleepStore()

const name = computed(() => info.titleOf(props.pane) ?? props.pane.key)
const status = computed(() => info.statusOf(props.pane))
const tone = computed(() => {
  if (status.value === 'waiting') return { icon: Clock, text: t('heavy.waiting'), cls: 'ccm-chip-waiting text-st-waiting' }
  if (status.value === 'working') return { icon: Play, text: t('heavy.working'), cls: 'ccm-chip-working text-st-working' }
  return { icon: Pause, text: t('heavy.quiet'), cls: 'ccm-chip-quiet text-ink-muted' }
})

onBeforeUnmount(() => {
  if (workspace.panes.some((p) => p.key === props.pane.key)) return
  if (props.pane.sessionId) void PtyConnection.killById(props.pane.sessionId)
  attachments.drop(props.pane.key)
})

function wake(): void {
  sleep.wake([props.pane.key])
}
</script>

<template>
  <section
    class="flex min-h-0 min-w-0 cursor-pointer items-center justify-center rounded-card bg-well p-4 opacity-70 shadow-card transition-opacity duration-(--ccm-dur-base) ease-out-quint hover:opacity-100"
    :data-pane="pane.key"
    data-pane-asleep
    :aria-label="name"
    @click="wake"
  >
    <div class="flex max-w-80 flex-col items-center gap-2 text-center">
      <Moon :size="22" class="text-ink-faint" aria-hidden="true" />
      <p class="max-w-full truncate text-sm font-semibold text-ink">{{ name }}</p>
      <p class="text-xs text-ink-muted tabular">{{ t('heavy.card', { mb: sleep.freedMb(pane.key) }) }}</p>
      <span class="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-2xs" :class="tone.cls" data-asleep-status>
        <component :is="tone.icon" :size="10" aria-hidden="true" />{{ tone.text }}
      </span>
      <p class="text-2xs text-ink-faint">{{ t('heavy.cardHint') }}</p>
      <button type="button" class="ccm-btn ccm-btn-primary mt-1" :aria-label="t('heavy.wakeAria', { name })" data-pane-unsleep @click.stop="wake">
        <Sun :size="14" aria-hidden="true" />{{ t('heavy.wake') }}
      </button>
    </div>
  </section>
</template>
