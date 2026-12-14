<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { MessageSquareText, X } from 'lucide-vue-next'
import { ChatView, type ChatTarget } from '../../chat'
import { retireOverlay } from '../../../core/lib/motion'

export interface TimelineChatRequest {
  target: ChatTarget
  turn: number | null
  label: string
}

const props = defineProps<{ request: TimelineChatRequest | null }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const sheet = ref<HTMLElement | null>(null)
let restoreFocus: HTMLElement | null = null

watch(
  () => props.request,
  async (req, old) => {
    if (!req) {
      if (restoreFocus?.isConnected) restoreFocus.focus()
      restoreFocus = null
      return
    }
    if (!old) restoreFocus = document.activeElement as HTMLElement | null
    await nextTick()
    sheet.value?.querySelector<HTMLElement>('[data-timeline-chat-close]')?.focus()
  },
)
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div v-if="request" class="ccm-scrim fixed inset-0 z-50 flex items-start justify-center px-3 pt-[6vh] sm:px-4" @mousedown.self="emit('close')">
        <div
          ref="sheet"
          role="dialog"
          aria-modal="true"
          aria-labelledby="timeline-chat-title"
          class="ccm-sheet flex h-[82vh] w-full max-w-[760px] flex-col overflow-hidden"
          data-timeline-chat
          @keydown.esc.stop="emit('close')"
        >
          <header class="flex shrink-0 items-center gap-2 border-b border-line px-4 py-2.5">
            <MessageSquareText :size="16" class="shrink-0 text-ink-muted" aria-hidden="true" />
            <div class="min-w-0 flex-1">
              <h2 id="timeline-chat-title" class="truncate text-sm font-semibold text-ink">{{ t('timelineG9.chatTitle', { label: request.label }) }}</h2>
              <p class="truncate text-xs text-ink-faint">{{ t('timelineG9.chatSub') }}</p>
            </div>
            <button type="button" class="ccm-btn-plain shrink-0" :title="t('timelineG9.close')" :aria-label="t('timelineG9.close')" data-timeline-chat-close @click="emit('close')">
              <X :size="14" aria-hidden="true" />
            </button>
          </header>
          <div class="min-h-0 flex-1">
            <ChatView :target="request.target" :active="true" :agent-label="request.target.agent" :focus-turn="request.turn" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
