import { defineStore } from 'pinia'
import { ref, watch } from 'vue'
import type { PlanLimits } from '@ccm/shared'
import { useExtrasStore } from '../../../core/stores/extras'
import { pushSample, type QuotaSample } from '../../quota/forecast'
import type { QuotaAgentId, QuotaKey } from '../lib/quotaBar'

export const sampleKey = (agent: QuotaAgentId, home: string, key: QuotaKey): string => `${agent}:${home}:${key}`

export const useAccountSamplesStore = defineStore('accountQuotaSamples', () => {
  const extras = useExtrasStore()
  const samples = ref<Record<string, QuotaSample[]>>({})

  function take(agent: QuotaAgentId, byHome: Record<string, PlanLimits> | undefined): void {
    if (!byHome) return
    const at = Date.now()
    for (const [home, l] of Object.entries(byHome)) {
      for (const [key, w] of [
        ['5h', l.fiveHour],
        ['7d', l.sevenDay],
      ] as const) {
        if (!w || !Number.isFinite(w.usedPct)) continue
        const id = sampleKey(agent, home, key)
        samples.value[id] = pushSample(samples.value[id] ?? [], at, w.usedPct)
      }
    }
  }

  watch(() => extras.limits?.byHome, (v) => take('claude', v), { immediate: true })
  watch(() => extras.codexLimits?.byHome, (v) => take('codex', v), { immediate: true })

  const of = (agent: QuotaAgentId, home: string, key: QuotaKey): QuotaSample[] => samples.value[sampleKey(agent, home, key)] ?? []

  return { samples, of }
})
