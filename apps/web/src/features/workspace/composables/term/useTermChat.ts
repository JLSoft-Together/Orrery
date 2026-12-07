import { computed, nextTick, ref, watch, type ComputedRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { PtyPreset } from '@ccm/shared'
import { useTerminalsStore } from '../../../../core/stores/terminals'
import { hasChatView, type ChatTarget } from '../../../chat/feed'
import type { TermHandles, TermPaneProps } from './types'

export function useTermChat(props: TermPaneProps, h: TermHandles, o: { preset: ComputedRef<PtyPreset>; cwd: ComputedRef<string | undefined>; findOpen: Ref<boolean> }) {
  const { t } = useI18n()
  const terminals = useTerminalsStore()
  const chatOn = ref(false)
  const canChat = computed(() => hasChatView && (o.preset.value === 'claude' || o.preset.value === 'codex'))
  const chatTarget = computed<ChatTarget | null>(() => {
    if (!canChat.value) return null
    const term = props.pane.terminalId ? terminals.byId[props.pane.terminalId] : undefined
    const agent = o.preset.value === 'codex' ? 'codex' : 'claude'
    const own = agent === 'claude' ? term?.claudeSessionId : (term?.codexSessionId ?? (term?.id.startsWith('codex:') ? term.id.slice(6) : undefined))
    return { key: props.pane.key, agent, session: own ?? props.pane.agentSessionId ?? '', cwd: term?.cwd ?? o.cwd.value ?? '' }
  })
  const chatLabel = computed(() => t(chatOn.value ? 'chatView.toTerminal' : 'chatView.toChat'))
  watch(canChat, (ok) => {
    if (!ok) chatOn.value = false
  })
  function toggleChat(): void {
    chatOn.value = !chatOn.value
    if (chatOn.value) o.findOpen.value = false
    else void nextTick(() => h.term?.focus())
  }
  return { chatOn, canChat, chatTarget, chatLabel, toggleChat }
}
