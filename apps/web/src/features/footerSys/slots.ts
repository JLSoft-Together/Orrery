import { SYS_HIGH_AT, SYS_WARN_AT, type SysLevel } from './format'

export const SLOT_MAX = 6
export const SLOT_SHARE = 0.9
const MB = 1024 ** 2
const MB_PER_SLOT = 2048

export interface SlotProject {
  name: string
  n: number
}

export function slotCap(threads: number, totalBytes: number): number {
  const budgetThreads = Math.max(1, Math.floor(threads * SLOT_SHARE))
  const budgetMb = Math.floor((totalBytes / MB) * SLOT_SHARE)
  return Math.max(1, Math.min(SLOT_MAX, Math.floor(budgetThreads / 2), Math.floor(budgetMb / MB_PER_SLOT)))
}

export function slotPct(used: number, cap: number): number {
  return cap > 0 ? Math.round((used / cap) * 100) : 0
}

export function slotLevel(used: number, cap: number): SysLevel {
  const pct = slotPct(used, cap)
  return pct >= SYS_HIGH_AT ? 'high' : pct >= SYS_WARN_AT ? 'warn' : 'ok'
}

export function groupSlots(names: readonly string[]): SlotProject[] {
  const map = new Map<string, number>()
  for (const n of names) map.set(n, (map.get(n) ?? 0) + 1)
  return [...map.entries()].map(([name, n]) => ({ name, n })).sort((a, b) => b.n - a.n || a.name.localeCompare(b.name))
}

export function slotTip(used: number, cap: number, projects: readonly SlotProject[]): string {
  const head = `${used}/${cap}`
  return projects.length ? `${head}\n${projects.map((p) => `${p.name}: ${p.n}`).join('\n')}` : head
}
