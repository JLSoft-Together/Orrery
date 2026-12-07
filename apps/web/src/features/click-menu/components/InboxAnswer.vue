<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Check } from 'lucide-vue-next'
import type { InboxItem } from '../lib/inbox'
import { optionLabel } from '../lib/inboxAnswer'
import { useInboxAnswerStore, type InboxAnswerResult } from '../stores/inboxAnswer'
import { useMenuQueueStore } from '../stores/menuQueue'

const props = defineProps<{ item: InboxItem; name: string }>()
const { t } = useI18n()
const answer = useInboxAnswerStore()
const queue = useMenuQueueStore()
const text = ref('')
const failure = ref<InboxAnswerResult | null>(null)

const plan = computed(() => answer.planOf(props.item))
const sent = computed(() => answer.isSent(props.item))
const kind = computed(() => (props.item.paneKey ? (queue.entryOf(props.item.paneKey)?.menu ?? null) : null))
const canSend = computed(() => !sent.value && text.value.trim() !== '')
const failureText = computed(() => (failure.value && failure.value !== 'sent' && failure.value !== 'empty' ? t(`v117.inboxAnswer.${failure.value}`) : ''))

async function pick(sig: string, index: number): Promise<void> {
  failure.value = null
  failure.value = await answer.pick(props.item, sig, index)
}

function keepKeys(e: KeyboardEvent): void {
  if (e.key !== 'Escape') e.stopPropagation()
}

function send(): void {
  if (!canSend.value) return
  const res = answer.sendText(props.item, text.value)
  failure.value = res
  if (res === 'sent') text.value = ''
}
</script>

<template>
  <span v-if="plan" class="mt-1 flex min-w-0 flex-wrap items-center gap-1" role="group" :aria-label="t('v117.inboxAnswer.group', { name })" data-inbox-answer @click.stop @keydown="keepKeys">
    <template v-if="plan.kind === 'options'">
      <button
        v-for="o in plan.options"
        :key="o.index"
        type="button"
        class="ccm-btn h-6 max-w-full truncate px-2 text-2xs"
        :class="o.primary ? 'ccm-btn-primary' : ''"
        :disabled="sent"
        :data-inbox-answer-option="o.index"
        @click="pick(plan.sig, o.index)"
      >
        <span class="min-w-0 truncate" :title="o.label">{{ kind ? optionLabel(kind, o) : o.label }}</span>
      </button>
    </template>
    <template v-else>
      <input
        v-model="text"
        type="text"
        class="ccm-field h-6 min-w-0 flex-1 text-2xs"
        :placeholder="t('v117.inboxAnswer.placeholder')"
        :aria-label="t('v117.inboxAnswer.field', { name })"
        :disabled="sent"
        maxlength="500"
        data-inbox-answer-text
        @keydown.enter.prevent="send"
      />
      <button type="button" class="ccm-btn ccm-btn-primary h-6 px-2 text-2xs" :disabled="!canSend" data-inbox-answer-send @click="send">{{ t('v117.inboxAnswer.send') }}</button>
    </template>
    <span v-if="sent" class="flex items-center gap-1 text-2xs text-st-done" data-inbox-answer-sent><Check :size="12" aria-hidden="true" />{{ t('v117.inboxAnswer.sent') }}</span>
    <span v-else-if="failureText" class="text-2xs text-warning" role="status" data-inbox-answer-error>{{ failureText }}</span>
  </span>
</template>
