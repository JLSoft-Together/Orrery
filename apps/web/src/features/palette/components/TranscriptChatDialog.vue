<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { MessageSquareText, X } from 'lucide-vue-next'
import { retireOverlay } from '../../../core/lib/motion'
import { ChatView, type ChatTarget } from '../../chat'
import { projectName, type TranscriptChatRequest } from '../lib/transcriptSearch'

const props = defineProps<{ request: TranscriptChatRequest | null }>()
const emit = defineEmits<{ close: []; openFile: [path: string] }>()
const { t } = useI18n()
const sheet = ref<HTMLElement | null>(null)
let restoreFocus: HTMLElement | null = null

const target = computed<ChatTarget | null>(() => {
  const s = props.request?.session
  return s ? { key: `transcript-chat:${s.agent}:${s.sessionId}`, agent: s.agent, session: s.sessionId, cwd: s.cwd } : null
})
const agentName = computed(() => (props.request ? t(`paletteF3.agent.${props.request.session.agent}`) : ''))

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
    sheet.value?.querySelector<HTMLElement>('[data-transcript-chat-close]')?.focus()
  },
)
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div v-if="request && target" class="ccm-scrim fixed inset-0 z-50 flex items-start justify-center px-3 pt-[6vh] sm:px-4" @mousedown.self="emit('close')">
        <div
          ref="sheet"
          role="dialog"
          aria-modal="true"
          aria-labelledby="transcript-chat-title"
          class="ccm-sheet flex h-[82vh] w-full max-w-[760px] flex-col overflow-hidden"
          data-transcript-chat
          @keydown.esc.stop="emit('close')"
        >
          <header class="flex shrink-0 items-center gap-2 border-b border-line px-4 py-2.5">
            <MessageSquareText :size="16" class="shrink-0 text-ink-muted" aria-hidden="true" />
            <div class="min-w-0 flex-1">
              <h2 id="transcript-chat-title" class="truncate text-sm font-semibold text-ink">
                {{ request.session.title ?? t('paletteF3.chatTitle', { agent: agentName, project: projectName(request.session.cwd) }) }}
              </h2>
              <p class="truncate text-xs text-ink-faint">{{ t('paletteF3.chatSub') }}</p>
            </div>
            <button type="button" class="ccm-btn-plain shrink-0" :title="t('paletteF3.close')" :aria-label="t('paletteF3.close')" data-transcript-chat-close @click="emit('close')">
              <X :size="14" aria-hidden="true" />
            </button>
          </header>
          <div class="min-h-0 flex-1">
            <ChatView :target="target" :active="true" :agent-label="agentName" :focus-turn="request.turn" @open-file="(p) => emit('openFile', p)" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
