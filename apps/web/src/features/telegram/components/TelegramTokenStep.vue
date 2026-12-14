<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleDashed, ExternalLink, Send, TriangleAlert } from 'lucide-vue-next'
import { isTelegramToken } from '@ccm/shared'
import { openExternal } from '../../../core/lib/preview'
import { BOTFATHER_URL } from '../lib/telegram'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'

const props = defineProps<{ open: boolean }>()
const { t } = useI18n()
const tg = useTelegramStore()
const { note, say, setFail, testing, test } = useTelegramPanel()
const state = computed(() => tg.state)

const token = ref('')
const checking = ref(false)
const confirmClear = ref(false)
let confirmTimer: ReturnType<typeof setTimeout> | null = null
function resetConfirm(): void {
  if (confirmTimer) clearTimeout(confirmTimer)
  confirmTimer = null
  confirmClear.value = false
}
watch(
  () => props.open,
  (open) => {
    if (open) return
    token.value = ''
    resetConfirm()
  },
)
onBeforeUnmount(resetConfirm)

const status = computed(() =>
  state.value?.configured ? (state.value.bot ? t('telegram.tokenSaved', { bot: state.value.bot }) : t('telegram.tokenSavedNoName')) : t('telegram.tokenNone'),
)

async function saveToken(): Promise<void> {
  const value = token.value.trim()
  if (!value || checking.value) return
  checking.value = true
  const res = await tg.set({ token: value })
  checking.value = false
  if (setFail(res)) return
  token.value = ''
  if (res.state.bot) say(t('tgSetup.bot.ok', { bot: `@${res.state.bot}` }))
  else say(t('tgSetup.bot.offline'), true)
}

watch(token, (v) => {
  if (isTelegramToken(v.trim()) && state.value?.keychain) void saveToken()
})

function askClear(): void {
  confirmClear.value = true
  if (confirmTimer) clearTimeout(confirmTimer)
  confirmTimer = setTimeout(resetConfirm, 6000)
}

async function clearToken(): Promise<void> {
  resetConfirm()
  if (!setFail(await tg.set({ token: '' }))) note.value = null
}
</script>

<template>
  <form v-if="state" class="flex flex-col gap-2" autocomplete="off" @submit.prevent="saveToken">
    <div class="flex flex-wrap items-center gap-2 text-xs">
      <button type="button" class="ccm-btn-plain text-xs" data-telegram-botfather @click="openExternal(BOTFATHER_URL)"><ExternalLink :size="12" aria-hidden="true" />{{ t('tgSetup.bot.open') }}</button>
      <span class="text-2xs text-ink-faint">{{ t('tgSetup.bot.hint') }}</span>
    </div>
    <div class="flex items-center gap-2 text-xs">
      <span class="text-ink-muted">{{ t('telegram.token') }}</span>
      <Transition name="ccm-swap" mode="out-in">
        <span :key="checking ? 'checking' : status" class="inline-flex min-w-0 items-center gap-1 truncate" :class="state.configured ? 'text-success' : 'text-ink-faint'" data-telegram-token-status>
          <CircleCheck v-if="state.configured && !checking" :size="13" class="shrink-0" aria-hidden="true" /><CircleDashed v-else :size="13" class="shrink-0" :class="checking ? 'ccm-spin' : ''" aria-hidden="true" />{{ checking ? t('tgSetup.bot.checking') : status }}
        </span>
      </Transition>
    </div>
    <input
      v-model="token"
      type="password"
      spellcheck="false"
      maxlength="200"
      :aria-label="t('telegram.token')"
      :placeholder="t('telegram.tokenPlaceholder')"
      :disabled="!state.keychain || checking"
      class="ccm-field font-mono text-xs"
      data-telegram-token
    />
    <div class="flex flex-wrap items-center gap-2">
      <button type="submit" class="ccm-btn" :disabled="!token.trim() || !state.keychain || checking" data-telegram-save>{{ t('telegram.save') }}</button>
      <Transition name="ccm-swap" mode="out-in">
        <span v-if="state.configured && confirmClear" key="sure" class="inline-flex flex-wrap items-center gap-1" role="group" :aria-label="t('telegram.clearAsk')" data-telegram-clear-confirm>
          <span class="inline-flex items-center gap-1 text-2xs text-st-error"><TriangleAlert :size="12" class="shrink-0" aria-hidden="true" />{{ t('telegram.clearAsk') }}</span>
          <button type="button" class="ccm-btn-plain text-xs text-st-error" data-telegram-clear-yes @click="clearToken">{{ t('telegram.clearYes') }}</button>
          <button type="button" class="ccm-btn-plain text-xs" data-telegram-clear-no @click="resetConfirm">{{ t('telegram.clearNo') }}</button>
        </span>
        <button v-else-if="state.configured" key="ask" type="button" class="ccm-btn-plain text-xs" data-telegram-clear @click="askClear">{{ t('telegram.clear') }}</button>
      </Transition>
      <button type="button" class="ccm-btn ml-auto" :disabled="!state.configured || testing !== null" data-telegram-test @click="test()">
        <Send :size="13" aria-hidden="true" />{{ testing === '' ? t('telegram.testing') : t('telegram.test') }}
      </button>
    </div>
  </form>
</template>
