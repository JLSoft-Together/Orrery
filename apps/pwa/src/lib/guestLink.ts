export const GUEST_PROTO_VERSION = 1
export const GUEST_KEY_BYTES = 32
export const GUEST_TICKET_LENGTH = 22
export const GUEST_ID_PREFIX = 'guest-'
export const GUEST_ID_MAX = 64
export const GUEST_MACHINE_MAX = 128

export interface GuestLink {
  machine: string
  desktopKey: Uint8Array
  deviceId: string
  privateKey: Uint8Array
  ticket: string
  exp: number
}

export type GuestLinkError = 'invalid' | 'expired'

export type GuestLinkResult = { ok: true; link: GuestLink } | { ok: false; error: GuestLinkError }

export type GuestReason = 'invalid' | 'expired' | 'ended' | 'offline' | 'rate' | 'lost'

const BASE64URL = /^[A-Za-z0-9_-]*$/
const TICKET = /^[A-Za-z0-9_-]{22}$/
const DEVICE_ID = /^[A-Za-z0-9_-]+$/

export function decodeBase64Url(text: string): Uint8Array | null {
  if (!BASE64URL.test(text) || text.length % 4 === 1) return null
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

function key32(value: unknown): Uint8Array | null {
  if (typeof value !== 'string' || value.length !== 43) return null
  const bytes = decodeBase64Url(value)
  return bytes && bytes.length === GUEST_KEY_BYTES ? bytes : null
}

export function parseGuestFragment(hash: string, nowSeconds: number): GuestLinkResult {
  const fail = (error: GuestLinkError): GuestLinkResult => ({ ok: false, error })
  const code = hash.startsWith('#') ? hash.slice(1) : hash
  if (!code || code.length > 2048) return fail('invalid')
  const bytes = decodeBase64Url(code)
  if (!bytes) return fail('invalid')
  let json: unknown
  try {
    json = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes))
  } catch {
    return fail('invalid')
  }
  if (!json || typeof json !== 'object' || Array.isArray(json)) return fail('invalid')
  const o = json as Record<string, unknown>
  if (o.v !== GUEST_PROTO_VERSION) return fail('invalid')
  const machine = o.m
  const deviceId = o.d
  const ticket = o.t
  const exp = o.e
  if (typeof machine !== 'string' || machine.length === 0 || machine.length > GUEST_MACHINE_MAX) return fail('invalid')
  if (typeof deviceId !== 'string' || !deviceId.startsWith(GUEST_ID_PREFIX) || deviceId.length > GUEST_ID_MAX || !DEVICE_ID.test(deviceId)) return fail('invalid')
  if (typeof ticket !== 'string' || !TICKET.test(ticket)) return fail('invalid')
  if (typeof exp !== 'number' || !Number.isSafeInteger(exp) || exp <= 0) return fail('invalid')
  const desktopKey = key32(o.k)
  const privateKey = key32(o.s)
  if (!desktopKey || !privateKey) return fail('invalid')
  if (exp <= nowSeconds) return fail('expired')
  return { ok: true, link: { machine, desktopKey, deviceId, privateKey, ticket, exp } }
}

export function guestRelayUrl(host: string, machine: string, ticket: string, secure = true): string {
  return `${secure ? 'wss' : 'ws'}://${host}/p/${encodeURIComponent(machine)}?gt=${ticket}`
}

export function pathWithoutHash(pathname: string, search: string): string {
  return `${pathname}${search}`
}

export function timeLeftSeconds(exp: number, nowMs: number): number {
  return Math.max(0, exp - Math.floor(nowMs / 1000))
}

export function formatTimeLeft(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds))
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const sec = s % 60
  const two = (n: number): string => String(n).padStart(2, '0')
  return h > 0 ? `${h}:${two(m)}:${two(sec)}` : `${m}:${two(sec)}`
}

export function closeReason(code: number | null, opened: boolean, expired: boolean): GuestReason {
  if (expired) return 'expired'
  switch (code) {
    case 4401:
      return opened ? 'ended' : 'invalid'
    case 4503:
      return 'offline'
    case 4429:
      return 'rate'
    default:
      return 'lost'
  }
}
