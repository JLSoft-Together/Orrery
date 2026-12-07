import type { QuotaSample } from '../../quota/forecast'

export const ETA_WINDOW_MS = 60 * 60_000
export const ETA_MIN_SPAN_MS = 15 * 60_000
export const ETA_MIN_SPAN_MIN = ETA_MIN_SPAN_MS / 60_000

export type EtaReason = 'ok' | 'nodata' | 'idle' | 'limit' | 'reset'

export interface WindowEta {
  perHour: number | null
  etaMs: number | null
  reason: EtaReason
}

export interface EtaInput {
  samples: readonly QuotaSample[]
  resetsAt: number | null
}

export interface EtaSummary {
  perHour: number | null
  etaMs: number | null
  noData: boolean
}

const NO_DATA: WindowEta = { perHour: null, etaMs: null, reason: 'nodata' }

export function windowEta(samples: readonly QuotaSample[], clock: number, resetsAt: number | null): WindowEta {
  const nowMs = Math.max(clock, samples[samples.length - 1]?.at ?? 0)
  const recent = samples.filter((s) => nowMs - s.at <= ETA_WINDOW_MS && s.at <= nowMs && Number.isFinite(s.pct))
  if (recent.length < 2) return NO_DATA
  const first = recent[0]!
  const last = recent[recent.length - 1]!
  const span = last.at - first.at
  if (span < ETA_MIN_SPAN_MS) return NO_DATA
  const perHour = Math.max(0, ((last.pct - first.pct) / span) * 3_600_000)
  if (last.pct >= 100) return { perHour, etaMs: null, reason: 'limit' }
  if (perHour <= 0) return { perHour: 0, etaMs: null, reason: 'idle' }
  const etaMs = Math.max(0, last.at + ((100 - last.pct) / perHour) * 3_600_000 - nowMs)
  if (resetsAt !== null && resetsAt > nowMs && nowMs + etaMs >= resetsAt) return { perHour, etaMs: null, reason: 'reset' }
  return { perHour, etaMs, reason: 'ok' }
}

export function summarizeEta(wins: readonly (WindowEta | null)[]): EtaSummary {
  const live = wins.filter((w): w is WindowEta => w !== null && w.reason !== 'nodata')
  if (!live.length) return { perHour: null, etaMs: null, noData: true }
  const hit = live.filter((w) => w.reason === 'ok' && w.etaMs !== null).sort((a, b) => a.etaMs! - b.etaMs!)[0]
  const pick = hit ?? live[0]!
  return { perHour: pick.perHour, etaMs: hit?.etaMs ?? null, noData: false }
}

export function etaSummaryOf(five: EtaInput | null, seven: EtaInput | null, nowMs: number): EtaSummary {
  return summarizeEta([five ? windowEta(five.samples, nowMs, five.resetsAt) : null, seven ? windowEta(seven.samples, nowMs, seven.resetsAt) : null])
}

export function burnLabel(perHour: number): string {
  const v = perHour >= 10 ? Math.round(perHour) : Math.round(perHour * 10) / 10
  return `${v}%`
}
