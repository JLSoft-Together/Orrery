import { reactive } from 'vue'
import { ChatFeed, type FeedState } from '../lib/chatFeed'
import { closeReason, guestRelayUrl, parseGuestFragment, pathWithoutHash, timeLeftSeconds, type GuestLink, type GuestReason } from '../lib/guestLink'
import { acceptSnapshot, parseGuestHello, parseGuestSnapshot, type GuestSnapshot } from '../lib/guestModel'
import { loadNoise } from './noise'
import { RemoteSession } from './session'
import { DEFAULT_CONFIG, type JsonMap } from './types'
import { connectWebSocket, SocketClosed, type WireSocket } from './wire'

export type GuestPhase = 'connecting' | 'ready' | 'ended'

export interface GuestState {
  phase: GuestPhase
  reason: GuestReason | null
  name: string
  exp: number
  nowMs: number
  snapshot: GuestSnapshot | null
}

export const MAX_WATCHES = 2

export const guest = reactive<GuestState>({ phase: 'connecting', reason: null, name: '', exp: 0, nowMs: Date.now(), snapshot: null })

let session: RemoteSession | null = null
let timer: ReturnType<typeof setInterval> | null = null
let ticks = 0
let started = false
const feeds = new Map<string, ChatFeed>()

function end(reason: GuestReason): void {
  if (guest.phase === 'ended') return
  guest.phase = 'ended'
  guest.reason = reason
  guest.snapshot = null
  if (timer) clearInterval(timer)
  timer = null
  for (const feed of feeds.values()) feed.stop()
  feeds.clear()
  const current = session
  session = null
  current?.close(1000)
}

function expired(): boolean {
  return guest.exp > 0 && timeLeftSeconds(guest.exp, Date.now()) <= 0
}

function tick(): void {
  guest.nowMs = Date.now()
  if (guest.phase === 'ready' && expired()) {
    end('expired')
    return
  }
  ticks += 1
  if (ticks % (DEFAULT_CONFIG.keepaliveMs / 1000) === 0) session?.sendKeepalive()
}

function onEvent(event: JsonMap): void {
  if (event.t === 'ws.snapshot') {
    const next = parseGuestSnapshot(event)
    if (next && acceptSnapshot(guest.snapshot, next)) {
      guest.snapshot = next
      if (next.exp !== null && next.exp > 0) guest.exp = next.exp
    }
    return
  }
  if (event.t === 'device.revoked') {
    end(expired() ? 'expired' : 'ended')
    return
  }
  for (const feed of feeds.values()) feed.handle(event)
}

async function open(link: GuestLink): Promise<void> {
  const noise = await loadNoise()
  const socket: WireSocket = await connectWebSocket(guestRelayUrl(location.host, link.machine, link.ticket), DEFAULT_CONFIG.relayConnectTimeoutMs)
  const start = noise.sessionStart(link.privateKey, link.desktopKey, link.deviceId)
  let live: RemoteSession
  try {
    socket.sendBinary(start.msg1)
    const msg2 = await socket.next(DEFAULT_CONFIG.handshakeTimeoutMs)
    const noiseLink = start.finish(msg2)
    live = new RemoteSession({ socket, link: noiseLink, viaRelay: true, requestTimeoutMs: DEFAULT_CONFIG.requestTimeoutMs })
  } catch (error) {
    start.dispose()
    socket.close(4400)
    throw error
  } finally {
    link.privateKey.fill(0)
  }
  session = live
  live.onEvent = onEvent
  live.start()
  void live.closed.then((code) => {
    if (session === live) end(closeReason(code, guest.phase === 'ready', expired()))
  })
  const reply = await live.request('hello', { proto: DEFAULT_CONFIG.proto, app: 'orrery-guest', platform: 'web', caps: [] })
  const hello = parseGuestHello(reply)
  if (!hello) throw new SocketClosed(null)
  guest.name = hello.name
  if (hello.exp !== null && hello.exp > 0) guest.exp = hello.exp
  guest.phase = 'ready'
  if (!guest.snapshot) live.request('ws.get').catch(() => undefined)
}

export function startGuest(): void {
  if (started) return
  started = true
  const hash = location.hash
  history.replaceState(history.state, '', pathWithoutHash(location.pathname, location.search))
  const parsed = parseGuestFragment(hash, Math.floor(Date.now() / 1000))
  if (!parsed.ok) {
    end(parsed.error)
    return
  }
  const link = parsed.link
  guest.exp = link.exp
  guest.nowMs = Date.now()
  timer = setInterval(tick, 1000)
  open(link).catch((error: unknown) => {
    if (guest.phase === 'ended') return
    const code = error instanceof SocketClosed ? error.code : null
    end(closeReason(code, guest.phase === 'ready', expired()))
  })
}

export function watchPane(paneKey: string, onChange: (state: FeedState) => void): ChatFeed | null {
  const live = session
  if (!live || guest.phase !== 'ready') return null
  const existing = feeds.get(paneKey)
  if (existing) existing.stop()
  while (feeds.size >= MAX_WATCHES) {
    const oldest = feeds.keys().next().value as string
    feeds.get(oldest)?.stop()
    feeds.delete(oldest)
  }
  const feed = new ChatFeed(paneKey, { command: (type, fields) => live.request(type, fields), onChange })
  feeds.set(paneKey, feed)
  void feed.watch()
  return feed
}

export function unwatchPane(paneKey: string): void {
  feeds.get(paneKey)?.stop()
  feeds.delete(paneKey)
}
