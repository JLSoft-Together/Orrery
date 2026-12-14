import { TERM_SCROLLBACK } from './termBuffer'

export const HEAVY_RAM_PCT = 85
export const HEAVY_PANES = 12
export const HEAVY_SESSION_BYTES = 6 * 1024 ** 3
export const SUGGEST_IDLE_MS = 10 * 60_000
export const LEAN_SCROLLBACK = 500

const ASSUMED_COLS = 120
const ASSUMED_ROWS = 40
const BYTES_PER_CELL = 12
const RENDERER_BYTES = 8 * 1024 ** 2
const MB = 1024 ** 2

export type HeavyReason = 'ram' | 'panes' | 'sessions'

export interface HeavyInput {
  ramPct: number | null
  ptyCount: number
  sessionBytes: number | null
}

export function heavyReasons(i: HeavyInput): HeavyReason[] {
  const out: HeavyReason[] = []
  if (i.ramPct !== null && i.ramPct >= HEAVY_RAM_PCT) out.push('ram')
  if (i.ptyCount > HEAVY_PANES) out.push('panes')
  if (i.sessionBytes !== null && i.sessionBytes >= HEAVY_SESSION_BYTES) out.push('sessions')
  return out
}

export const termScrollback = (lean: boolean): number => (lean ? LEAN_SCROLLBACK : TERM_SCROLLBACK)

export function estimateXtermMb(lean: boolean, renderer: boolean): number {
  const cells = (termScrollback(lean) + ASSUMED_ROWS) * ASSUMED_COLS
  const bytes = cells * BYTES_PER_CELL + (renderer ? RENDERER_BYTES : 0)
  return Math.max(1, Math.round(bytes / MB))
}

export interface SleepPaneLike {
  state: string
  pendingCommand?: string
  prefill?: string
  openTicket?: string
  typeKeys?: string
}

export function canSleepPane(p: SleepPaneLike): boolean {
  return p.state === 'running' && !p.pendingCommand && !p.prefill && !p.openTicket && !p.typeKeys
}

export interface SleepRow {
  key: string
  ramBytes: number | null
  idleSinceMs: number | null
  asleep: boolean
  lean: boolean
  sleepable: boolean
}

export function rankSleepRows<T extends SleepRow>(rows: readonly T[]): T[] {
  return [...rows].sort((a, b) => {
    if (a.asleep !== b.asleep) return a.asleep ? 1 : -1
    const ra = a.ramBytes ?? -1
    const rb = b.ramBytes ?? -1
    if (ra !== rb) return rb - ra
    const ia = a.idleSinceMs ?? Number.POSITIVE_INFINITY
    const ib = b.idleSinceMs ?? Number.POSITIVE_INFINITY
    return ia - ib
  })
}

export function idleFor(row: Pick<SleepRow, 'idleSinceMs'>, now: number): number | null {
  return row.idleSinceMs === null ? null : Math.max(0, now - row.idleSinceMs)
}

export function suggestKeys(rows: readonly SleepRow[], now: number): string[] {
  return rows.filter((r) => r.sleepable && !r.asleep && (idleFor(r, now) ?? -1) >= SUGGEST_IDLE_MS).map((r) => r.key)
}

export function sleepSavedMb(rows: readonly SleepRow[], keys: ReadonlySet<string>): number {
  let mb = 0
  for (const r of rows) if (keys.has(r.key) && r.sleepable && !r.asleep) mb += estimateXtermMb(r.lean, true)
  return mb
}
