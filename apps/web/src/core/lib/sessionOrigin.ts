import type { SessionOrigin } from '@ccm/shared'

export type OriginFilter = 'all' | 'mine' | 'machine'

export const ORIGIN_FILTERS: readonly OriginFilter[] = ['all', 'mine', 'machine']
export const MACHINE_PURGE_DAYS = 7

const TEMP_ROOTS = ['/tmp', '/private/tmp', '/var/tmp', '/var/folders', '/private/var/folders']

export function isMachineCwd(cwd: string | undefined): boolean {
  if (!cwd) return false
  const p = cwd.replace(/\\/g, '/').toLowerCase().replace(/\/+$/, '')
  if (TEMP_ROOTS.some((r) => p === r || p.startsWith(`${r}/`))) return true
  return p.includes('/appdata/local/temp') || p.includes('/ccm-e2e')
}

export function originOf(r: { origin?: SessionOrigin; cwd?: string }): SessionOrigin {
  if (r.origin) return r.origin
  return isMachineCwd(r.cwd) ? 'machine' : 'mine'
}

export function matchesOrigin(origin: SessionOrigin, filter: OriginFilter): boolean {
  return filter === 'all' || origin === filter
}

export function purgeCutoff(now: number): number {
  return now - MACHINE_PURGE_DAYS * 86_400_000
}

export function purgedMachine(r: { origin?: SessionOrigin; cwd?: string; endedAt: string }, before: number | null): boolean {
  if (before === null || originOf(r) !== 'machine') return false
  const at = Date.parse(r.endedAt)
  return Number.isFinite(at) && at < before
}

export function filterByOrigin<T extends { origin?: SessionOrigin; cwd?: string; endedAt: string }>(list: readonly T[], filter: OriginFilter, purgedBefore: number | null): T[] {
  return list.filter((r) => matchesOrigin(originOf(r), filter) && !purgedMachine(r, purgedBefore))
}

export function countByOrigin(list: readonly { origin?: SessionOrigin; cwd?: string; endedAt: string }[], purgedBefore: number | null): Record<OriginFilter, number> {
  const out: Record<OriginFilter, number> = { all: 0, mine: 0, machine: 0 }
  for (const r of list) {
    if (purgedMachine(r, purgedBefore)) continue
    out.all++
    out[originOf(r)]++
  }
  return out
}
