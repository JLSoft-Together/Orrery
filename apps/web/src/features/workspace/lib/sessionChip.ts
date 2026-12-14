import { clampCostWarn, COST_WARN_DEFAULT, COST_WARN_MAX } from '../../../core/lib/settingLimits'

export { clampCostWarn, COST_WARN_DEFAULT, COST_WARN_MAX }

export type ChipLevel = 'ok' | 'warn' | 'over'

export const CHIP_WARN_RATIO = 0.7

export interface ChipInput {
  contextTokens: number | undefined
  contextWarn: number
  costUsd: number | undefined
  costWarn: number
}

export interface ChipPart {
  value: number
  level: ChipLevel
  limit: number
}

export interface ChipState {
  level: ChipLevel
  context: ChipPart | null
  cost: ChipPart | null
}

const RANK: Record<ChipLevel, number> = { ok: 0, warn: 1, over: 2 }

const real = (n: number | undefined): n is number => typeof n === 'number' && Number.isFinite(n) && n >= 0

export function levelOf(value: number, limit: number): ChipLevel {
  if (!Number.isFinite(limit) || limit <= 0) return 'ok'
  if (value >= limit) return 'over'
  return value >= limit * CHIP_WARN_RATIO ? 'warn' : 'ok'
}

export function chipState(i: ChipInput): ChipState | null {
  const context = real(i.contextTokens) && i.contextTokens > 0 ? { value: i.contextTokens, level: levelOf(i.contextTokens, i.contextWarn), limit: i.contextWarn } : null
  const cost = real(i.costUsd) && i.costUsd > 0 ? { value: i.costUsd, level: levelOf(i.costUsd, i.costWarn), limit: i.costWarn } : null
  if (!context && !cost) return null
  const level = [context?.level, cost?.level].reduce<ChipLevel>((a, b) => (b && RANK[b] > RANK[a] ? b : a), 'ok')
  return { level, context, cost }
}

export interface DayCost {
  usd: number
  priced: number
  total: number
}

export function reportedDayCost(records: readonly { endedAt: string; costUsd?: number }[], day: string): DayCost {
  let usd = 0
  let priced = 0
  let total = 0
  for (const r of records) {
    const at = new Date(r.endedAt)
    if (Number.isNaN(at.getTime())) continue
    const key = `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, '0')}-${String(at.getDate()).padStart(2, '0')}`
    if (key !== day) continue
    total++
    if (real(r.costUsd)) {
      usd += r.costUsd
      priced++
    }
  }
  return { usd, priced, total }
}
