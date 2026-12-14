<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Newspaper } from 'lucide-vue-next'
import { DEFAULT_TELEGRAM_BRIEF, TELEGRAM_BRIEF_HOURS, type TelegramBrief, type TelegramBriefHours } from '@ccm/shared'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'
import SegmentedControl from '../../../core/components/ui/SegmentedControl.vue'
import ToggleSwitch from '../../../core/components/ToggleSwitch.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const { patch } = useTelegramPanel()
const brief = computed<TelegramBrief>(() => tg.state?.brief ?? DEFAULT_TELEGRAM_BRIEF)
const hourOptions = computed(() => TELEGRAM_BRIEF_HOURS.map((n) => ({ value: n as number, label: n === 0 ? t('tgBrief.off') : t('tgBrief.every', { n }, n) })))

function set(p: Partial<TelegramBrief>): void {
  void patch({ brief: { ...brief.value, ...p } })
}
</script>

<template>
  <div class="px-3 py-2" data-telegram-brief data-setting-row="tgBrief">
    <p class="flex items-center gap-1.5 text-sm"><Newspaper :size="14" class="shrink-0 text-ink-muted" aria-hidden="true" />{{ t('tgBrief.title') }}</p>
    <p class="mt-0.5 text-2xs text-ink-faint">{{ t('tgBrief.hint') }}</p>
    <ToggleSwitch :model-value="brief.morning" :label="t('tgBrief.morning')" :hint="t('tgBrief.morningHint')" data-telegram-brief-morning @update:model-value="(on: boolean) => set({ morning: on })" />
    <p class="mt-1 text-xs text-ink-muted">{{ t('tgBrief.hourly') }}</p>
    <SegmentedControl :model-value="brief.hours" :options="hourOptions" :label="t('tgBrief.hourly')" fill class="mt-1 w-full" data-telegram-brief-hours @update:model-value="(n: number) => set({ hours: n as TelegramBriefHours })" />
    <p class="mt-1 text-2xs text-ink-faint">{{ t('tgBrief.hourlyHint') }}</p>
  </div>
</template>
