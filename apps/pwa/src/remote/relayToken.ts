export interface RelayToken {
  token: string
  exp: number
}

function decodeBase64Url(text: string): Uint8Array | null {
  try {
    const padded = text.replace(/-/g, '+').replace(/_/g, '/').padEnd(Math.ceil(text.length / 4) * 4, '=')
    const raw = atob(padded)
    const out = new Uint8Array(raw.length)
    for (let i = 0; i < raw.length; i++) out[i] = raw.charCodeAt(i)
    return out
  } catch {
    return null
  }
}

export function parseRelayToken(token: string): RelayToken | null {
  const bytes = decodeBase64Url(token)
  if (!bytes || bytes.length < 41) return null
  const view = new DataView(bytes.buffer, bytes.byteOffset + bytes.length - 40, 8)
  const exp = Number(view.getBigUint64(0))
  return Number.isSafeInteger(exp) ? { token, exp } : null
}

function wsBase(relay: string): string {
  let base = relay.trim()
  if (base.startsWith('https://')) base = `wss://${base.slice(8)}`
  else if (base.startsWith('http://')) base = `ws://${base.slice(7)}`
  return base.replace(/\/+$/, '')
}

export function relayPhoneUrl(relay: string, machineId: string, token: string): string {
  return `${wsBase(relay)}/p/${encodeURIComponent(machineId)}?t=${encodeURIComponent(token)}`
}

export function relayPairUrl(relay: string, machineId: string, ticket: string): string {
  return `${wsBase(relay)}/p/${encodeURIComponent(machineId)}?pt=${encodeURIComponent(ticket)}`
}

export function lanUrl(host: string, port: number): string {
  const bracketed = host.includes(':') && !host.startsWith('[') ? `[${host}]` : host
  return `wss://${bracketed}:${port}/remote`
}

export const TOKEN_SOON_DAYS = 3
export const RENEW_RETRY_MS = 10 * 60_000

const DAY = 86_400
const HOUR = 3600
const MINUTE = 60

export type TokenLife = { state: 'none' } | { state: 'expired' } | { state: 'soon' | 'ok'; days: number; hours: number; minutes: number }

export function tokenLife(exp: number | undefined, token: string | undefined, nowMs: number): TokenLife {
  if (!token || exp === undefined) return { state: 'none' }
  const left = exp - Math.floor(nowMs / 1000)
  if (left <= 0) return { state: 'expired' }
  const days = Math.floor(left / DAY)
  const hours = Math.floor((left % DAY) / HOUR)
  const minutes = Math.floor((left % HOUR) / MINUTE)
  return { state: left < TOKEN_SOON_DAYS * DAY ? 'soon' : 'ok', days, hours, minutes }
}

export function renewDue(machine: { relayToken?: string; relayTokenExp?: number; relayUrl?: string }, nowMs: number, lastTryMs: number | null): boolean {
  if (!machine.relayUrl) return false
  if (lastTryMs !== null && nowMs - lastTryMs < RENEW_RETRY_MS) return false
  const life = tokenLife(machine.relayTokenExp, machine.relayToken, nowMs)
  return life.state === 'soon' || life.state === 'expired'
}

