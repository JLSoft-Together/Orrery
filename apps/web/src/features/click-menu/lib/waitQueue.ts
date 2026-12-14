import { inboxGroupOf, type InboxItem } from './inbox'

export const WAIT_KEEP_DAYS = 14
export const WAIT_TICK_MAX_MS = 5 * 60_000
export const WAIT_DAYS_KEY = 'ccm.waitDays.v1'
export const WAIT_OPEN_KEY = 'ccm.waitQueue.open.v1'

export interface WaitRow {
  id: string
  paneKey?: string
  terminalId?: string
  project: string
  question: string
  since: number | null
  reason: 'menu' | 'permission' | 'question'
  item: InboxItem
}

export type WaitDays = Record<string, Record<string, number>>

export interface WaitSource {
  project: string
  question: string
}

export function waitQueue(items: readonly InboxItem[], sourceOf: (item: InboxItem) => WaitSource | null): WaitRow[] {
  const rows: WaitRow[] = []
  for (const item of items) {
    const group = inboxGroupOf(item.reason)
    if (group !== 'menu' && group !== 'permission' && group !== 'question') continue
    const src = sourceOf(item)
    if (!src) continue
    const at = item.since ? Date.parse(item.since) : NaN
    rows.push({
      id: item.id,
      ...(item.paneKey ? { paneKey: item.paneKey } : {}),
      ...(item.terminalId ? { terminalId: item.terminalId } : {}),
      project: src.project,
      question: src.question,
      since: Number.isFinite(at) ? at : null,
      reason: group,
      item,
    })
  }
  return rows.sort((a, b) => (a.since ?? Infinity) - (b.since ?? Infinity) || a.id.localeCompare(b.id))
}

export function oldestWait(rows: readonly WaitRow[]): WaitRow | null {
  return rows[0] ?? null
}

export function waitMinutes(since: number | null, nowMs: number): number | null {
  return since === null ? null : Math.max(0, Math.floor((nowMs - since) / 60_000))
}

export function formatWaitMs(ms: number): string {
  const total = Math.max(0, Math.round(ms / 60_000))
  const h = Math.floor(total / 60)
  const m = total % 60
  return h ? `${h}h ${m}m` : `${m}m`
}

const pad = (n: number): string => String(n).padStart(2, '0')

export function dayKey(ms: number): string {
  const d = new Date(ms)
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
}

export function pruneWaitDays(days: WaitDays, nowMs: number): WaitDays {
  const oldest = dayKey(nowMs - (WAIT_KEEP_DAYS - 1) * 86_400_000)
  return Object.fromEntries(Object.entries(days).filter(([day]) => day >= oldest))
}

export function accrueWait(days: WaitDays, prevAt: number, nowMs: number, projects: readonly string[]): WaitDays {
  const delta = Math.min(Math.max(0, nowMs - prevAt), WAIT_TICK_MAX_MS)
  const names = [...new Set(projects.filter(Boolean))]
  if (!delta || !names.length) return days
  const day = dayKey(nowMs)
  const today = { ...(days[day] ?? {}) }
  for (const name of names) today[name] = (today[name] ?? 0) + delta
  return pruneWaitDays({ ...days, [day]: today }, nowMs)
}

export function dayTotals(days: WaitDays, day: string): { project: string; ms: number }[] {
  return Object.entries(days[day] ?? {})
    .map(([project, ms]) => ({ project, ms }))
    .filter((r) => r.ms >= 60_000)
    .sort((a, b) => b.ms - a.ms || a.project.localeCompare(b.project))
}

export function parseWaitDays(raw: unknown, nowMs: number): WaitDays {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {}
  const out: WaitDays = {}
  for (const [day, byProject] of Object.entries(raw as Record<string, unknown>)) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(day) || !byProject || typeof byProject !== 'object' || Array.isArray(byProject)) continue
    const clean: Record<string, number> = {}
    for (const [project, ms] of Object.entries(byProject as Record<string, unknown>)) if (typeof ms === 'number' && Number.isFinite(ms) && ms > 0) clean[project] = ms
    if (Object.keys(clean).length) out[day] = clean
  }
  return pruneWaitDays(out, nowMs)
}
