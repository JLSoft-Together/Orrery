export const EXPIRY_WINDOW_MS = 24 * 3_600_000

export type ExpiryUnit = 'm' | 'h'

export interface LoginExpiry {
  unit: ExpiryUnit
  value: number
}

export function parseExpiresAt(raw: unknown): number | null {
  if (typeof raw === 'number') return Number.isFinite(raw) && raw > 0 ? raw : null
  if (typeof raw !== 'string') return null
  const s = raw.trim()
  if (!s) return null
  const n = /^\d+$/.test(s) ? Number(s) : Date.parse(s)
  return Number.isFinite(n) && n > 0 ? n : null
}

export function loginExpiry(expiresAt: number | null | undefined, now = Date.now()): LoginExpiry | null {
  if (expiresAt === null || expiresAt === undefined || !Number.isFinite(expiresAt)) return null
  const left = expiresAt - now
  if (left <= 0 || left >= EXPIRY_WINDOW_MS) return null
  if (left < 3_600_000) return { unit: 'm', value: Math.max(1, Math.ceil(left / 60_000)) }
  return { unit: 'h', value: Math.floor(left / 3_600_000) }
}
