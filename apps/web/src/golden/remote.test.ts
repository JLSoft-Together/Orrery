import { describe, expect, it } from 'vitest'
import { isQrInstall } from '../features/remote/lib/connectFlow'
import { isUnknownCheck, parseCheck, summarizeCheck, unknownCheck } from '../features/remote/lib/connectCheck'
import { looksLikeRule, notMeOp, splitRules } from '../features/remote/lib/remoteGuard'
import { hasPushPhone, parseSendPane } from '../features/remote/lib/remotePush'
import { formatSize, installUrl, isHttpsUrl, parseSaved, parseState, parseTicket, relayAppUrl, ticketLeftMs } from '../features/remote/lib/remoteInstall'
import type { AdbDevice } from '@ccm/shared'
import { abiHint, bestUsbTarget, checkDevice, mapInstallError, usbTargets } from '../features/remote/lib/connectUsb'

describe('golden remote flow extras', () => {
  it('knows the qr install states', () => {
    expect(isQrInstall('qrInstall')).toBe(true)
    expect(isQrInstall('qrInstalled')).toBe(true)
    expect(isQrInstall('qrExpired')).toBe(true)
    expect(isQrInstall('install')).toBe(false)
    expect(isQrInstall('idle')).toBe(false)
  })
})

describe('golden remote check extras', () => {
  it('recognises the unknown check summary only when every line is muted and failed', () => {
    expect(isUnknownCheck(unknownCheck())).toBe(true)
    expect(isUnknownCheck(summarizeCheck({ lan: { ok: true }, relay: { state: 'online' }, push: { ok: true } }))).toBe(false)
    expect(isUnknownCheck({ lines: [], warn: false })).toBe(true)
  })

  it('parses odd replies', () => {
    expect(parseCheck({ lan: { ok: 'yes', ms: 2.5 }, relay: { state: 'connecting', ms: 'x' }, push: { ok: false, error: 3 } })).toEqual({
      lan: { ok: false, ms: 3 },
      relay: { state: 'connecting', ms: undefined },
      push: { ok: false, error: undefined },
    })
    expect(parseCheck([])).toBeNull()
    expect(parseCheck({ lan: [], relay: [], push: [] })?.relay.state).toBe('error')
    expect(parseCheck({ lan: { ok: true, ms: 1e21 }, relay: { state: 'off' }, push: { ok: true } })?.lan.ms).toBe(1e21)
  })
})

describe('golden remote guard', () => {
  it('accepts ipv4 and ipv6 rules with a sane prefix', () => {
    expect(looksLikeRule('10.0.0.1')).toBe(true)
    expect(looksLikeRule(' 10.0.0.0/8 ')).toBe(true)
    expect(looksLikeRule('10.0.0.0/7')).toBe(false)
    expect(looksLikeRule('10.0.0.0/33')).toBe(false)
    expect(looksLikeRule('10.0.0/24')).toBe(false)
    expect(looksLikeRule('1.2.3.4.5')).toBe(false)
    expect(looksLikeRule('999.1.1.1')).toBe(true)
    expect(looksLikeRule('fe80::1')).toBe(true)
    expect(looksLikeRule('2001:db8::/32')).toBe(true)
    expect(looksLikeRule('2001:db8::/15')).toBe(false)
    expect(looksLikeRule('2001:db8::/129')).toBe(false)
    expect(looksLikeRule('::')).toBe(true)
    expect(looksLikeRule('a')).toBe(false)
    expect(looksLikeRule('')).toBe(false)
    expect(looksLikeRule('abc')).toBe(false)
    expect(looksLikeRule('1.2.3.4/')).toBe(false)
    expect(looksLikeRule('1.2.3.4/8/8')).toBe(false)
    expect(looksLikeRule('g::1')).toBe(false)
    expect(looksLikeRule(`${'a:'.repeat(23)}a`)).toBe(false)
  })

  it('builds the not-me op from a device and a public ip', () => {
    expect(notMeOp({ dev: 'Pixel', ip: '8.8.8.8' })).toEqual({ op: 'not-me', device: 'Pixel', ip: '8.8.8.8' })
    expect(notMeOp({ dev: '', ip: '8.8.8.8' })).toEqual({ op: 'not-me', ip: '8.8.8.8' })
    expect(notMeOp({ dev: 'Pixel', ip: '127.0.0.1' })).toEqual({ op: 'not-me', device: 'Pixel' })
    expect(notMeOp({ dev: undefined, ip: '::1' })).toBeNull()
    expect(notMeOp({ dev: undefined, ip: '0.0.0.0' })).toBeNull()
    expect(notMeOp({ dev: undefined, ip: '10.0.0.0/8' })).toBeNull()
    expect(notMeOp({ dev: undefined, ip: 'junk' })).toBeNull()
    expect(notMeOp({ dev: undefined, ip: '2001:db8::5' })).toEqual({ op: 'not-me', ip: '2001:db8::5' })
  })

  it('splits rule text on spaces, commas and semicolons and drops duplicates', () => {
    expect(splitRules('1.1.1.1, 2.2.2.2;3.3.3.3\n1.1.1.1  ')).toEqual(['1.1.1.1', '2.2.2.2', '3.3.3.3'])
    expect(splitRules('')).toEqual([])
    expect(splitRules(' ,; ')).toEqual([])
    expect(splitRules('a\u00a0b\u2003c')).toEqual(['a', 'b', 'c'])
  })
})

describe('golden remote push', () => {
  it('parses the desktop reply for send pane', () => {
    expect(parseSendPane({ ok: true, sent: 3 })).toEqual({ ok: true, sent: 3 })
    expect(parseSendPane({ ok: true, sent: 'x' })).toEqual({ ok: true, sent: 0 })
    expect(parseSendPane({ ok: true, sent: Number.NaN })).toEqual({ ok: true, sent: 0 })
    expect(parseSendPane({ ok: false, error: 'limit' })).toEqual({ ok: false, error: 'limit' })
    expect(parseSendPane({ ok: false, error: 'notFound' })).toEqual({ ok: false, error: 'notFound' })
    expect(parseSendPane({ ok: false })).toEqual({ ok: false, error: 'unavailable' })
    expect(parseSendPane(undefined)).toEqual({ ok: false, error: 'unavailable' })
    expect(parseSendPane({ ok: 'true', error: 'off' })).toEqual({ ok: false, error: 'off' })
  })

  it('finds a phone that can get a push', () => {
    expect(hasPushPhone(undefined)).toBe(false)
    expect(hasPushPhone([{ push: 'fcm' }, { push: 'none', pushOn: true }])).toBe(true)
    expect(hasPushPhone([{ push: 'web', pushOn: true, revoking: false }])).toBe(true)
    expect(hasPushPhone([{ push: 'web', pushOn: false }])).toBe(false)
    expect(hasPushPhone([{ push: 'fcm', revoking: true }])).toBe(false)
    expect(hasPushPhone([{ pushOn: true }])).toBe(false)
  })
})

describe('golden remote install', () => {
  it('checks https urls like the url parser does', () => {
    expect(isHttpsUrl('https://a.b')).toBe(true)
    expect(isHttpsUrl('HTTPS://A.B/x?y=1#z')).toBe(true)
    expect(isHttpsUrl('https://a.b:8080/x')).toBe(true)
    expect(isHttpsUrl('https://a.b:/x')).toBe(true)
    expect(isHttpsUrl('https://a.b:99999/x')).toBe(false)
    expect(isHttpsUrl('https://a.b:80x/x')).toBe(false)
    expect(isHttpsUrl('https://[::1]/x')).toBe(true)
    expect(isHttpsUrl('https://[::1')).toBe(false)
    expect(isHttpsUrl('https://[2001:db8::7]:443/')).toBe(true)
    expect(isHttpsUrl('https://[1:2:3:4:5:6:7:8:9]/')).toBe(false)
    expect(isHttpsUrl('https://1.2.3.4/')).toBe(true)
    expect(isHttpsUrl('https://1.2.3.256/')).toBe(false)
    expect(isHttpsUrl('https://1.2.3/')).toBe(true)
    expect(isHttpsUrl('https://@a.b/')).toBe(true)
    expect(isHttpsUrl('https://user@a.b/')).toBe(false)
    expect(isHttpsUrl('https:///a.b')).toBe(true)
    expect(isHttpsUrl('https://')).toBe(false)
    expect(isHttpsUrl('https://:80/')).toBe(false)
    expect(isHttpsUrl('https://a_b.com/')).toBe(true)
    expect(isHttpsUrl('https://a%20b.com/')).toBe(false)
    expect(isHttpsUrl('https://a<b.com/')).toBe(false)
    expect(isHttpsUrl('https://a.b/ x')).toBe(false)
    expect(isHttpsUrl('ftp://a.b')).toBe(false)
    expect(isHttpsUrl('')).toBe(false)
  })

  it('builds the relay app link', () => {
    expect(relayAppUrl('  https://r.example.com///  ')).toBe('https://r.example.com/app/')
    expect(relayAppUrl(null)).toBe('')
    expect(relayAppUrl('https://r.example.com/sub')).toBe('https://r.example.com/sub/app/')
  })

  it('formats sizes at the unit edges', () => {
    expect(formatSize(0)).toBe('0 B')
    expect(formatSize(1023)).toBe('1023 B')
    expect(formatSize(1024)).toBe('1 KB')
    expect(formatSize(1536)).toBe('2 KB')
    expect(formatSize(1535)).toBe('1 KB')
    expect(formatSize(1048575)).toBe('1024 KB')
    expect(formatSize(1048576)).toBe('1.0 MB')
    expect(formatSize(1310720)).toBe('1.3 MB')
    expect(formatSize(1363148)).toBe('1.3 MB')
    expect(formatSize(1415577)).toBe('1.3 MB')
    expect(formatSize(1468006)).toBe('1.4 MB')
    expect(formatSize(104857600)).toBe('100.0 MB')
  })

  it('parses replies with odd shapes', () => {
    expect(parseState({ ok: true, apk: { path: 'p', name: 'n', size: -1 }, version: 'v'.repeat(40) })).toMatchObject({ ok: true })
    expect(parseState({ ok: true, apk: { path: 'p' }, suggested: { path: 'a', name: 'b' }, source: 'dev', url: 3 })).toMatchObject({ ok: true })
    expect(parseState({ ok: 1 })).toEqual({ ok: false, error: 'invalid' })
    expect(parseState([])).toEqual({ ok: false, error: 'invalid' })
    expect(parseSaved({ ok: true, path: '' })).toEqual({ ok: false, error: 'invalid' })
    expect(parseSaved({ ok: false, error: 'unavailable' })).toEqual({ ok: false, error: 'unavailable' })
    expect(parseTicket({ ok: true, path: '/install/x/orrery.apk', exp: 1.5, port: 65535, addresses: ['1.2.3.4', '1.2.3', 7] })).toMatchObject({ ok: true })
    expect(parseTicket({ ok: true, path: '/install/x/orrery.apk', exp: 1, port: 65536, addresses: ['1.2.3.4'] })).toEqual({ ok: false, error: 'invalid' })
    expect(parseTicket({ ok: true, path: '/install/x/orrery.apk', exp: 0, port: 1, addresses: ['1.2.3.4'] })).toEqual({ ok: false, error: 'invalid' })
    expect(parseTicket({ ok: true, path: `/install/${'a'.repeat(65)}/orrery.apk`, exp: 1, port: 1, addresses: ['1.2.3.4'] })).toEqual({ ok: false, error: 'invalid' })
    expect(parseTicket({ ok: true, path: '/install//orrery.apk', exp: 1, port: 1, addresses: ['1.2.3.4'] })).toEqual({ ok: false, error: 'invalid' })
    expect(installUrl('10.0.0.2', 80, '/a')).toBe('http://10.0.0.2:80/a')
    expect(ticketLeftMs(1.5, 0)).toBe(1500)
  })
})

describe('golden remote usb extras', () => {
  const adb = (over: Partial<AdbDevice> = {}): AdbDevice => ({ id: 'S', state: 'ready', transport: 'usb', model: null, product: null, device: null, transportId: null, alias: null, name: 'n', online: true, lastSeen: null, ...over })
  it('guesses the abi from the product and device names', () => {
    expect(abiHint(adb({ product: 'Pixel_AARCH64' }))).toBe('arm')
    expect(abiHint(adb({ product: 'sdk_i686' }))).toBe('x86')
    expect(abiHint(adb({ device: 'Intel_box' }))).toBe('x86')
    expect(abiHint(adb({ transport: 'emulator' }))).toBe('unknown')
    expect(abiHint(adb({ transport: 'wifi', product: 'whatever' }))).toBe('arm')
    expect(abiHint(adb({ product: 'x86_arm' }))).toBe('x86')
  })

  it('checks every state before the abi', () => {
    expect(checkDevice(adb({ state: 'unauthorized', online: false }))).toEqual({ ok: false, reason: 'unauthorized' })
    expect(checkDevice(adb({ state: 'recovery' }))).toEqual({ ok: false, reason: 'offline' })
    expect(checkDevice(adb({ transport: 'wifi' }))).toEqual({ ok: true })
  })

  it('keeps the input order inside a group and shows unauthorized devices', () => {
    const list = [adb({ id: 'a', transport: 'wifi' }), adb({ id: 'b', transport: 'wifi' }), adb({ id: 'c', state: 'unauthorized' }), adb({ id: 'd', online: false, state: 'unauthorized' }), adb({ id: 'e', online: false })]
    expect(usbTargets(list).map((t) => [t.device.id, t.check])).toEqual([
      ['a', { ok: true }],
      ['b', { ok: true }],
      ['c', { ok: false, reason: 'unauthorized' }],
      ['d', { ok: false, reason: 'unauthorized' }],
    ])
    expect(bestUsbTarget(list)?.device.id).toBe('a')
    expect(bestUsbTarget([])).toBeNull()
  })

  it('maps the remaining install error codes', () => {
    for (const e of ['downgrade', 'abi', 'offline', 'unauthorized', 'timeout', 'no-devices', 'adb-missing', '', 'Restricted']) expect(mapInstallError(e)).toBe(mapInstallError(e))
    expect(mapInstallError('no-devices')).toBe('offline')
    expect(mapInstallError('adb-missing')).toBe('offline')
    expect(mapInstallError('Restricted')).toBe('other')
  })
})
