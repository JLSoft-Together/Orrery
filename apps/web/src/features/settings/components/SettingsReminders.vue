<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { BREAK_MINUTES, breakAnchor, nextBreakAt } from '../../../core/lib/breaks'
import { clampContextWarn } from '@features/agent-tools'
import { clampCostWarn } from '../../../core/lib/settingLimits'
import { now } from '../../../core/lib/format'
import { useConnectionStore } from '../../../app/stores/connection'
import { useExtrasStore } from '../../../core/stores/extras'
import { STUCK_CHOICES, useSettingsStore } from '../../../core/stores/settings'
import ToggleSwitch from '../../../core/components/ToggleSwitch.vue'
import SegmentedControl from '../../../core/components/ui/SegmentedControl.vue'
import SettingRow from './SettingRow.vue'
import SettingSection from './SettingSection.vue'

const { t } = useI18n()
const settings = useSettingsStore()
const extras = useExtrasStore()
const connection = useConnectionStore()

const stuckOptions = computed(() => STUCK_CHOICES.map((m) => ({ value: m as number, label: m ? t('settings.minutes', { n: m }) : t('settings.off') })))
function setStuck(minutes: number): void {
  settings.stuckMinutes = minutes
  connection.updateNotify({ stuckMinutes: minutes })
}

// The hint carries live times (anchor of the day, next break), so it stays inline.
const breakHint = computed(() => {
  const anchor = breakAnchor(extras.dayStartedAt, now.value)
  if (anchor === null) return t('stHint.breakEvery', { n: BREAK_MINUTES })
  const fmt = new Intl.DateTimeFormat(settings.locale, { hour: '2-digit', minute: '2-digit', hour12: false })
  return t('stHint.breakEveryAt', { n: BREAK_MINUTES, since: fmt.format(anchor), next: fmt.format(nextBreakAt(anchor, now.value)) })
})
</script>

<template>
  <div>
    <SettingSection id="reminders">
      <ToggleSwitch v-model="settings.breakReminder" :label="t('settings.breakReminder')" :hint="breakHint" :info="t('settings.breakHint', { n: BREAK_MINUTES })" class="px-3" data-setting-row="break" />
      <SettingRow :label="t('settings.stuck')" :info="t('settings.stuckHint')" stacked data-setting-row="stuck">
        <SegmentedControl :model-value="settings.stuckMinutes" :options="stuckOptions" :label="t('settings.stuck')" fill class="w-full" @update:model-value="setStuck" />
      </SettingRow>
      <SettingRow :label="t('settings.contextWarn')" label-for="set-context-warn" :info="t('settings.contextWarnHint')" data-setting-row="contextWarn">
        <div class="flex shrink-0 items-center gap-1.5">
          <div class="ccm-field flex w-24 items-center gap-1">
            <input
              id="set-context-warn"
              :value="settings.contextWarnTokens ? Math.round(settings.contextWarnTokens / 1000) : ''"
              type="number"
              min="0"
              max="2000"
              step="50"
              inputmode="numeric"
              :placeholder="t('settings.off')"
              class="ccm-bare-input h-full min-w-0 flex-1 bg-transparent tabular outline-none placeholder:text-ink-faint"
              @change="settings.contextWarnTokens = clampContextWarn((Number(($event.target as HTMLInputElement).value) || 0) * 1000)"
            />
          </div>
          <span class="text-2xs text-ink-faint">{{ t('settings.contextWarnUnit') }}</span>
        </div>
      </SettingRow>
      <SettingRow :label="t('sessionChipV121.settingCostWarn')" label-for="set-cost-warn" :info="t('sessionChipV121.settingCostWarnHint')" data-setting-row="costWarn">
        <div class="flex shrink-0 items-center gap-1.5">
          <div class="ccm-field flex w-24 items-center gap-1">
            <span class="text-ink-muted" aria-hidden="true">$</span>
            <input
              id="set-cost-warn"
              :value="settings.costWarnUsd || ''"
              type="number"
              min="0"
              step="1"
              inputmode="decimal"
              :placeholder="t('settings.off')"
              class="ccm-bare-input h-full min-w-0 flex-1 bg-transparent tabular outline-none placeholder:text-ink-faint"
              @change="settings.costWarnUsd = clampCostWarn(Number(($event.target as HTMLInputElement).value) || 0)"
            />
          </div>
        </div>
      </SettingRow>
      <SettingRow :label="t('settings.budget')" label-for="set-budget" :info="t('settings.budgetHint')" data-setting-row="budget">
        <div class="flex shrink-0 items-center gap-1.5">
          <div class="ccm-field flex w-24 items-center gap-1">
            <span class="text-ink-muted" aria-hidden="true">$</span>
            <input
              id="set-budget"
              :value="settings.dailyBudget || ''"
              type="number"
              min="0"
              step="1"
              inputmode="decimal"
              :placeholder="t('settings.off')"
              class="ccm-bare-input h-full min-w-0 flex-1 bg-transparent tabular outline-none placeholder:text-ink-faint"
              @change="settings.dailyBudget = Math.max(0, Number(($event.target as HTMLInputElement).value) || 0)"
            />
          </div>
          <span class="text-2xs text-ink-faint">{{ t('settings.perDay') }}</span>
        </div>
      </SettingRow>
    </SettingSection>
  </div>
</template>
