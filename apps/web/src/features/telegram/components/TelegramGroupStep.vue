<script setup lang="ts">
import { computed, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import { RefreshCw, ShieldAlert, ShieldCheck, UsersRound } from 'lucide-vue-next'
import { openExternal } from '../../../core/lib/preview'
import { groupLink } from '../lib/telegram'
import { useTelegramStore } from '../stores/telegram'
import { useTopicMap } from '../composables/useTopicMap'
import AppSelect from '../../../core/components/AppSelect.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const { chatOptions, pickChat, scan, scanError } = useTopicMap()
const state = computed(() => tg.state)
const addLink = computed(() => groupLink(state.value?.bot))

let waiting = false
function onBack(): void {
  if (!waiting || document.visibilityState !== 'visible') return
  waiting = false
  void scan()
}
window.addEventListener('focus', onBack)
document.addEventListener('visibilitychange', onBack)
onBeforeUnmount(() => {
  window.removeEventListener('focus', onBack)
  document.removeEventListener('visibilitychange', onBack)
})

function addToGroup(): void {
  if (!addLink.value) return
  waiting = true
  void openExternal(addLink.value)
}
</script>

<template>
  <div v-if="state" class="flex flex-col gap-2">
    <div class="flex flex-wrap items-center gap-2">
      <button type="button" class="ccm-btn" :disabled="!addLink" data-telegram-add-group @click="addToGroup">
        <UsersRound :size="13" aria-hidden="true" />{{ t('tgSetup.group.add') }}
      </button>
      <button type="button" class="ccm-btn-plain text-xs" :disabled="!state.configured || tg.scanning" data-telegram-scan @click="scan">
        <RefreshCw :size="13" :class="tg.scanning ? 'ccm-spin' : ''" aria-hidden="true" />{{ tg.scanning ? t('telegram.scanning') : t('telegram.scan') }}
      </button>
      <AppSelect v-if="chatOptions.length > 1" :model-value="tg.chatId" :options="chatOptions" :label="t('telegram.groups')" size="sm" class="min-w-0" data-telegram-chat @update:model-value="pickChat" />
    </div>
    <p class="text-2xs text-ink-faint">{{ t('tgSetup.group.hint') }}</p>
    <p v-if="scanError" class="text-2xs text-st-error" role="alert">{{ scanError }}</p>
    <p v-else-if="tg.chats && !tg.chats.length" class="text-2xs text-ink-muted" data-telegram-no-chats>{{ t('telegram.noChats') }}</p>
    <Transition name="ccm-swap" mode="out-in">
      <div v-if="tg.chat" :key="tg.chat.chatId" class="flex flex-col gap-1.5 rounded-inner border border-line px-2 py-1.5" data-telegram-chat-info>
        <div class="flex flex-wrap items-center gap-1.5">
          <span class="min-w-0 truncate text-sm font-medium" :title="tg.chat.title">{{ tg.chat.title }}</span>
          <span class="rounded-full bg-fill px-1.5 py-px text-2xs text-ink-muted">{{ tg.chat.isForum ? t('telegram.forum') : t('telegram.notForum') }}</span>
          <span v-if="tg.chat.botAdmin" class="inline-flex items-center gap-1 rounded-full bg-fill px-1.5 py-px text-2xs text-success" data-telegram-admin>
            <ShieldCheck :size="12" aria-hidden="true" />{{ t('telegram.admin') }}
          </span>
          <span v-else class="inline-flex items-center gap-1 rounded-full bg-fill px-1.5 py-px text-2xs text-warning" data-telegram-not-admin>
            <ShieldAlert :size="12" aria-hidden="true" />{{ t('telegram.notAdmin') }}
          </span>
          <span class="ml-auto text-2xs text-ink-faint tabular-nums">{{ t('telegram.topicsCount', { n: tg.chat.topics.length }) }}</span>
        </div>
        <p v-if="!tg.chat.botAdmin" class="text-2xs leading-relaxed text-ink-muted">{{ t('telegram.notAdminHint') }}</p>
      </div>
    </Transition>
  </div>
</template>
