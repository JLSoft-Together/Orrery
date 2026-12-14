import { describe, expect, it } from 'vitest'
import { renewDue, tokenLife } from '../remote/relayToken'
import { SocketClosed, WireTimeout, type WireConnector, type WireSocket } from '../remote/wire'
import type { Machine } from '../remote/types'
import { buildDiagnostics, classifyProbeClose, closeState, expiringMachines, redact, shortId, tokenMsg } from './statusModel'
import { checkMachine, checkRelay, checkToken, checkVersion, PROBE_GAP_MS, probeSocket, runChecks, type ProbeDeps, type ProbeMemo } from './statusProbe'
import { linkState } from '../remote/linkRules'

const DAY = 86_400
const NOW = 1_800_000_000_000

function sampleMachine(overrides: Partial<Machine> = {}): Machine {
  return { id: 'm1', name: 'Desk', mkey: new Uint8Array(32), pairedAt: 1, policy: 'auto', ...overrides }
}

describe('classifyProbeClose', () => {
  it('maps close codes to kinds', () => {
    expect(classifyProbeClose(4503)).toBe('desktopOff')
    expect(classifyProbeClose(4401)).toBe('tokenBad')
    expect(classifyProbeClose(4429)).toBe('rate')
    expect(classifyProbeClose(4426)).toBe('protoOld')
    expect(classifyProbeClose(4409)).toBe('replaced')
    expect(classifyProbeClose(4400)).toBe('handshake')
    expect(classifyProbeClose(1006)).toBe('refused')
    expect(classifyProbeClose(null)).toBe('refused')
  })

  it('treats a desktop that is off as a warning and a bad token as a failure', () => {
    expect(closeState('desktopOff')).toBe('warn')
    expect(closeState('tokenBad')).toBe('fail')
    expect(closeState('reachable')).toBe('ok')
  })
})

describe('tokenLife', () => {
  it('reports days, soon and expired', () => {
    const exp = NOW / 1000 + 12 * DAY + 3600
    expect(tokenLife(exp, 't', NOW)).toMatchObject({ state: 'ok', days: 12 })
    expect(tokenLife(NOW / 1000 + 2 * DAY, 't', NOW)).toMatchObject({ state: 'soon', days: 2 })
    expect(tokenLife(NOW / 1000 - 1, 't', NOW)).toEqual({ state: 'expired' })
    expect(tokenLife(undefined, 't', NOW)).toEqual({ state: 'none' })
    expect(tokenLife(NOW / 1000 + DAY, undefined, NOW)).toEqual({ state: 'none' })
  })

  it('picks the unit of the message', () => {
    expect(tokenMsg(tokenLife(NOW / 1000 + 12 * DAY + 5, 't', NOW))).toEqual({ key: 'conn.tokenDays', args: { n: 12 } })
    expect(tokenMsg(tokenLife(NOW / 1000 + 5 * 3600 + 5, 't', NOW))).toEqual({ key: 'conn.tokenHours', args: { n: 5 } })
    expect(tokenMsg(tokenLife(NOW / 1000 + 600, 't', NOW))).toEqual({ key: 'conn.tokenMinutes', args: { n: 10 } })
  })
})

describe('renewDue', () => {
  const soon = { relayUrl: 'https://r', relayToken: 't', relayTokenExp: NOW / 1000 + DAY }
  it('is due under 3 days and throttled between tries', () => {
    expect(renewDue(soon, NOW, null)).toBe(true)
    expect(renewDue(soon, NOW, NOW - 60_000)).toBe(false)
    expect(renewDue(soon, NOW, NOW - 11 * 60_000)).toBe(true)
    expect(renewDue({ ...soon, relayTokenExp: NOW / 1000 + 10 * DAY }, NOW, null)).toBe(false)
    expect(renewDue({ ...soon, relayTokenExp: NOW / 1000 - 5 }, NOW, null)).toBe(true)
    expect(renewDue({ ...soon, relayUrl: undefined }, NOW, null)).toBe(false)
  })
})

describe('expiringMachines', () => {
  it('lists offline machines whose token ends soon, not live ones', () => {
    const a = sampleMachine({ id: 'a', relayUrl: 'https://r', relayToken: 't', relayTokenExp: NOW / 1000 + DAY })
    const b = sampleMachine({ id: 'b', relayUrl: 'https://r', relayToken: 't', relayTokenExp: NOW / 1000 + DAY })
    const c = sampleMachine({ id: 'c', relayUrl: 'https://r', relayToken: 't', relayTokenExp: NOW / 1000 + 20 * DAY })
    const got = expiringMachines([a, b, c], (id) => (id === 'b' ? 'ready' : 'offline'), NOW)
    expect(got.map((m) => m.id)).toEqual(['a'])
  })
})

describe('diagnostics', () => {
  it('shortens ids and redacts secrets and long token-like runs', () => {
    expect(shortId('abcdefghijklmnop')).toBe('abcd..mnop')
    expect(shortId('short')).toBe('short')
    const token = 'A'.repeat(20) + 'bcd-_' + 'z'.repeat(30)
    const text = buildDiagnostics({
      at: NOW,
      web: 'abc',
      proto: 1,
      online: true,
      userAgent: 'UA',
      secrets: ['secret-value-1'],
      rows: [
        { state: 'fail', label: 'Machine abcd..mnop', detail: `closed with ${token} secret-value-1`, hint: 'Pair again' },
        { state: 'ok', label: 'Network' },
      ],
    })
    expect(text).not.toContain(token)
    expect(text).not.toContain('secret-value-1')
    expect(text).toContain('[FAIL] Machine abcd..mnop')
    expect(text).toContain('-> Pair again')
    expect(text).toContain('[OK] Network')
    expect(redact('x'.repeat(40))).toBe('***')
  })

  it('masks IP addresses but keeps browser versions and the time', () => {
    expect(redact('lan 192.168.1.23:4320 down')).toBe('lan 192.168.x.x:4320 down')
    expect(redact('relay http://203.0.113.9/health')).toBe('relay http://203.0.x.x/health')
    expect(redact('host fe80::1c2:3 and 2001:db8:0:1:2:3:4:5 and [::1]')).toBe('host [ipv6] and [ipv6] and [ipv6]')
    expect(redact('Chrome/120.0.6099.230 Safari/605.1.15')).toBe('Chrome/120.0.6099.230 Safari/605.1.15')
    expect(redact('time: 2027-01-15T08:00:00.000Z')).toBe('time: 2027-01-15T08:00:00.000Z')
  })
})

function socketThat(behaviour: 'quiet' | { closeWith: number | null }): WireSocket {
  return {
    next: (): Promise<Uint8Array> => (behaviour === 'quiet' ? Promise.reject(new WireTimeout('read')) : Promise.reject(new SocketClosed(behaviour.closeWith))),
    sendBinary: () => {},
    sendText: () => {},
    close: () => {},
    closeCode: null,
    lastActivity: 0,
  }
}

function deps(connector: WireConnector, extra: Partial<ProbeDeps> = {}): ProbeDeps {
  let t = NOW
  return {
    online: () => true,
    fetcher: (async () => new Response('ok', { status: 200 })) as typeof fetch,
    connector,
    nowMs: () => (t += 5),
    versionUrl: '/app/version.json',
    ownProto: 1,
    origin: 'https://relay.example',
    httpBudgetMs: 100,
    relayBudgetMs: 100,
    lanBudgetMs: 100,
    settleMs: 10,
    lanPort: 4320,
    ...extra,
  }
}

describe('probeSocket', () => {
  it('is reachable when the socket stays open', async () => {
    const result = await probeSocket(async () => socketThat('quiet'), 'wss://x', 100, 10, () => NOW)
    expect(result.kind).toBe('reachable')
  })

  it('reads the close code after open', async () => {
    expect((await probeSocket(async () => socketThat({ closeWith: 4503 }), 'wss://x', 100, 10, () => NOW)).kind).toBe('desktopOff')
    expect((await probeSocket(async () => socketThat({ closeWith: 4401 }), 'wss://x', 100, 10, () => NOW)).kind).toBe('tokenBad')
  })

  it('maps connect failures', async () => {
    expect((await probeSocket(async () => Promise.reject(new WireTimeout('connect')), 'wss://x', 100, 10, () => NOW)).kind).toBe('timeout')
    expect((await probeSocket(async () => Promise.reject(new SocketClosed(1006)), 'wss://x', 100, 10, () => NOW)).kind).toBe('unreachable')
    expect((await probeSocket(async () => Promise.reject(new SocketClosed(4503)), 'wss://x', 100, 10, () => NOW)).kind).toBe('desktopOff')
  })
})

describe('checks', () => {
  const m = sampleMachine({ id: 'm1', relayUrl: 'https://relay.example', relayToken: 'tok', relayTokenExp: NOW / 1000 + 12 * DAY })

  it('reports a desktop that is off with a hint', async () => {
    const row = await checkMachine(deps(async () => socketThat({ closeWith: 4503 })), { machine: m, link: linkState('offline') })
    expect(row.state).toBe('warn')
    expect(row.detail?.key).toBe('conn.probe.desktopOff')
    expect(row.hint?.key).toBe('conn.probeHint.desktopOff')
  })

  it('does not open a socket for a machine that is already connected', async () => {
    let opened = 0
    const row = await checkMachine(deps(async () => ((opened += 1), socketThat('quiet'))), { machine: m, link: linkState('ready', { route: 'relay' }) })
    expect(opened).toBe(0)
    expect(row.state).toBe('ok')
  })

  it('does not dial a machine with an expired token and no LAN', async () => {
    let opened = 0
    const old = { ...m, relayTokenExp: NOW / 1000 - 10 }
    const row = await checkMachine(deps(async () => ((opened += 1), socketThat('quiet'))), { machine: old, link: linkState('offline') })
    expect(opened).toBe(0)
    expect(row.state).toBe('fail')
    expect(row.detail?.key).toBe('conn.tokenExpired')
  })

  it('probes a machine at most once per minute and reuses the last result', async () => {
    let opened = 0
    let now = NOW
    const memo: ProbeMemo = new Map()
    const d = deps(async () => ((opened += 1), socketThat({ closeWith: 4503 })), { memo, nowMs: () => now })
    const first = await checkMachine(d, { machine: m, link: linkState('offline') })
    now += PROBE_GAP_MS - 1
    const again = await checkMachine(d, { machine: m, link: linkState('offline') })
    expect(opened).toBe(1)
    expect(again).toEqual(first)
    now += 1
    await checkMachine(d, { machine: m, link: linkState('offline') })
    expect(opened).toBe(2)
  })

  it('opens no socket once the page is left', async () => {
    let opened = 0
    const controller = new AbortController()
    controller.abort()
    const row = await checkMachine(deps(async () => ((opened += 1), socketThat('quiet')), { signal: controller.signal, memo: new Map() }), { machine: m, link: linkState('offline') })
    expect(opened).toBe(0)
    expect(row.state).toBe('skip')
  })

  it('gives up on a version file that never answers', async () => {
    const hang = ((_: string, init?: RequestInit) =>
      new Promise((_resolve, reject) => init?.signal?.addEventListener('abort', () => reject(new DOMException('aborted', 'AbortError'))))) as unknown as typeof fetch
    const row = await checkVersion(deps(async () => socketThat('quiet'), { fetcher: hang, httpBudgetMs: 20 }), { state: 'current', waiting: false })
    expect(row.state).toBe('fail')
  })

  it('checks the token life row', () => {
    expect(checkToken(deps(async () => socketThat('quiet')), { machine: m, link: linkState('ready') }).state).toBe('ok')
    const soon = { ...m, relayTokenExp: NOW / 1000 + DAY }
    expect(checkToken(deps(async () => socketThat('quiet')), { machine: soon, link: linkState('offline') })).toMatchObject({ state: 'warn', hint: { key: 'conn.hintTokenSoon' } })
  })

  it('fails the relay row when health is unreachable', async () => {
    const d = deps(async () => socketThat('quiet'), { fetcher: (async () => Promise.reject(new TypeError('x'))) as typeof fetch })
    expect((await checkRelay(d, 'https://relay.example')).state).toBe('fail')
  })

  it('runs every row once and only for paired machines', async () => {
    const seen: string[] = []
    await runChecks(
      deps(async () => socketThat('quiet'), { fetcher: (async (url: string) => (String(url).endsWith('version.json') ? new Response(JSON.stringify({ web: 'abcdef123', proto: 1, minProto: 1 })) : new Response('ok'))) as typeof fetch }),
      [{ machine: m, link: linkState('offline') }],
      { state: 'current', waiting: false },
      (row) => seen.push(row.id),
    )
    expect(seen.sort()).toEqual(['machine:m1', 'net', 'relay:https://relay.example', 'token:m1', 'version'].sort())
  })
})
