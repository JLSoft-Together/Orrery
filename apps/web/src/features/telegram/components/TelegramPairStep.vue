<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Copy, ExternalLink, Link2, UserCheck } from 'lucide-vue-next'
import { openExternal } from '../../../core/lib/preview'
import { now, startClock } from '../../../core/lib/format'
import { countdown, pairLink } from '../lib/telegram'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'

const { t } = useI18n()
const tg = useTelegramStore()
const { note, say, setFail } = useTelegramPanel()
const state = computed(() => tg.state)

const pairLeft = computed(() => countdown(state.value?.pairUntil ?? null, now.value))
const pairExpired = computed(() => !!state.value?.pairUntil && state.value.pairUntil <= now.value)
const link = computed(() => (pairExpired.value ? null : pairLink(state.value?.bot, state.value?.pairCode)))
const pairCommand = computed(() => (state.value?.pairCode && state.value.bot ? `@${state.value.bot} pair ${state.value.pairCode}` : ''))
const pairing = ref(false)

async function pair(on: boolean): Promise<string | null> {
  if (on) startClock()
  pairing.value = true
  const res = await tg.pair(on)
  pairing.value = false
  if (setFail(res)) return null
  note.value = null
  return res.state.pairCode
}

async function openPair(): Promise<void> {
  const fresh = link.value ? null : await pair(true)
  const url = link.value ?? pairLink(state.value?.bot, fresh)
  if (url) void openExternal(url)
  else if (!state.value?.bot) say(t('tgSetup.pair.noBot'), true)
}

async function unpair(): Promise<void> {
  if (!setFail(await tg.unpair())) note.value = null
}

async function copyPair(): Promise<void> {
  try {
    await navigator.clipboard.writeText(pairCommand.value)
    say(t('telegram.receive.copied'))
  } catch {
    say(t('telegram.receive.copyFailed'), true)
  }
}

const qrSvg = ref('')
let qrRun = 0
watch(
  link,
  async (text) => {
    const id = ++qrRun
    if (!text) {
      qrSvg.value = ''
      return
    }
    const markup = await import('qrcode').then((m) => m.default.toString(text, { type: 'svg', margin: 1, errorCorrectionLevel: 'M' })).catch(() => '')
    if (id === qrRun) qrSvg.value = markup
  },
  { immediate: true },
)
</script>

<template>
  <Transition v-if="state" name="ccm-swap" mode="out-in">
    <div v-if="state.owner" key="owner" class="flex items-center gap-3" data-telegram-owner>
      <UserCheck :size="15" class="shrink-0 text-success" aria-hidden="true" />
      <div class="min-w-0 flex-1">
        <p class="truncate text-sm text-success" :title="state.owner.name">{{ t('telegram.receive.paired', { name: state.owner.name }) }}</p>
        <p class="mt-0.5 text-2xs text-ink-faint">{{ t('telegram.receive.unpairHint') }}</p>
      </div>
      <button type="button" class="ccm-btn-plain shrink-0 text-xs text-st-error" data-telegram-unpair @click="unpair">{{ t('telegram.receive.unpair') }}</button>
    </div>
    <div v-else-if="state.pairCode" key="code" class="flex flex-col gap-2 sm:flex-row sm:items-start sm:gap-4" data-telegram-pairing>
      <div
        v-if="qrSvg"
        class="size-32 shrink-0 self-center overflow-hidden rounded-inner bg-page p-1 sm:self-start [&>svg]:block [&>svg]:size-full"
        role="img"
        :aria-label="t('tgSetup.pair.qr')"
        data-telegram-pair-qr
        v-html="qrSvg"
      />
      <div class="flex min-w-0 flex-1 flex-col gap-2">
        <button type="button" class="ccm-btn self-start" :disabled="pairing || !link" data-telegram-pair-open @click="openPair">
          <ExternalLink :size="13" aria-hidden="true" />{{ t('tgSetup.pair.open') }}
        </button>
        <p class="text-2xs text-ink-faint">{{ t('tgSetup.pair.hint') }}</p>
        <div class="flex flex-wrap items-center gap-2">
          <p class="text-2xs tabular-nums" :class="pairExpired ? 'text-st-error' : 'text-ink-faint'" aria-live="off" data-telegram-pair-left>
            {{ pairExpired ? t('telegram.receive.expired') : t('telegram.receive.expires', { time: pairLeft }) }}
          </p>
          <button v-if="pairExpired" type="button" class="ccm-btn ml-auto text-xs" :disabled="pairing" @click="pair(true)">{{ t('telegram.receive.pair') }}</button>
          <button type="button" class="ccm-btn-plain text-xs" :class="pairExpired ? '' : 'ml-auto'" :disabled="pairing" data-telegram-pair-cancel @click="pair(false)">{{ t('telegram.receive.cancel') }}</button>
        </div>
        <p v-if="pairCommand && !pairExpired" class="flex flex-wrap items-center gap-2 text-2xs text-ink-faint">
          {{ t('tgSetup.pair.orGroup') }}
          <code class="min-w-0 truncate rounded-inner bg-fill px-1.5 py-px font-mono text-xs text-ink tabular-nums" :title="pairCommand" data-telegram-pair-code>{{ pairCommand }}</code>
          <button type="button" class="ccm-btn-plain shrink-0 text-xs" data-telegram-pair-copy @click="copyPair"><Copy :size="12" aria-hidden="true" />{{ t('telegram.receive.copy') }}</button>
        </p>
      </div>
    </div>
    <div v-else key="none" class="flex items-center gap-3" data-telegram-unpaired>
      <Link2 :size="15" class="shrink-0 text-ink-muted" aria-hidden="true" />
      <p class="min-w-0 flex-1 text-2xs text-ink-faint">{{ t('telegram.receive.pairHint') }}</p>
      <button type="button" class="ccm-btn shrink-0" :disabled="!state.configured || pairing" data-telegram-pair @click="openPair">
        <ExternalLink :size="13" aria-hidden="true" />{{ t('tgSetup.pair.open') }}
      </button>
    </div>
  </Transition>
</template>
