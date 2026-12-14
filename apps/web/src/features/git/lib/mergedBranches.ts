import { dirKey } from '../../../core/stores/favorites'

export const AHEAD_SEEN_MAX = 300
export const PROBE_TTL_MS = 120_000

export interface MergedFact {
  merged: boolean
  viaPr: boolean
  ahead?: number
}

export const PROBED_MAX = 300

export const mergedKey = (dir: string, branch: string): string => `${dirKey(dir)}|${branch}`

export function verdictOf(fact: MergedFact | undefined, aheadSeen: boolean): boolean | undefined {
  if (!fact) return undefined
  if (!fact.merged) return false
  return fact.viaPr || aheadSeen
}

export function capSeen(list: readonly string[], key: string, max = AHEAD_SEEN_MAX): string[] {
  if (list.includes(key)) return [...list]
  const next = [...list, key]
  return next.length > max ? next.slice(next.length - max) : next
}

export function parseSeen(raw: string | null): string[] {
  try {
    const v: unknown = JSON.parse(raw ?? 'null')
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string').slice(-AHEAD_SEEN_MAX) : []
  } catch {
    return []
  }
}

export function probeDue(last: number | undefined, now: number, ttl = PROBE_TTL_MS): boolean {
  return last === undefined || now - last >= ttl
}
