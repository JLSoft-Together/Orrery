<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleDashed, Send } from 'lucide-vue-next'
import { startClock } from '../../../core/lib/format'
import { useTelegramStore } from '../stores/telegram'
import { provideTelegramPanel } from '../composables/useTelegramPanel'
import { provideTopicMap } from '../composables/useTopicMap'
import SegmentedControl from '../../../core/components/ui/SegmentedControl.vue'
import ToggleSwitch from '../../../core/components/ToggleSwitch.vue'
import TelegramAdvanced from './TelegramAdvanced.vue'
import TelegramReceive from './TelegramReceive.vue'
import TelegramReport from './TelegramReport.vue'
import TelegramSetup from './TelegramSetup.vue'
import TelegramTemplates from './TelegramTemplates.vue'
import TelegramTopics from './TelegramTopics.vue'

const props = defineProps<{ open: boolean }>()

const { t } = useI18n()
const tg = useTelegramStore()
const { note, patch } = provideTelegramPanel(() => props.open)
const { unrouted } = provideTopicMap()

onMounted(() => {
  tg.start()
  startClock()
})
watch(
  () => props.open,
  (open) => {
    if (open) void tg.reload()
  },
)

const state = computed(() => tg.state)
const lastError = computed(() => (state.value?.lastError && !(state.value.pollConflict && state.value.lastError === 'conflict') ? t(`telegram.error.${state.value.lastError}`) : null))

type TgTab = 'connect' | 'topics' | 'receive' | 'report'
const TABS = ['connect', 'topics', 'receive', 'report'] as const
const TAB_KEY = 'ccm.telegram.tab'
const readTab = (): TgTab | null => {
  try {
    const v = localStorage.getItem(TAB_KEY)
    return (TABS as readonly string[]).includes(v ?? '') ? (v as TgTab) : null
  } catch {
    return null
  }
}
const tab = ref<TgTab>(readTab() ?? 'connect')
watch(tab, (v) => {
  try {
    localStorage.setItem(TAB_KEY, v)
  } catch {
    return
  }
})
watch(
  () => state.value?.configured,
  (ok) => {
    if (ok === false) tab.value = 'connect'
  },
  { immediate: true },
)
watch(
  () => props.open && (tab.value === 'topics' || tab.value === 'connect') && !!state.value?.configured && !tg.fresh,
  (go) => {
    if (go) void tg.ensureChats()
  },
  { immediate: true },
)
const linkCount = computed(() => (state.value?.routes.length ?? 0) + (state.value?.sessionRoutes.length ?? 0))
const tabOptions = computed(() => TABS.map((v) => ({ value: v, label: v === 'topics' && linkCount.value ? `${t('telegram.tabs.topics')}, ${linkCount.value}` : t(`telegram.tabs.${v}`) })))
const steps = computed(() => {
  const s = state.value
  if (!s) return []
  return [
    { key: 'bot', ok: s.configured, tab: 'connect' as const },
    { key: 'paired', ok: !!s.owner, tab: 'connect' as const },
    { key: 'group', ok: !!tg.chat || linkCount.value > 0, tab: 'connect' as const },
    { key: 'topics', ok: linkCount.value > 0 && unrouted.value.length === 0, tab: 'connect' as const },
    { key: 'receiving', ok: s.receiving, tab: 'receive' as const },
  ].map((x) => ({ ...x, label: t(`telegram.steps.${x.key}`) }))
})
const overview = computed(() => {
  const s = state.value
  if (!s?.configured) return t('telegram.setup.start')
  const parts = [t('telegram.setup.routes', { n: s.routes.length }, s.routes.length)]
  parts.push(s.owner ? t('telegram.setup.paired', { name: s.owner.name }) : t('telegram.setup.unpaired'))
  if (s.bigFiles.enabled && s.bigFiles.apiId && s.bigFiles.hasHash) parts.push(t('telegram.setup.big'))
  return parts.join(', ')
})
</script>

<template>
  <section v-if="state" :aria-label="t('telegram.section')" data-telegram-settings>
    <div class="ccm-group flex items-center gap-3 px-3 py-2.5" data-telegram-overview>
      <Send :size="16" class="shrink-0" :class="state.configured ? 'text-accent-ink' : 'text-ink-faint'" aria-hidden="true" />
      <div class="min-w-0 flex-1">
        <p class="truncate text-sm font-medium" data-telegram-overview-bot>{{ state.bot ? `@${state.bot}` : t('telegram.setup.noBot') }}</p>
        <p class="truncate text-2xs text-ink-faint" :title="overview" data-telegram-overview-line>{{ overview }}</p>
        <div class="mt-1.5 flex flex-wrap gap-1" data-telegram-steps>
          <button
            v-for="st in steps"
            :key="st.key"
            type="button"
            class="inline-flex items-center gap-1 rounded-full bg-fill px-1.5 py-px text-2xs hover:bg-fill-strong"
            :class="st.ok ? 'text-success' : 'text-ink-muted'"
            :aria-label="`${st.label}: ${t(st.ok ? 'telegram.steps.done' : 'telegram.steps.todo')}`"
            :aria-current="tab === st.tab ? 'page' : undefined"
            :data-telegram-step="st.key"
            @click="tab = st.tab"
          >
            <CircleCheck v-if="st.ok" :size="12" aria-hidden="true" /><CircleDashed v-else :size="12" aria-hidden="true" />{{ st.label }}
          </button>
        </div>
      </div>
    </div>
    <div v-if="state.pollConflict" class="ccm-group mt-2 flex items-center gap-3 px-3 py-2.5" role="alert" data-telegram-conflict>
      <p class="min-w-0 flex-1 text-2xs text-st-error">{{ t('telegram.setup.conflict') }}</p>
      <button type="button" class="ccm-btn shrink-0" data-telegram-conflict-retry @click="patch({ receiving: true })">{{ t('telegram.setup.retry') }}</button>
    </div>
    <div v-if="state.configured" class="ccm-group mt-2 overflow-hidden">
      <ToggleSwitch
        :model-value="state.enabled"
        :label="t('telegram.enable')"
        :hint="t('telegram.enableHint')"
        class="px-3"
        data-telegram-enable
        @update:model-value="(on: boolean) => patch({ enabled: on })"
      />
    </div>
    <SegmentedControl v-show="state.configured" v-model="tab" :options="tabOptions" :label="t('telegram.section')" fill class="mt-4 w-full" data-telegram-tabs data-setting-tabbar="telegram" />

    <div v-show="tab === 'connect'" class="mt-4" data-telegram-tab="connect" data-setting-tab="telegram:connect">
      <TelegramSetup :open="open" />
    </div>
    <div v-show="tab === 'topics'" class="mt-4" data-telegram-tab="topics" data-setting-tab="telegram:topics">
      <TelegramTopics />
    </div>
    <div v-show="tab === 'receive'" class="mt-4" data-telegram-tab="receive" data-setting-tab="telegram:receive">
      <TelegramReceive />
      <TelegramTemplates />
    </div>
    <div v-show="tab === 'report'" class="mt-4" data-telegram-tab="report" data-setting-tab="telegram:report">
      <TelegramReport />
    </div>

    <p v-if="!state.keychain" class="mt-1 px-3 text-2xs text-st-error" role="alert">{{ t('telegram.setError.keychain') }}</p>
    <p v-if="note" class="mt-1 px-3 text-2xs" :class="note.error ? 'text-st-error' : 'text-ink-muted'" aria-live="polite" data-telegram-note>{{ note.text }}</p>
    <p v-else-if="lastError" class="mt-1 px-3 text-2xs text-st-error" role="alert" data-telegram-error>{{ lastError }}</p>

    <TelegramAdvanced />

    <p class="mt-1.5 px-3 text-2xs leading-relaxed text-ink-faint">{{ t('telegram.privacy') }}</p>
  </section>
</template>
