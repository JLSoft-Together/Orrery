<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Inbox } from 'lucide-vue-next'
import { isMac } from '../../../core/lib/platform'
import { askedShortcutText, shortcutText } from '../../shortcuts/lib/shortcuts'
import { useInboxStore } from '../stores/inbox'

const { t } = useI18n()
const inbox = useInboxStore()
const chip = ref<HTMLButtonElement | null>(null)

const TONE = { waiting: 'text-st-waiting!', error: 'text-st-error!', warning: 'text-warning!', muted: 'text-ink-muted!' } as const
const tip = computed(() => t('v104.inbox.chipTip', { keys: shortcutText('wsAttention', isMac), next: askedShortcutText(isMac) }))

function onClick(): void {
  inbox.toggle(chip.value)
}
</script>

<template>
  <button
    v-if="inbox.count"
    ref="chip"
    type="button"
    class="ccm-btn shrink-0"
    :class="TONE[inbox.tone]"
    :title="tip"
    aria-haspopup="dialog"
    :aria-expanded="inbox.open && inbox.trigger === chip"
    :data-tone="inbox.tone"
    data-inbox-chip
    @click="onClick"
  >
    <Inbox :size="14" aria-hidden="true" />
    <span class="tabular">{{ t('v104.inbox.chip', { n: inbox.count }) }}</span>
    <kbd class="ccm-next-kbd ml-0.5 hidden rounded-sm border border-current px-1 text-2xs font-normal opacity-80 sm:inline-flex" aria-hidden="true" data-inbox-kbd>{{ shortcutText('wsAsked', isMac) }}</kbd>
  </button>
</template>
