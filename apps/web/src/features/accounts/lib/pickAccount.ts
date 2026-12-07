import type { AccountGroup, AccountInfo } from './bridge'
import { signedIn, type AccountLimit } from './accountView'

export interface PickLimit extends AccountLimit {
  sevenDayPct?: number
}

export interface PickContext {
  group: AccountGroup
  limits: Readonly<Record<string, PickLimit>>
  currentId: string
  hits?: Readonly<Record<string, number | null>>
  now?: number
}

const live = (resetsAt: number | null | undefined, now: number): boolean => resetsAt === null || resetsAt === undefined || resetsAt > now

export function outOfQuota(a: AccountInfo, ctx: Pick<PickContext, 'limits' | 'hits' | 'now'>): boolean {
  const now = ctx.now ?? Date.now()
  const hit = ctx.hits?.[a.id]
  if (hit !== undefined && live(hit, now)) return true
  const l = ctx.limits[a.homeKey]
  return !!l && Number.isFinite(l.usedPct) && l.usedPct >= 100 && live(l.resetsAt, now)
}

export function pickCandidates(ctx: PickContext): AccountInfo[] {
  return signedIn(ctx.group).filter((a) => a.id !== ctx.currentId && !outOfQuota(a, ctx))
}

export function pickAccount(ctx: PickContext): AccountInfo | null {
  const list = pickCandidates(ctx)
  if (!list.length) return null
  const withData = list.filter((a) => Number.isFinite(ctx.limits[a.homeKey]?.usedPct))
  if (withData.length) {
    const week = (a: AccountInfo): number => ctx.limits[a.homeKey]?.sevenDayPct ?? Number.POSITIVE_INFINITY
    return withData.reduce((best, a) => {
      const d = ctx.limits[a.homeKey]!.usedPct - ctx.limits[best.homeKey]!.usedPct
      return d < 0 || (d === 0 && week(a) < week(best)) ? a : best
    })
  }
  const all = ctx.group.list
  const at = all.findIndex((a) => a.id === ctx.currentId)
  for (let step = 1; step <= all.length; step++) {
    const a = all[(Math.max(at, -1) + step) % all.length]!
    if (list.includes(a)) return a
  }
  return list[0] ?? null
}
