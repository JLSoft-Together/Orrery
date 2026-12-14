import type { JsonMap } from '../remote/types'

export const ACCESS_MINE_MAX = 20

export type AccessResult = 'ok' | 'fail' | 'blocked' | 'denied' | 'closed'

export interface AccessRow {
  at: number
  ip: string
  via: 'lan' | 'relay'
  country: string | null
  result: AccessResult
  why: string
  n: number
}

const RESULTS: readonly AccessResult[] = ['ok', 'fail', 'blocked', 'denied', 'closed']
const MASKED = /^[0-9a-f.:x?]{1,24}$/i

function row(raw: unknown): AccessRow | null {
  if (typeof raw !== 'object' || raw === null) return null
  const r = raw as JsonMap
  if (typeof r.at !== 'number' || typeof r.ip !== 'string' || !MASKED.test(r.ip)) return null
  if (r.via !== 'lan' && r.via !== 'relay') return null
  if (!RESULTS.includes(r.result as AccessResult)) return null
  const country = typeof r.country === 'string' && /^[A-Z0-9]{2}$/.test(r.country) ? r.country : null
  const n = typeof r.n === 'number' && r.n >= 1 ? Math.floor(r.n) : 1
  return { at: r.at, ip: r.ip, via: r.via, country, result: r.result as AccessResult, why: typeof r.why === 'string' ? r.why : '', n }
}

export function accessRows(reply: JsonMap | null | undefined): AccessRow[] {
  const list = Array.isArray(reply?.rows) ? reply.rows : []
  return list.map(row).filter((r): r is AccessRow => r !== null).slice(0, ACCESS_MINE_MAX)
}
