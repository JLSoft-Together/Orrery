import type { AccountGroup, AccountInfo, AccountProvider } from './bridge'
import { loginExpiry, parseExpiresAt, type LoginExpiry } from './loginExpiry'

export const SYSTEM_ID = 'system'
export const AUTO_PICK = 'auto'
export const PROVIDERS: readonly AccountProvider[] = ['claude', 'codex']

export interface AccountLimit {
  usedPct: number
  resetsAt: number | null
}

export type LimitsByHome = Record<string, AccountLimit>

export const emptyGroup = (): AccountGroup => ({ pick: SYSTEM_ID, list: [{ id: SYSTEM_ID, email: null, plan: null, loggedIn: true, homeKey: SYSTEM_ID }] })

export function normalizeGroup(raw: unknown): AccountGroup {
  if (!raw || typeof raw !== 'object') return emptyGroup()
  const g = raw as { pick?: unknown; list?: unknown }
  const list: AccountInfo[] = []
  const seen = new Set<string>()
  for (const item of Array.isArray(g.list) ? g.list : []) {
    if (!item || typeof item !== 'object') continue
    const a = item as Partial<AccountInfo>
    if (typeof a.id !== 'string' || !a.id || seen.has(a.id)) continue
    seen.add(a.id)
    const expiresAt = parseExpiresAt(a.loginExpiresAt)
    list.push({
      id: a.id,
      email: typeof a.email === 'string' && a.email ? a.email : null,
      plan: typeof a.plan === 'string' && a.plan ? a.plan : null,
      loggedIn: a.loggedIn !== false,
      homeKey: typeof a.homeKey === 'string' && a.homeKey ? a.homeKey : a.id,
      ...(expiresAt === null ? {} : { loginExpiresAt: expiresAt }),
    })
  }
  if (!seen.has(SYSTEM_ID)) list.unshift(emptyGroup().list[0]!)
  return { pick: typeof g.pick === 'string' && g.pick ? g.pick : SYSTEM_ID, list }
}

export const signedIn = (g: AccountGroup): AccountInfo[] => g.list.filter((a) => a.loggedIn)

export const canAuto = (g: AccountGroup): boolean => signedIn(g).length >= 2

export const showSwitcher = (g: AccountGroup): boolean => g.list.length >= 2

export function selectedId(g: AccountGroup): string {
  if (g.pick === AUTO_PICK) return canAuto(g) ? AUTO_PICK : (g.list.find((a) => a.id === SYSTEM_ID) ?? g.list[0])?.id ?? SYSTEM_ID
  return g.list.some((a) => a.id === g.pick) ? g.pick : (g.list.find((a) => a.id === SYSTEM_ID) ?? g.list[0])?.id ?? SYSTEM_ID
}

export const accountOf = (g: AccountGroup, id: string): AccountInfo | null => g.list.find((a) => a.id === id) ?? null

export function autoTarget(g: AccountGroup, limits: LimitsByHome, now = Date.now()): AccountInfo | null {
  let best: { a: AccountInfo; pct: number } | null = null
  for (const a of signedIn(g)) {
    const l = limits[a.homeKey]
    if (!l || !Number.isFinite(l.usedPct)) continue
    const out = l.usedPct >= 100 && (l.resetsAt === null || l.resetsAt > now)
    if (out) continue
    if (!best || l.usedPct < best.pct) best = { a, pct: l.usedPct }
  }
  return best?.a ?? null
}

export const NEAR_LIMIT_PCT = 80

export function effectiveAccount(g: AccountGroup, limits: LimitsByHome, now = Date.now()): AccountInfo | null {
  const id = selectedId(g)
  return id === AUTO_PICK ? autoTarget(g, limits, now) : accountOf(g, id)
}

export function nearLimit(g: AccountGroup, limits: LimitsByHome, now = Date.now()): boolean {
  const a = effectiveAccount(g, limits, now)
  const l = a ? limits[a.homeKey] : undefined
  if (!l || !Number.isFinite(l.usedPct)) return false
  if (l.resetsAt !== null && l.resetsAt <= now) return false
  return l.usedPct >= NEAR_LIMIT_PCT
}

export type ChipLabel = { kind: 'auto'; email: string | null } | { kind: 'account'; email: string | null }

export function chipLabel(g: AccountGroup, limits: LimitsByHome, now = Date.now()): ChipLabel {
  const id = selectedId(g)
  if (id === AUTO_PICK) return { kind: 'auto', email: autoTarget(g, limits, now)?.email ?? null }
  return { kind: 'account', email: accountOf(g, id)?.email ?? null }
}

export interface RowTags {
  system: boolean
  relogin: boolean
  panes: number
  limit: AccountLimit | null
  expiry: LoginExpiry | null
}

export function rowTags(a: AccountInfo, panes: number, limits: LimitsByHome, now = Date.now()): RowTags {
  return {
    system: a.id === SYSTEM_ID,
    relogin: !a.loggedIn,
    panes: Math.max(0, panes | 0),
    limit: a.loggedIn ? (limits[a.homeKey] ?? null) : null,
    expiry: a.loggedIn ? loginExpiry(a.loginExpiresAt, now) : null,
  }
}

export function limitPct(l: AccountLimit): number {
  return Math.max(0, Math.min(100, Math.round(l.usedPct)))
}
