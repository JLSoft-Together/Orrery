export const HANDOFF_LIST_MAX = 5
export const PREVIEW_LINES = 15
export const PREVIEW_LINE_MAX = 200
export const HANDED_OFF_KEEP_MS = 3_600_000

export interface HandoffEntry {
  name: string
  modifiedAt: number
  bytes: number
}

export type HandedOffState = 'none' | 'kept' | 'expired'

export const isHandoffName = (name: string): boolean => name.length <= 200 && /^HANDOFF[^/\\\0]*\.md$/.test(name) && !name.includes('..')

export function parseHandoffList(raw: unknown): HandoffEntry[] {
  if (!Array.isArray(raw)) return []
  const out: HandoffEntry[] = []
  for (const v of raw) {
    if (!v || typeof v !== 'object') continue
    const e = v as Record<string, unknown>
    if (typeof e.name !== 'string' || !isHandoffName(e.name)) continue
    if (typeof e.modifiedAt !== 'number' || !Number.isFinite(e.modifiedAt) || e.modifiedAt <= 0) continue
    out.push({ name: e.name, modifiedAt: e.modifiedAt, bytes: typeof e.bytes === 'number' && Number.isFinite(e.bytes) ? e.bytes : 0 })
  }
  return out.sort((a, b) => b.modifiedAt - a.modifiedAt || a.name.localeCompare(b.name)).slice(0, HANDOFF_LIST_MAX)
}

export function parsePreview(raw: unknown): string[] | null {
  if (!raw || typeof raw !== 'object') return null
  const r = raw as { ok?: unknown; lines?: unknown }
  if (r.ok !== true || !Array.isArray(r.lines)) return null
  return r.lines
    .filter((l): l is string => typeof l === 'string')
    .slice(0, PREVIEW_LINES)
    .map((l) => (l.length > PREVIEW_LINE_MAX ? l.slice(0, PREVIEW_LINE_MAX) : l))
}

export const handoffPrompt = (name: string): string => `Read .planning/${name} and continue the work from where it stops.`

export function handedOffState(at: number | undefined, now: number): HandedOffState {
  if (!at) return 'none'
  return now - at >= HANDED_OFF_KEEP_MS ? 'expired' : 'kept'
}

export const newestHandoff = (list: readonly HandoffEntry[]): HandoffEntry | null => list[0] ?? null
