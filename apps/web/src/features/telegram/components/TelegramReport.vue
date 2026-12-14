<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Activity, CircleCheck, CircleDashed, Moon, TriangleAlert } from 'lucide-vue-next'
import { DEFAULT_QUIET, TELEGRAM_DONE_CHOICES } from '@ccm/shared'
import { useOpenSetting } from '@features/settings'
import { useExtrasStore } from '../../../core/stores/extras'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'
import SegmentedControl from '../../../core/components/ui/SegmentedControl.vue'
import ToggleSwitch from '../../../core/components/ToggleSwitch.vue'
import TelegramBrief from './TelegramBrief.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const extras = useExtrasStore()
const openSetting = useOpenSetting()
const { patch, ago } = useTelegramPanel()
const state = computed(() => tg.state)
const doneOptions = computed(() => TELEGRAM_DONE_CHOICES.map((n) => ({ value: n as number, label: n === 0 ? t('telegram.doneAlways') : t('telegram.doneMin', { n }) })))
const quiet = computed(() => extras.notify?.quiet ?? DEFAULT_QUIET)
const quietLine = computed(() => (quiet.value.enabled ? t('tgSetup.quiet.on', { from: quiet.value.from, to: quiet.value.to }) : t('tgSetup.quiet.off')))
const healthRows = computed(() => {
  const h = state.value?.health
  if (!h) return []
  return [
    { key: 'sent', label: t('telegram.health.sent'), value: ago(h.lastSentAt) },
    ...(state.value?.receiving ? [{ key: 'received', label: t('telegram.health.received'), value: ago(h.lastReceivedAt) }] : []),
    { key: 'poll', label: t('telegram.health.poll'), value: ago(h.lastPollAt) },
  ]
})
</script>

<template>
  <div v-if="state" class="ccm-group divide-y divide-line overflow-hidden">
    <ToggleSwitch :model-value="state.includeReply" :label="t('telegram.includeReply')" :hint="t('telegram.includeReplyHint')" class="px-3" data-telegram-reply @update:model-value="(on: boolean) => patch({ includeReply: on })" />
    <ToggleSwitch :model-value="state.waiting" :label="t('telegram.waiting')" :hint="t('telegram.waitingHint')" class="px-3" data-telegram-waiting @update:model-value="(on: boolean) => patch({ waiting: on })" />
    <div class="px-3 py-2">
      <p class="text-sm">{{ t('telegram.done') }}</p>
      <p class="mt-0.5 text-2xs text-ink-faint">{{ t('telegram.doneHint') }}</p>
      <SegmentedControl :model-value="state.doneMinutes" :options="doneOptions" :label="t('telegram.done')" fill class="mt-2 w-full" data-telegram-done @update:model-value="(n: number) => patch({ doneMinutes: n })" />
    </div>
    <ToggleSwitch :model-value="state.alerts" :label="t('telegram.alerts')" :hint="t('telegram.alertsHint')" class="px-3" data-telegram-alerts @update:model-value="(on: boolean) => patch({ alerts: on })" />
    <div class="flex items-center gap-3 px-3 py-2" data-telegram-quiet data-setting-row="tgQuiet">
      <Moon :size="15" class="shrink-0 text-ink-muted" aria-hidden="true" />
      <div class="min-w-0 flex-1">
        <p class="text-sm">{{ t('tgSetup.quiet.title') }}</p>
        <p class="mt-0.5 inline-flex items-center gap-1 text-2xs" :class="quiet.enabled ? 'text-success' : 'text-ink-faint'" data-telegram-quiet-line>
          <CircleCheck v-if="quiet.enabled" :size="12" aria-hidden="true" /><CircleDashed v-else :size="12" aria-hidden="true" />{{ quietLine }}
        </p>
      </div>
      <button type="button" class="ccm-btn shrink-0" data-telegram-quiet-edit @click="openSetting('notify', 'quiet')">{{ t('tgSetup.quiet.edit') }}</button>
    </div>
    <TelegramBrief />
    <div v-if="state.configured && healthRows.length" class="flex flex-col gap-1 px-3 py-2" role="status" data-telegram-health>
      <p class="flex items-center gap-1.5 text-xs font-medium text-ink-muted">
        <Activity :size="13" aria-hidden="true" />{{ t('telegram.health.title') }}
      </p>
      <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-0.5 text-2xs">
        <template v-for="r in healthRows" :key="r.key">
          <dt class="text-ink-faint">{{ r.label }}</dt>
          <dd class="min-w-0 truncate text-ink tabular-nums" :data-telegram-health-row="r.key">
            <Transition name="ccm-swap" mode="out-in"><span :key="r.value" class="inline-block">{{ r.value }}</span></Transition>
          </dd>
        </template>
      </dl>
      <p class="flex flex-wrap items-center gap-1 text-2xs tabular-nums" data-telegram-health-today>
        <span class="text-ink-muted">{{ t('telegram.health.today', { n: state.health.sentToday }, state.health.sentToday) }}</span>
        <span class="text-ink-faint" aria-hidden="true">|</span>
        <span v-if="state.health.errorsToday > 0" class="inline-flex items-center gap-1 text-warning" data-telegram-health-errors>
          <TriangleAlert :size="12" aria-hidden="true" />{{ t('telegram.health.errors', { n: state.health.errorsToday }, state.health.errorsToday) }}
        </span>
        <span v-else class="inline-flex items-center gap-1 text-success"><CircleCheck :size="12" aria-hidden="true" />{{ t('telegram.health.noErrors') }}</span>
      </p>
    </div>
  </div>
</template>
