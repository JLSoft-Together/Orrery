<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { ChevronRight, Radio, ShieldAlert } from 'lucide-vue-next'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'
import ToggleSwitch from '../../../core/components/ToggleSwitch.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const { setFail, note } = useTelegramPanel()
const state = computed(() => tg.state)
const botName = computed(() => state.value?.bot ?? t('telegram.receive.botFallback'))
const actions = computed(() => (['permission', 'finished', 'stop', 'screen', 'files', 'new', 'resume', 'run', 'all', 'last', 'buildLog'] as const).map((k) => ({ key: k, text: t(`telegram.receive.actions.${k}`, { bot: botName.value }) })))
async function setReceiving(on: boolean): Promise<void> {
  if (!setFail(await tg.setReceiving(on))) note.value = null
}
</script>

<template>
  <div v-if="state">
    <h4 class="mb-1.5 px-3 text-2xs font-semibold text-ink-muted">{{ t('telegram.receive.title') }}</h4>
    <div class="ccm-group divide-y divide-line overflow-hidden" data-telegram-receive>
      <div class="px-3 py-2">
        <p class="text-2xs leading-relaxed text-ink-muted">{{ t('telegram.receive.intro', { bot: botName }) }}</p>
        <p class="mt-1 text-2xs leading-relaxed text-ink-faint">{{ t('telegram.receive.limits') }}</p>
        <details class="group mt-2" data-telegram-actions>
          <summary class="flex cursor-pointer list-none items-center gap-1 text-xs text-ink-muted [&::-webkit-details-marker]:hidden">
            <ChevronRight :size="13" class="transition-transform duration-(--ccm-dur-fast) group-open:rotate-90" aria-hidden="true" />{{ t('telegram.receive.actionsTitle') }}
          </summary>
          <ul class="mt-2 flex list-disc flex-col gap-1 pl-8 text-2xs leading-relaxed text-ink-muted">
            <li v-for="a in actions" :key="a.key">{{ a.text }}</li>
          </ul>
          <p class="mt-1.5 flex items-start gap-1.5 text-2xs leading-relaxed text-warning">
            <ShieldAlert :size="12" class="mt-0.5 shrink-0" aria-hidden="true" />{{ t('telegram.receive.actionsNote') }}
          </p>
        </details>
      </div>
      <div class="flex items-center gap-3 px-3" data-setting-row="tgReceive">
        <ToggleSwitch
          :model-value="state.receiving"
          :label="t('telegram.receive.switch')"
          :hint="state.owner && state.configured ? t('telegram.receive.switchHint') : state.configured ? t('telegram.receive.needOwner') : t('telegram.needToken')"
          :disabled="!state.owner || !state.configured"
          class="min-w-0 flex-1"
          data-telegram-receiving
          @update:model-value="setReceiving"
        />
      </div>
      <Transition name="ccm-swap">
        <p v-if="state.receiving" class="flex items-center gap-2 bg-warning-soft px-3 py-1.5 text-2xs text-ink" role="status" data-telegram-receiving-on>
          <Radio :size="13" class="shrink-0 text-warning" aria-hidden="true" />{{ t('telegram.receive.top') }}
        </p>
      </Transition>
      <Transition name="ccm-swap">
        <p v-if="state.ignored > 0" :key="state.ignored" class="px-3 py-1.5 text-2xs text-ink-faint tabular-nums" data-telegram-ignored>{{ t('telegram.receive.ignored', { n: state.ignored }, state.ignored) }}</p>
      </Transition>
    </div>
  </div>
</template>
