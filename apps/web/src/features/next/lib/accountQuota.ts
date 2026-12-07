import type { PlanLimits } from '@ccm/shared'
import type { AccountInfo, LimitsByHome } from '@features/accounts'
import { limitLevel, type LimitLevel } from '../../../core/lib/headerStatus'

export interface AccountWindow {
  used: number
  resetsAt: number | null
}

export interface AccountQuotaRow {
  id: string
  homeKey: string
  email: string | null
  plan: string | null
  five: AccountWindow | null
  seven: AccountWindow | null
  tone: LimitLevel
  exhaustedUntil: number | null
}

const clampPct = (v: number): number => Math.min(100, Math.max(0, Math.round(v)))

function windowOf(w: { usedPct: number; resetsAt?: string } | undefined): AccountWindow | null {
  if (!w || !Number.isFinite(w.usedPct)) return null
  const at = w.resetsAt ? Date.parse(w.resetsAt) : NaN
  return { used: clampPct(w.usedPct), resetsAt: Number.isFinite(at) ? at : null }
}

export function toLimitsByHome(byHome: Record<string, PlanLimits> | undefined): LimitsByHome {
  const out: LimitsByHome = {}
  for (const [home, l] of Object.entries(byHome ?? {})) {
    const wins = [windowOf(l.fiveHour), windowOf(l.sevenDay)].filter((w): w is AccountWindow => w !== null)
    if (!wins.length) continue
    const worst = wins.reduce((a, b) => (b.used > a.used ? b : a))
    out[home] = { usedPct: worst.used, resetsAt: worst.resetsAt }
  }
  return out
}

export function accountQuotaRows(byHome: Record<string, PlanLimits> | undefined, accounts: readonly AccountInfo[], nowMs: number): AccountQuotaRow[] {
  const rows: AccountQuotaRow[] = []
  for (const a of accounts) {
    if (!a.loggedIn) continue
    const l = byHome?.[a.homeKey]
    const five = windowOf(l?.fiveHour)
    const seven = windowOf(l?.sevenDay)
    const used = Math.max(five?.used ?? -1, seven?.used ?? -1)
    const full = [five, seven].find((w) => w && w.used >= 100 && w.resetsAt !== null && w.resetsAt > nowMs)
    rows.push({
      id: a.id,
      homeKey: a.homeKey,
      email: a.email,
      plan: a.plan,
      five,
      seven,
      tone: used < 0 ? 'ok' : limitLevel(100 - used),
      exhaustedUntil: full?.resetsAt ?? null,
    })
  }
  return rows
}

export const hasQuotaData = (r: AccountQuotaRow): boolean => r.five !== null || r.seven !== null

export function showAccountRows(rows: readonly AccountQuotaRow[]): boolean {
  return rows.filter(hasQuotaData).length >= 2
}
