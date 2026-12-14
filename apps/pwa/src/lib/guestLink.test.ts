import { describe, expect, it } from 'vitest'
import { closeReason, decodeBase64Url, formatTimeLeft, guestRelayUrl, parseGuestFragment, pathWithoutHash, timeLeftSeconds } from './guestLink'

const b64 = (bytes: Uint8Array): string => btoa(String.fromCharCode(...bytes)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
const key = (fill: number): string => b64(new Uint8Array(32).fill(fill))
const NOW = 1_800_000_000

function code(over: Record<string, unknown> = {}): string {
  const body = { v: 1, m: 'machine-1', k: key(1), d: 'guest-abc123', s: key(2), t: 'AbCdEfGhIjKlMnOpQrStUv', e: NOW + 600, ...over }
  return `#${b64(new TextEncoder().encode(JSON.stringify(body)))}`
}

describe('decodeBase64Url', () => {
  it('decodes unpadded base64url', () => {
    expect(Array.from(decodeBase64Url('-_8') ?? [])).toEqual([251, 255])
  })
  it('rejects padding, standard alphabet and bad length', () => {
    expect(decodeBase64Url('AA==')).toBeNull()
    expect(decodeBase64Url('a+b/')).toBeNull()
    expect(decodeBase64Url('A')).toBeNull()
  })
})

describe('parseGuestFragment', () => {
  it('accepts a valid code', () => {
    const r = parseGuestFragment(code(), NOW)
    expect(r.ok).toBe(true)
    if (!r.ok) return
    expect(r.link.machine).toBe('machine-1')
    expect(r.link.deviceId).toBe('guest-abc123')
    expect(r.link.exp).toBe(NOW + 600)
    expect(r.link.desktopKey).toHaveLength(32)
    expect(r.link.privateKey[0]).toBe(2)
  })
  it('accepts a code without the leading hash', () => {
    expect(parseGuestFragment(code().slice(1), NOW).ok).toBe(true)
  })
  it('handles utf-8 machine ids', () => {
    const r = parseGuestFragment(code({ m: 'máy-1' }), NOW)
    expect(r.ok && r.link.machine).toBe('máy-1')
  })
  it.each([
    ['empty', ''],
    ['not base64', '#!!!'],
    ['not json', `#${b64(new TextEncoder().encode('nope'))}`],
    ['array', `#${b64(new TextEncoder().encode('[]'))}`],
    ['version', code({ v: 2 })],
    ['machine empty', code({ m: '' })],
    ['machine type', code({ m: 5 })],
    ['id prefix', code({ d: 'dev-abc' })],
    ['id chars', code({ d: 'guest-a b' })],
    ['short ticket', code({ t: 'abc' })],
    ['ticket chars', code({ t: 'AbCdEfGhIjKlMnOpQrSt+v' })],
    ['short key', code({ k: b64(new Uint8Array(31)) })],
    ['short secret', code({ s: b64(new Uint8Array(16)) })],
    ['exp type', code({ e: '5' })],
    ['exp negative', code({ e: -1 })],
  ])('rejects %s', (_name, hash) => {
    const r = parseGuestFragment(hash, NOW)
    expect(r).toEqual({ ok: false, error: 'invalid' })
  })
  it('reports expired', () => {
    expect(parseGuestFragment(code({ e: NOW }), NOW)).toEqual({ ok: false, error: 'expired' })
    expect(parseGuestFragment(code({ e: NOW - 5 }), NOW)).toEqual({ ok: false, error: 'expired' })
  })
  it('rejects oversized input', () => {
    expect(parseGuestFragment(`#${'A'.repeat(3000)}`, NOW).ok).toBe(false)
  })
})

describe('urls', () => {
  it('builds the relay url', () => {
    expect(guestRelayUrl('relay.example.com', 'm 1', 'TICKET')).toBe('wss://relay.example.com/p/m%201?gt=TICKET')
    expect(guestRelayUrl('localhost:8787', 'm', 'T', false)).toBe('ws://localhost:8787/p/m?gt=T')
  })
  it('drops the hash from the path', () => {
    expect(pathWithoutHash('/app/g', '')).toBe('/app/g')
    expect(pathWithoutHash('/app/g', '?x=1')).toBe('/app/g?x=1')
  })
})

describe('time left', () => {
  it('counts down and clamps at zero', () => {
    expect(timeLeftSeconds(NOW + 90, NOW * 1000)).toBe(90)
    expect(timeLeftSeconds(NOW, (NOW + 10) * 1000)).toBe(0)
  })
  it('formats', () => {
    expect(formatTimeLeft(0)).toBe('0:00')
    expect(formatTimeLeft(65)).toBe('1:05')
    expect(formatTimeLeft(3600)).toBe('1:00:00')
    expect(formatTimeLeft(3725)).toBe('1:02:05')
    expect(formatTimeLeft(-4)).toBe('0:00')
  })
})

describe('closeReason', () => {
  it('maps close codes', () => {
    expect(closeReason(4401, false, false)).toBe('invalid')
    expect(closeReason(4401, true, false)).toBe('ended')
    expect(closeReason(4401, true, true)).toBe('expired')
    expect(closeReason(4503, false, false)).toBe('offline')
    expect(closeReason(4429, false, false)).toBe('rate')
    expect(closeReason(1006, true, false)).toBe('lost')
    expect(closeReason(null, false, false)).toBe('lost')
  })
})
