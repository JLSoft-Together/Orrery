<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleDashed, ExternalLink, FileUp, Hash, Pin, Terminal } from 'lucide-vue-next'
import { DEFAULT_TELEGRAM_SUMMARY, isHhmm, type TelegramSummary } from '@ccm/shared'
import { SettingAdvanced } from '@features/settings'
import { openExternal } from '../../../core/lib/preview'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'
import ToggleSwitch from '../../../core/components/ToggleSwitch.vue'
import TelegramAccountScan from './TelegramAccountScan.vue'
import TelegramMembers from './TelegramMembers.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const { patch, setFail, say, note } = useTelegramPanel()
const state = computed(() => tg.state)

const TG_APPS_URL = 'https://my.telegram.org/apps'
const apiId = ref('')
const apiHash = ref('')
const bigKeys = computed(() => !!state.value?.bigFiles.apiId && !!state.value?.bigFiles.hasHash)
const canSaveBig = computed(() => /^\d{1,10}$/.test(apiId.value.trim()) && /^[0-9a-f]{32}$/i.test(apiHash.value.trim()))

async function saveBig(): Promise<void> {
  if (setFail(await tg.set({ apiId: Number(apiId.value.trim()), apiHash: apiHash.value.trim(), bigFiles: true }))) return
  apiId.value = ''
  apiHash.value = ''
  note.value = null
}

const summary = computed(() => state.value?.summary ?? DEFAULT_TELEGRAM_SUMMARY)
function setSummary(p: Partial<TelegramSummary>): void {
  void patch({ summary: { ...summary.value, ...p } })
}
function onSummaryTime(e: Event): void {
  const input = e.target as HTMLInputElement
  if (isHhmm(input.value)) setSummary({ at: input.value })
  else input.value = summary.value.at
}

const installing = ref(false)
async function installCommand(): Promise<void> {
  installing.value = true
  const res = await tg.installCommand()
  installing.value = false
  if (res.ok) say(t('telegram.commandOk'))
  else if (res.error === 'failed') say(t('telegram.setError.failed'), true)
}
const installingReceive = ref(false)
async function installReceive(): Promise<void> {
  installingReceive.value = true
  const res = await tg.installReceive()
  installingReceive.value = false
  if (res.ok) say(t('telegram.commandOk'))
  else if (res.error === 'failed') say(t('telegram.setError.failed'), true)
}
</script>

<template>
  <SettingAdvanced v-if="state" page="telegram" :title="t('stSet.advancedTitle')" :hint="t('tgSetup.advancedHint')" data-telegram-more>
    <div class="ccm-group divide-y divide-line overflow-hidden">
      <div class="flex flex-col gap-2 px-3 py-2" data-telegram-big data-setting-row="tgBigFiles">
        <div class="flex items-start gap-2">
          <FileUp :size="15" class="mt-0.5 shrink-0 text-ink-muted" aria-hidden="true" />
          <ToggleSwitch :model-value="state.bigFiles.enabled && bigKeys" :label="t('telegram.big.title')" :hint="t(bigKeys ? 'telegram.big.hint' : 'telegram.big.needKeys')" :disabled="!bigKeys" class="min-w-0 flex-1" data-telegram-big-toggle @update:model-value="(on: boolean) => patch({ bigFiles: on })" />
        </div>
        <p v-if="bigKeys" class="flex flex-wrap items-center gap-2 pl-6 text-2xs" data-telegram-big-keys>
          <span class="inline-flex items-center gap-1 text-success"><CircleCheck :size="12" aria-hidden="true" />{{ t('telegram.big.saved', { id: state.bigFiles.apiId }) }}</span>
          <button type="button" class="ccm-btn-plain text-xs text-st-error" data-telegram-big-clear @click="patch({ bigFiles: false, apiId: null, apiHash: '' })">{{ t('telegram.big.clear') }}</button>
        </p>
        <form v-else class="flex flex-col gap-2 pl-6" autocomplete="off" @submit.prevent="saveBig">
          <ol class="flex list-decimal flex-col gap-0.5 pl-4 text-2xs leading-relaxed text-ink-muted">
            <li>{{ t('telegram.big.step1') }}</li>
            <li>{{ t('telegram.big.step2') }}</li>
            <li>{{ t('telegram.big.step3') }}</li>
          </ol>
          <button type="button" class="ccm-btn-plain self-start text-xs" data-telegram-big-open @click="openExternal(TG_APPS_URL)"><ExternalLink :size="12" aria-hidden="true" />my.telegram.org/apps</button>
          <div class="grid grid-cols-1 gap-2 sm:grid-cols-[8rem_minmax(0,1fr)]">
            <input v-model="apiId" inputmode="numeric" spellcheck="false" maxlength="10" aria-label="api_id" placeholder="api_id" :disabled="!state.keychain" class="ccm-field font-mono text-xs" data-telegram-api-id />
            <input v-model="apiHash" type="password" spellcheck="false" maxlength="32" aria-label="api_hash" placeholder="api_hash" :disabled="!state.keychain" class="ccm-field font-mono text-xs" data-telegram-api-hash />
          </div>
          <p class="text-2xs text-ink-faint">{{ t('telegram.big.keysHint') }}</p>
          <button type="submit" class="ccm-btn self-start" :disabled="!canSaveBig || !state.keychain" data-telegram-big-save>{{ t('telegram.big.save') }}</button>
        </form>
      </div>
      <TelegramAccountScan />
      <ToggleSwitch :model-value="state.digest" :label="t('telegram.digest')" :hint="t('telegram.digestHint')" class="px-3" data-telegram-digest data-setting-row="tgDigest" @update:model-value="(on: boolean) => patch({ digest: on })" />
      <div class="px-3" data-telegram-summary data-setting-row="tgSummary">
        <ToggleSwitch :model-value="summary.enabled" :label="t('telegram.summary')" :hint="t('telegram.summaryHint')" @update:model-value="(on: boolean) => setSummary({ enabled: on })" />
        <div class="flex flex-wrap items-center gap-2 pb-2 text-xs text-ink-muted" :class="summary.enabled ? '' : 'opacity-50'">
          <label for="tg-summary-at">{{ t('telegram.summaryAt') }}</label>
          <input id="tg-summary-at" type="time" :value="summary.at" :disabled="!summary.enabled" class="ccm-field tabular-nums disabled:cursor-not-allowed" data-telegram-summary-time @change="onSummaryTime" />
        </div>
      </div>
      <div class="flex items-start gap-2 px-3" data-telegram-pin>
        <Pin :size="15" class="mt-2.5 shrink-0 text-ink-muted" aria-hidden="true" />
        <ToggleSwitch :model-value="state.pinStatus" :label="t('telegram.pinStatus')" :hint="t('telegram.pinStatusHint')" class="min-w-0 flex-1" @update:model-value="(on: boolean) => patch({ pinStatus: on })" />
      </div>
      <div class="flex items-start gap-2 px-3" data-telegram-topic-icons>
        <Hash :size="15" class="mt-2.5 shrink-0 text-ink-muted" aria-hidden="true" />
        <ToggleSwitch :model-value="state.topicIcons" :label="t('telegram.topicIcons')" :hint="t('telegram.topicIconsHint')" class="min-w-0 flex-1" @update:model-value="(on: boolean) => patch({ topicIcons: on })" />
      </div>
    </div>
    <div class="ccm-group mt-4 divide-y divide-line overflow-hidden">
      <div class="flex flex-col px-3 pb-2" data-telegram-stranger data-setting-row="tgStranger">
        <ToggleSwitch
          :model-value="state.stranger.enabled"
          :label="t('telegram.stranger.title')"
          :hint="t('telegram.stranger.hint')"
          data-telegram-stranger-toggle
          @update:model-value="(on: boolean) => patch({ stranger: { enabled: on, text: state!.stranger.text } })"
        />
        <template v-if="state.stranger.enabled">
          <input
            :value="state.stranger.text"
            type="text"
            maxlength="300"
            :aria-label="t('telegram.stranger.title')"
            :placeholder="t('telegram.stranger.default', { owner: state.owner?.name ?? t('telegram.stranger.you') })"
            class="ccm-field text-xs"
            data-telegram-stranger-text
            @change="(e: Event) => patch({ stranger: { enabled: true, text: (e.target as HTMLInputElement).value } })"
          />
          <p class="mt-1 text-2xs text-ink-faint">{{ t('telegram.stranger.textHint') }}</p>
        </template>
      </div>
      <TelegramMembers />
      <div class="flex items-center gap-3 px-3 py-2" data-telegram-receive-command>
        <Terminal :size="15" class="shrink-0 text-ink-muted" aria-hidden="true" />
        <div class="min-w-0 flex-1">
          <p class="flex flex-wrap items-center gap-2 text-sm">
            <span class="font-mono text-xs">{{ t('telegram.receive.command') }}</span>
            <Transition name="ccm-swap" mode="out-in">
              <span v-if="state.receiveInstalled" key="on" class="inline-flex items-center gap-1 text-2xs text-success"><CircleCheck :size="12" aria-hidden="true" />{{ t('telegram.commandInstalled') }}</span>
              <span v-else key="off" class="inline-flex items-center gap-1 text-2xs text-ink-faint"><CircleDashed :size="12" aria-hidden="true" />{{ t('telegram.commandMissing') }}</span>
            </Transition>
          </p>
          <p class="mt-0.5 truncate text-2xs text-ink-faint" :title="t('telegram.receive.commandHint')">{{ t('telegram.receive.commandHint') }}</p>
        </div>
        <button type="button" class="ccm-btn shrink-0" :disabled="installingReceive" data-telegram-install-receive @click="installReceive">
          {{ state.receiveInstalled ? t('telegram.commandReinstall') : t('telegram.commandInstall') }}
        </button>
      </div>
    </div>
    <div class="ccm-group mt-4 flex items-center gap-3 px-3 py-2" data-telegram-command>
      <Terminal :size="15" class="shrink-0 text-ink-muted" aria-hidden="true" />
      <div class="min-w-0 flex-1">
        <p class="flex flex-wrap items-center gap-2 text-sm">
          <span class="font-mono text-xs">{{ t('telegram.command') }}</span>
          <Transition name="ccm-swap" mode="out-in">
            <span v-if="state.commandInstalled" key="on" class="inline-flex items-center gap-1 text-2xs text-success"><CircleCheck :size="12" aria-hidden="true" />{{ t('telegram.commandInstalled') }}</span>
            <span v-else key="off" class="inline-flex items-center gap-1 text-2xs text-ink-faint"><CircleDashed :size="12" aria-hidden="true" />{{ t('telegram.commandMissing') }}</span>
          </Transition>
        </p>
        <p class="mt-0.5 truncate text-2xs text-ink-faint" :title="t('telegram.commandHint')">{{ t('telegram.commandHint') }}</p>
      </div>
      <button type="button" class="ccm-btn shrink-0" :disabled="installing" data-telegram-install @click="installCommand">
        {{ state.commandInstalled ? t('telegram.commandReinstall') : t('telegram.commandInstall') }}
      </button>
    </div>
  </SettingAdvanced>
</template>
