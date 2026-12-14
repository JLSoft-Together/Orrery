import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import type { InsertRequest } from './workspace'

export interface DeferredRequests {
  insert?: InsertRequest
  restart?: { id: number; paneKey: string }
}

export const useSleepStore = defineStore('paneSleep', () => {
  const asleep = ref<Record<string, number>>({})
  const lean = ref<Record<string, true>>({})

  const deferred = new Map<string, DeferredRequests>()
  const waking = new Set<string>()

  const count = computed(() => Object.keys(asleep.value).length)
  const isAsleep = (key: string): boolean => key in asleep.value
  const isLean = (key: string): boolean => key in lean.value
  const freedMb = (key: string): number => asleep.value[key] ?? 0

  function sleep(keys: readonly string[], mbOf: (key: string) => number): void {
    const next = { ...asleep.value }
    for (const k of keys) if (!(k in next)) next[k] = mbOf(k)
    asleep.value = next
  }

  function wake(keys: readonly string[]): void {
    if (!keys.some((k) => k in asleep.value)) return
    const next = { ...asleep.value }
    for (const k of keys) {
      if (k in next) waking.add(k)
      delete next[k]
    }
    asleep.value = next
  }

  const isPending = (key: string): boolean => key in asleep.value || waking.has(key)

  function defer(key: string, req: DeferredRequests): void {
    deferred.set(key, { ...deferred.get(key), ...req })
  }

  function takeDeferred(key: string): DeferredRequests | undefined {
    const req = deferred.get(key)
    deferred.delete(key)
    waking.delete(key)
    return req
  }

  function dropDeferred(key: string): void {
    deferred.delete(key)
    waking.delete(key)
  }

  function trim(keys: readonly string[]): void {
    const next = { ...lean.value }
    for (const k of keys) next[k] = true
    lean.value = next
  }

  function prune(valid: ReadonlySet<string>): void {
    for (const k of [...deferred.keys(), ...waking]) if (!valid.has(k)) dropDeferred(k)
    const gone = Object.keys(asleep.value).filter((k) => !valid.has(k))
    if (gone.length) {
      wake(gone)
      for (const k of gone) dropDeferred(k)
    }
    const leanGone = Object.keys(lean.value).filter((k) => !valid.has(k))
    if (leanGone.length) {
      const next = { ...lean.value }
      for (const k of leanGone) delete next[k]
      lean.value = next
    }
  }

  return { asleep, lean, count, isAsleep, isLean, isPending, freedMb, sleep, wake, defer, takeDeferred, dropDeferred, trim, prune }
})
