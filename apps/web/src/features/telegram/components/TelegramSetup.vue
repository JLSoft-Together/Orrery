<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, FolderPlus } from 'lucide-vue-next'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'
import { useTopicMap } from '../composables/useTopicMap'
import TelegramGroupStep from './TelegramGroupStep.vue'
import TelegramPairStep from './TelegramPairStep.vue'
import TelegramTokenStep from './TelegramTokenStep.vue'

defineProps<{ open: boolean }>()
const { t } = useI18n()
const tg = useTelegramStore()
const { say } = useTelegramPanel()
const { unrouted, bulkBusy, topicsForAll } = useTopicMap()
const state = computed(() => tg.state)
const linkCount = computed(() => (state.value?.routes.length ?? 0) + (state.value?.sessionRoutes.length ?? 0))

type StepKey = 'bot' | 'paired' | 'group' | 'topics'
const steps = computed(() => {
  const s = state.value
  const done: Record<StepKey, boolean> = {
    bot: !!s?.configured,
    paired: !!s?.owner,
    group: !!tg.chat || linkCount.value > 0,
    topics: linkCount.value > 0 && unrouted.value.length === 0,
  }
  return (['bot', 'paired', 'group', 'topics'] as const).map((key, i) => ({ key, n: i + 1, ok: done[key], title: t(`tgSetup.steps.${key}`) }))
})
const ready = computed(() => steps.value.every((s) => s.ok))
const rowOf: Record<StepKey, string> = { bot: 'tgToken', paired: 'tgPair', group: 'tgGroup', topics: 'tgTopicsAll' }

async function runTopics(): Promise<void> {
  const n = await topicsForAll()
  if (n > 0) say(t('tgSetup.topics.done', { n }, n))
}
</script>

<template>
  <div v-if="state" class="flex flex-col gap-2" data-telegram-setup>
    <p v-if="ready" class="ccm-group flex items-center gap-2 px-3 py-2 text-sm text-success" role="status" data-telegram-ready>
      <CircleCheck :size="15" class="shrink-0" aria-hidden="true" />{{ t('tgSetup.ready') }}
    </p>
    <ol class="ccm-group divide-y divide-line overflow-hidden">
      <li v-for="s in steps" :key="s.key" class="flex gap-3 px-3 py-2.5" :data-telegram-wizard-step="s.key" :data-setting-row="rowOf[s.key]">
        <span
          class="mt-px inline-flex size-5 shrink-0 items-center justify-center rounded-full text-2xs font-semibold tabular-nums"
          :class="s.ok ? 'bg-fill text-success' : 'bg-fill text-ink-muted'"
          :aria-label="`${s.title}: ${t(s.ok ? 'telegram.steps.done' : 'telegram.steps.todo')}`"
        >
          <CircleCheck v-if="s.ok" :size="13" aria-hidden="true" /><template v-else>{{ s.n }}</template>
        </span>
        <div class="flex min-w-0 flex-1 flex-col gap-2">
          <p class="text-sm font-medium">{{ s.title }}</p>
          <TelegramTokenStep v-if="s.key === 'bot'" :open="open" />
          <TelegramPairStep v-else-if="s.key === 'paired'" />
          <TelegramGroupStep v-else-if="s.key === 'group'" />
          <div v-else class="flex flex-wrap items-center gap-2">
            <button type="button" class="ccm-btn" :disabled="!tg.chat || !unrouted.length || bulkBusy" data-telegram-topics-all @click="runTopics">
              <FolderPlus :size="13" :class="bulkBusy ? 'ccm-pulse' : ''" aria-hidden="true" />{{ t('tgSetup.topics.all') }}
            </button>
            <span class="text-2xs text-ink-faint">{{ !tg.chat ? t('telegram.pickGroupFirst') : unrouted.length ? t('tgSetup.topics.hint', { n: unrouted.length }, unrouted.length) : t('tgSetup.topics.none') }}</span>
          </div>
        </div>
      </li>
    </ol>
  </div>
</template>
