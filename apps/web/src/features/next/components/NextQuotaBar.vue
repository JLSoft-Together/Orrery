<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Code, OctagonAlert, TriangleAlert, TrendingUp } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { useDismiss } from '../../../core/composables/useDismiss'
import { formatCost, now } from '../../../core/lib/format'
import { useUiStore } from '../../../core/stores/ui'
import { LIMIT_ALERT_LEFT, LIMIT_WARN_LEFT } from '../../../core/lib/headerStatus'
import { accountQuotaRows, hasQuotaData, showAccountRows, toLimitsByHome, type AccountWindow } from '../lib/accountQuota'
import type { EtaInput } from '../lib/quotaEta'
import { useAccountSamplesStore } from '../stores/accountSamples'
import QuotaEtaLines from './QuotaEtaLines.vue'
import CliVersionChip from './CliVersionChip.vue'
import PaletteHint from './PaletteHint.vue'
import { QUOTA_TONE_CLASS, quotaAgents, resetLabel, resetRelative, type QuotaAgent, type QuotaAgentId } from '../lib/quotaBar'
import { useQuotaForecastStore } from '../../quota/quotaForecast'
import FooterSysChip from '../../footerSys/FooterSysChip.vue'
import HeavyChip from '../../workspace/components/HeavyChip.vue'
import { useAgentSlots } from '../../workspace/composables/useAgentSlots'
import ShareModeChip from '../../shareMode/ShareModeChip.vue'
import { useExtrasStore } from '../../../core/stores/extras'
import { BRAND_ICONS } from '@features/extensions'
import { useAccountsStore } from '@features/accounts'
import { useUsageStore } from '@features/usage'

const ICONS = { claude: { is: BRAND_ICONS.anthropic, cls: 'text-agent-claude' }, codex: { is: Code, cls: 'text-agent-codex' } } as const
const WARN_AT = 100 - LIMIT_WARN_LEFT
const CRITICAL_AT = 100 - LIMIT_ALERT_LEFT

const { t, locale } = useI18n()
const slots = useAgentSlots()
const extras = useExtrasStore()
const forecast = useQuotaForecastStore()
const samples = useAccountSamplesStore()
const usage = useUsageStore()
const ui = useUiStore()

const accounts = useAccountsStore()
const minuteNow = computed(() => Math.floor(now.value / 60_000) * 60_000)

const agents = computed(() => quotaAgents(extras.limits, extras.codexLimits, minuteNow.value, (agent, key, resetsAt) => forecast.fullAt(agent, key, minuteNow.value, resetsAt)))

watch(() => extras.limits?.byHome, (v) => accounts.setLimits('claude', toLimitsByHome(v)), { immediate: true })
watch(() => extras.codexLimits?.byHome, (v) => accounts.setLimits('codex', toLimitsByHome(v)), { immediate: true })

const accountRows = computed(() => {
  const out: Partial<Record<QuotaAgentId, ReturnType<typeof accountQuotaRows>>> = {}
  for (const [id, limits] of [['claude', extras.limits], ['codex', extras.codexLimits]] as const) {
    const rows = accountQuotaRows(limits?.byHome, accounts.groups[id].list, minuteNow.value)
    if (showAccountRows(rows)) out[id] = rows
  }
  return out
})
const open = ref(false)
const popover = ref<HTMLElement | null>(null)

useDismiss({ active: open, inside: () => [popover.value], dismiss: () => (open.value = false), escape: true, ignore: '[data-quota-agent]' })

const keyLabel = (key: '5h' | '7d'): string => t(key === '5h' ? 'mist.shell.quota5h' : 'mist.shell.quotaWeek')

function tip(agent: QuotaAgent): string {
  const parts = agent.windows.map((w) => {
    const reset = resetLabel(w.resetsAt, minuteNow.value, locale.value)
    const base = reset ? t('mist.shell.quotaTip', { key: keyLabel(w.key), pct: w.used, at: reset }) : `${keyLabel(w.key)} ${w.used}%`
    return w.fullAt === null ? base : `${base}, ${fullText(w.fullAt)}`
  })
  return [agent.name, ...parts, agent.stale ? t('mist.shell.quotaStale') : ''].filter(Boolean).join(', ')
}

function fullText(fullAt: number): string {
  return t('v105.quota.forecast', { at: resetLabel(fullAt, minuteNow.value, locale.value) })
}

function resetText(resetsAt: number | null): string {
  const rel = resetRelative(resetsAt, minuteNow.value, {
    d: t('v105.quota.unitD'),
    h: t('v105.quota.unitH'),
    min: t('v105.quota.unitMin'),
    lessThanMin: t('v105.quota.lessThanMin'),
  })
  if (!rel) return t('v105.quota.resetUnknown')
  return t('v105.quota.resetIn', { rel, abs: resetLabel(resetsAt, minuteNow.value, locale.value) })
}

function accountEta(agent: QuotaAgentId, homeKey: string, key: '5h' | '7d', w: AccountWindow | null): EtaInput | null {
  return w ? { samples: samples.of(agent, homeKey, key), resetsAt: w.resetsAt } : null
}

function agentEta(a: QuotaAgent, key: '5h' | '7d'): EtaInput | null {
  const w = a.windows.find((x) => x.key === key)
  return w ? { samples: forecast.samples[`${a.id}:${key}`] ?? [], resetsAt: w.resetsAt } : null
}

function openUsage(): void {
  open.value = false
  ui.setView('usage')
}

const openFor = ref<QuotaAgentId | null>(null)
function pick(id: QuotaAgentId): void {
  if (open.value && openFor.value === id) {
    open.value = false
    return
  }
  openFor.value = id
  open.value = true
}
</script>

<template>
  <footer class="ccm-next-footer relative flex h-6 min-w-0 items-center gap-4 px-3 text-2xs text-ink-muted" :aria-label="t('mist.shell.quotaLabel')" data-next-footer>
    <TransitionGroup name="ccm-next-quota" tag="div" class="flex min-w-0 flex-1 items-center gap-3 overflow-hidden" data-next-quota>
      <button
        v-for="a in agents"
        :key="a.id"
        type="button"
        class="group/quota flex min-w-0 shrink-0 cursor-pointer items-center gap-2 whitespace-nowrap rounded-control px-1.5 py-0.5 tabular-nums outline-none transition-colors duration-(--ccm-dur-instant) hover:bg-accent-soft focus-visible:ring-2 focus-visible:ring-accent"
        :class="a.stale ? 'opacity-60' : ''"
        :title="tip(a)"
        :aria-label="t('v105.quota.open', { name: a.name })"
        aria-haspopup="dialog"
        :aria-expanded="open && openFor === a.id"
        :data-quota-agent="a.id"
        :data-stale="a.stale || undefined"
        @click="pick(a.id)"
      >
        <component :is="ICONS[a.id].is" :size="12" class="shrink-0" :class="ICONS[a.id].cls" aria-hidden="true" />
        <span v-for="w in a.windows" :key="w.key" class="inline-flex items-center gap-1.5" :data-quota="w.key" :data-tone="w.tone">
          <span class="h-0.5 w-10 shrink-0 overflow-hidden rounded-sm bg-line-strong" aria-hidden="true" data-quota-track>
            <span class="ccm-next-quota-fill block h-full" :class="QUOTA_TONE_CLASS[w.tone]" :style="{ width: `${w.used}%` }" />
          </span>
          <span class="font-semibold" :class="w.tone === 'critical' ? 'text-st-error' : w.tone === 'warn' ? 'text-warning' : 'text-ink'">{{ w.used }}%</span>
          <span v-if="w.tone === 'critical'" class="inline-flex items-center gap-0.5 font-semibold text-st-error" data-quota-level><OctagonAlert :size="11" aria-hidden="true" />{{ t('v105.quota.critical') }}</span>
          <span v-else-if="w.tone === 'warn'" class="inline-flex items-center gap-0.5 font-semibold text-warning" data-quota-level><TriangleAlert :size="11" aria-hidden="true" />{{ t('v105.quota.level.warn') }}</span>
          <TrendingUp v-if="w.fullAt !== null && w.tone !== 'critical'" :size="11" class="shrink-0 text-warning" role="img" :title="fullText(w.fullAt)" :aria-label="t('v105.quota.forecastShort')" data-quota-forecast-icon />
        </span>
      </button>
    </TransitionGroup>
    <Transition name="ccm-next-pop">
      <div
        v-if="open && agents.length"
        ref="popover"
        role="dialog"
        :aria-label="t('v105.quota.title')"
        class="glass-pop absolute bottom-full left-2 z-50 mb-1 flex w-72 max-w-[calc(100vw-1rem)] flex-col gap-3 rounded-[14px] p-3 text-xs text-ink"
        data-quota-popover
      >
        <section v-for="a in agents" :key="a.id" class="flex flex-col gap-2" :class="a.stale ? 'opacity-70' : ''" :data-quota-detail="a.id">
          <h3 class="flex items-center gap-1.5 text-xs font-semibold">
            <component :is="ICONS[a.id].is" :size="12" class="shrink-0" :class="ICONS[a.id].cls" aria-hidden="true" />
            {{ a.name }}
          </h3>
          <p v-if="a.stale" class="text-2xs text-ink-faint" data-quota-detail-stale>{{ t('v105.quota.stale') }}</p>
          <div v-if="accountRows[a.id]" class="flex flex-col gap-2" :aria-label="t('v105.quota.accountsLabel')" data-quota-accounts>
            <div v-for="r in accountRows[a.id]" :key="r.id" class="flex flex-col gap-1" :data-quota-account="r.id" :data-tone="r.tone">
              <span class="break-all font-medium" data-quota-account-email>{{ r.email ?? t('accounts.footer.noEmail') }}</span>
              <span v-if="!hasQuotaData(r)" class="text-2xs text-ink-muted" data-quota-account-nodata>{{ t('v105.quota.noData') }}</span>
              <template v-else>
                <span class="flex items-baseline gap-3 tabular-nums">
                  <span v-if="r.five" data-quota-account-5h>{{ t('v105.quota.short5h') }} <b class="font-semibold" :class="r.five.used >= 100 ? 'text-st-error' : ''">{{ r.five.used }}%</b></span>
                  <span v-if="r.seven" data-quota-account-7d>{{ t('v105.quota.short7d') }} <b class="font-semibold" :class="r.seven.used >= 100 ? 'text-st-error' : ''">{{ r.seven.used }}%</b></span>
                </span>
                <span class="relative h-1 w-full overflow-hidden rounded-sm bg-line-strong" aria-hidden="true">
                  <span class="block h-full" :class="QUOTA_TONE_CLASS[r.tone]" :style="{ width: `${Math.max(r.five?.used ?? 0, r.seven?.used ?? 0)}%` }" />
                </span>
                <QuotaEtaLines :five="accountEta(a.id, r.homeKey, '5h', r.five)" :seven="accountEta(a.id, r.homeKey, '7d', r.seven)" :now-ms="minuteNow" />
                <span v-if="r.exhaustedUntil !== null" class="inline-flex items-center gap-1 text-2xs font-semibold text-st-error" data-quota-account-exhausted><OctagonAlert :size="11" aria-hidden="true" />{{ t('v105.quota.exhausted', { at: resetLabel(r.exhaustedUntil, minuteNow, locale) }) }}</span>
              </template>
            </div>
          </div>
          <div v-for="w in accountRows[a.id] ? [] : a.windows" :key="w.key" class="flex flex-col gap-1" :data-quota-window="w.key" :data-tone="w.tone">
            <div class="flex items-baseline gap-2">
              <span class="font-medium">{{ keyLabel(w.key) }}</span>
              <span class="font-semibold tabular-nums" :class="w.tone === 'critical' ? 'text-st-error' : w.tone === 'warn' ? 'text-warning' : 'text-ink'">{{ w.used }}%</span>
              <span class="ml-auto text-2xs font-semibold" :class="w.tone === 'critical' ? 'text-st-error' : w.tone === 'warn' ? 'text-warning' : 'text-ink-muted'" data-quota-level-word>{{ t(`v105.quota.level.${w.tone}`) }}</span>
            </div>
            <div class="relative h-1.5 w-full overflow-hidden rounded-sm bg-line-strong" aria-hidden="true">
              <span class="block h-full" :class="QUOTA_TONE_CLASS[w.tone]" :style="{ width: `${w.used}%` }" />
              <span class="absolute inset-y-0 w-px bg-ink-faint" :style="{ left: `${WARN_AT}%` }" />
              <span class="absolute inset-y-0 w-px bg-ink-faint" :style="{ left: `${CRITICAL_AT}%` }" />
            </div>
            <span class="text-2xs text-ink-muted" data-quota-reset>{{ resetText(w.resetsAt) }}</span>
            <span v-if="w.fullAt !== null" class="text-2xs font-semibold text-warning" data-quota-forecast>{{ fullText(w.fullAt) }}</span>
          </div>
          <QuotaEtaLines v-if="!accountRows[a.id]" :five="agentEta(a, '5h')" :seven="agentEta(a, '7d')" :now-ms="minuteNow" />
        </section>
        <div v-if="usage.hasData" class="flex items-baseline justify-between gap-2 tabular-nums" data-quota-cost>
          <span class="text-ink-muted">{{ t('v117.quota.costToday') }}</span>
          <b class="font-semibold">{{ formatCost(usage.todayCost, locale) }}</b>
        </div>
        <button type="button" class="ccm-btn self-start text-2xs" data-quota-open-usage @click="openUsage">{{ t('v117.quota.openUsage') }}</button>
      </div>
    </Transition>
    <CliVersionChip />
    <PaletteHint />
    <ShareModeChip />
    <HeavyChip />
    <FooterSysChip :slots-used="slots.used.value" :slot-projects="slots.projects.value" />
  </footer>
</template>

<style>
:root[data-ui='next'] .ccm-next-quota-fill {
  transition: width var(--ccm-dur-base) var(--ccm-ease-enter);
}
:root[data-ui='next'] .ccm-next-quota-enter-active,
:root[data-ui='next'] .ccm-next-quota-leave-active {
  transition:
    opacity var(--ccm-dur-base) var(--ccm-ease-enter),
    transform var(--ccm-dur-base) var(--ccm-ease-enter);
}
:root[data-ui='next'] .ccm-next-quota-enter-from,
:root[data-ui='next'] .ccm-next-quota-leave-to {
  opacity: 0;
  transform: translateY(4px);
}
:root[data-ui='next'][data-motion='off'] .ccm-next-quota-fill,
:root[data-ui='next'][data-motion='off'] .ccm-next-quota-enter-active,
:root[data-ui='next'][data-motion='off'] .ccm-next-quota-leave-active {
  transition: none;
}
</style>
