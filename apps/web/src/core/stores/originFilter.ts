import { defineStore } from 'pinia'
import { ref, watch } from 'vue'
import { ORIGIN_FILTERS, purgeCutoff, type OriginFilter } from '../lib/sessionOrigin'

const KEY = 'ccm.origin'

interface Saved {
  history?: OriginFilter
  usage?: OriginFilter
  purgedBefore?: number | null
}

function load(): Saved {
  try {
    const raw = localStorage.getItem(KEY)
    return raw ? (JSON.parse(raw) as Saved) : {}
  } catch {
    return {}
  }
}

const valid = (v: unknown, fallback: OriginFilter): OriginFilter => (ORIGIN_FILTERS.includes(v as OriginFilter) ? (v as OriginFilter) : fallback)

export const useOriginFilterStore = defineStore('originFilter', () => {
  const saved = load()
  const history = ref<OriginFilter>(valid(saved.history, 'mine'))
  const usage = ref<OriginFilter>(valid(saved.usage, 'all'))
  const purgedBefore = ref<number | null>(typeof saved.purgedBefore === 'number' && Number.isFinite(saved.purgedBefore) ? saved.purgedBefore : null)

  watch([history, usage, purgedBefore], () => {
    try {
      localStorage.setItem(KEY, JSON.stringify({ history: history.value, usage: usage.value, purgedBefore: purgedBefore.value }))
    } catch {
      return
    }
  })

  function purgeOld(now: number = Date.now()): void {
    purgedBefore.value = purgeCutoff(now)
  }

  function restorePurged(): void {
    purgedBefore.value = null
  }

  return { history, usage, purgedBefore, purgeOld, restorePurged }
})
