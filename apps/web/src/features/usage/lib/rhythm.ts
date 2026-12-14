import type { SessionRecord } from '@ccm/shared'

export const SHORT_SESSION_MS = 120_000

export interface RhythmSession {
  id: string
  title: string
  cwd?: string
  startedAt: number
  durationMs: number
  workingMs?: number
  costUsd?: number
}

export interface RhythmGrid {
  counts: number[][]
  cells: RhythmSession[][]
  max: number
  total: number
  hidden: number
  skipped: number
  peakHour: number | null
  peakCell: { weekday: number; hour: number } | null
}

export const cellKey = (weekday: number, hour: number): number => weekday * 24 + hour

export function toRhythmSession(r: SessionRecord): RhythmSession | null {
  if (!r.startedAt) return null
  const start = Date.parse(r.startedAt)
  const end = Date.parse(r.endedAt)
  if (!Number.isFinite(start) || !Number.isFinite(end) || end < start) return null
  return {
    id: r.id,
    title: r.title,
    cwd: r.cwd,
    startedAt: start,
    durationMs: end - start,
    workingMs: r.workingMs,
    costUsd: typeof r.costUsd === 'number' && Number.isFinite(r.costUsd) ? r.costUsd : undefined,
  }
}

export function rhythmGrid(records: readonly SessionRecord[], hideShort: boolean): RhythmGrid {
  const counts = Array.from({ length: 7 }, () => Array<number>(24).fill(0))
  const cells: RhythmSession[][] = Array.from({ length: 7 * 24 }, () => [])
  let total = 0
  let hidden = 0
  let skipped = 0
  for (const r of records) {
    const s = toRhythmSession(r)
    if (!s) {
      skipped++
      continue
    }
    if (hideShort && s.durationMs < SHORT_SESSION_MS) {
      hidden++
      continue
    }
    const d = new Date(s.startedAt)
    const weekday = (d.getDay() + 6) % 7
    const hour = d.getHours()
    counts[weekday]![hour]!++
    cells[cellKey(weekday, hour)]!.push(s)
    total++
  }
  for (const list of cells) list.sort((a, b) => b.startedAt - a.startedAt)
  let max = 0
  let peakCell: RhythmGrid['peakCell'] = null
  const byHour = Array<number>(24).fill(0)
  counts.forEach((row, weekday) =>
    row.forEach((n, hour) => {
      byHour[hour]! += n
      if (n > max) {
        max = n
        peakCell = { weekday, hour }
      }
    }),
  )
  let peakHour: number | null = null
  let best = 0
  byHour.forEach((n, hour) => {
    if (n > best) {
      best = n
      peakHour = hour
    }
  })
  return { counts, cells, max, total, hidden, skipped, peakHour, peakCell }
}

export const rhythmLevel = (n: number, max: number): number => (n <= 0 || max <= 0 ? 0 : Math.min(4, Math.ceil((n / max) * 4)))

export const cellLabel = (n: number): string => (n > 99 ? '99+' : n > 0 ? String(n) : '')
