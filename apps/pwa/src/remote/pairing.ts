import { fromHex } from './bytes'
import type { ConnectionDeps } from './connection'
import type { QrView } from './noise'
import { lanUrl, parseRelayToken, relayPairUrl, relayPhoneUrl } from './relayToken'
import type { Machine } from './types'
import { CloseCode, FrameKind } from './types'
import { SocketClosed, WireTimeout, type WireSocket } from './wire'

export interface PairInput {
  qr: string
  token?: string
  deviceName: string
  onRoute?: (route: 'lan' | 'relay') => void
}

export interface PairFlow {
  pair(input: PairInput): Promise<Machine>
}

export class PairError extends Error {
  readonly code: string
  constructor(code: string) {
    super(code)
    this.code = code
  }
}

interface Candidate {
  url: string
  route: 'lan' | 'relay'
  budgetMs: number
  host?: string
  port?: number
}

interface OpenedPair {
  socket: WireSocket
  candidate: Candidate
}

export const PAIR_TRIES = 3

const FINAL_CLOSE: ReadonlySet<number> = new Set([CloseCode.revoked, CloseCode.protoTooOld, CloseCode.rate])

export function lanEndpoints(view: QrView, defaultPort: number): Array<{ host: string; port: number }> {
  if (view.lan?.length) return view.lan
  return view.host ? [{ host: view.host, port: view.port ?? defaultPort }] : []
}

export function pairCandidates(view: QrView, input: Pick<PairInput, 'token'>, lanBudgetMs: number, relayBudgetMs: number, defaultPort: number): Candidate[] {
  const lan = view.tls === true ? lanEndpoints(view, defaultPort) : []
  const out: Candidate[] = lan.map((a) => ({ url: lanUrl(a.host, a.port), route: 'lan' as const, budgetMs: lanBudgetMs, host: a.host, port: a.port }))
  if (view.relay && view.pt) out.push({ url: relayPairUrl(view.relay, view.machine, view.pt), route: 'relay', budgetMs: relayBudgetMs })
  else if (view.relay && input.token) out.push({ url: relayPhoneUrl(view.relay, view.machine, input.token), route: 'relay', budgetMs: relayBudgetMs })
  return out
}

export function retryablePairError(error: unknown): boolean {
  if (error instanceof PairError) return error.code === 'noRoute'
  if (error instanceof WireTimeout) return true
  if (error instanceof SocketClosed) return error.code === null || !FINAL_CLOSE.has(error.code)
  return false
}

async function raceLan(deps: ConnectionDeps, lan: Candidate[]): Promise<OpenedPair | null> {
  if (lan.length === 0) return null
  return new Promise<OpenedPair | null>((resolve) => {
    let left = lan.length
    let won = false
    for (const candidate of lan) {
      deps.connector(candidate.url, candidate.budgetMs).then(
        (socket) => {
          if (won) {
            socket.close()
            return
          }
          won = true
          resolve({ socket, candidate })
        },
        () => {
          left -= 1
          if (left === 0 && !won) resolve(null)
        },
      )
    }
  })
}

async function openFirst(deps: ConnectionDeps, candidates: Candidate[], onRoute?: (route: 'lan' | 'relay') => void): Promise<OpenedPair> {
  const lan = candidates.filter((c) => c.route === 'lan')
  if (lan.length > 0) {
    onRoute?.('lan')
    const opened = await raceLan(deps, lan)
    if (opened) return opened
  }
  for (const candidate of candidates.filter((c) => c.route === 'relay')) {
    onRoute?.('relay')
    try {
      return { socket: await deps.connector(candidate.url, candidate.budgetMs), candidate }
    } catch {
      continue
    }
  }
  throw new PairError('noRoute')
}

async function attemptPair(deps: ConnectionDeps, input: PairInput, view: QrView, candidates: Candidate[], privateKey: Uint8Array, deviceId: string): Promise<Machine> {
  const { noise, config } = deps
  const { socket, candidate } = await openFirst(deps, candidates, input.onRoute)
  const pairing = noise.pairFromQr(privateKey, input.qr, deviceId, input.deviceName, Math.floor(deps.now() / 1000), config.platform)
  try {
    socket.sendBinary(pairing.msg1)
    const msg2 = await socket.next(config.pairTimeoutMs)
    socket.sendBinary(pairing.finish(msg2))
    const link = pairing.intoLink()
    try {
      const deadline = deps.now() + config.pairTimeoutMs
      for (;;) {
        const message = link.open(await socket.next(Math.max(1, deadline - deps.now())))
        if (!message || message.kind !== FrameKind.json) continue
        const reply = JSON.parse(message.text()) as Record<string, unknown>
        if (reply.t === 'pair.denied') throw new PairError('denied')
        if (reply.t !== 'pair.ok') continue
        const relayUrl = typeof reply.relay === 'string' ? reply.relay : (view.relay ?? undefined)
        const parsed = typeof reply.relayToken === 'string' ? parseRelayToken(reply.relayToken) : null
        const lan = candidate.host ? { host: candidate.host, port: candidate.port } : lanEndpoints(view, config.lanPort)[0]
        return {
          id: view.machine,
          name: typeof reply.name === 'string' && reply.name ? reply.name : view.name,
          mkey: fromHex(view.mkey),
          pairedAt: deps.now(),
          lastHost: lan?.host,
          lastPort: lan?.port,
          lanTls: view.tls === true,
          relayUrl,
          relayToken: parsed?.token,
          relayTokenExp: parsed?.exp,
          policy: 'auto',
        }
      }
    } finally {
      link.dispose()
    }
  } finally {
    pairing.dispose()
    socket.close()
  }
}

export function createPairFlow(deps: ConnectionDeps): PairFlow {
  return {
    async pair(input) {
      const { noise, config } = deps
      const view = noise.decodeQr(input.qr)
      const candidates = pairCandidates(view, input, config.lanBudgetMs, config.relayConnectTimeoutMs, config.lanPort)
      if (candidates.length === 0) throw new PairError('noRoute')
      const identity = await deps.keys.load()
      for (let attempt = 1; ; attempt++) {
        try {
          return await attemptPair(deps, input, view, candidates, identity.privateKey, identity.deviceId)
        } catch (error) {
          if (attempt >= PAIR_TRIES || !retryablePairError(error)) throw error
          await new Promise((resolve) => setTimeout(resolve, config.pairRetryMs))
        }
      }
    },
  }
}
