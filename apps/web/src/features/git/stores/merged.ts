import { ref } from 'vue'
import { defineStore } from 'pinia'
import { hasWtMerge, wtCompare } from '../../../core/lib/preview'
import { PROBED_MAX, capSeen, mergedKey, parseSeen, probeDue, verdictOf, type MergedFact } from '../lib/mergedBranches'

const SEEN_KEY = 'ccm.rail.aheadSeen'

function loadSeen(): string[] {
  try {
    return parseSeen(localStorage.getItem(SEEN_KEY))
  } catch {
    return []
  }
}

export const useMergedStore = defineStore('merged', () => {
  const facts = ref<Record<string, MergedFact>>({})
  const seen = ref<string[]>(loadSeen())
  const probedAt = new Map<string, number>()
  const inflight = new Set<string>()

  function markSeen(key: string): void {
    if (seen.value.includes(key)) return
    seen.value = capSeen(seen.value, key)
    try {
      localStorage.setItem(SEEN_KEY, JSON.stringify(seen.value))
    } catch {
      return
    }
  }

  function set(dir: string, branch: string, merged: boolean, viaPr = false): void {
    const key = mergedKey(dir, branch)
    const prev = facts.value[key]
    if (prev && prev.merged === merged && prev.viaPr === viaPr) return
    facts.value = { ...facts.value, [key]: { merged, viaPr } }
  }

  function isMerged(dir: string, branch: string): boolean | undefined {
    const key = mergedKey(dir, branch)
    return verdictOf(facts.value[key], seen.value.includes(key))
  }

  async function probe(dir: string, branch: string): Promise<void> {
    if (!hasWtMerge) return
    const key = mergedKey(dir, branch)
    if (inflight.has(key) || !probeDue(probedAt.get(key), Date.now())) return
    inflight.add(key)
    probedAt.delete(key)
    probedAt.set(key, Date.now())
    if (probedAt.size > PROBED_MAX) probedAt.delete(probedAt.keys().next().value as string)
    try {
      const res = await wtCompare(dir, branch)
      if (!res.ok) return
      if (res.ahead > 0) markSeen(key)
      const prev = facts.value[key]
      if (prev?.viaPr) {
        if (prev.ahead === undefined) facts.value = { ...facts.value, [key]: { ...prev, ahead: res.ahead } }
        else if (res.ahead > prev.ahead) facts.value = { ...facts.value, [key]: { merged: false, viaPr: false } }
        return
      }
      set(dir, branch, res.merged)
    } catch {
      return
    } finally {
      inflight.delete(key)
    }
  }

  return { facts, isMerged, set, probe, markSeen }
})
