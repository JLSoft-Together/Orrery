import { SocketClosed, WireTimeout, type WireConnector } from '../remote/wire'
import { lanUrl, relayPhoneUrl, tokenLife } from '../remote/relayToken'
import type { LinkState, Machine } from '../remote/types'
import { fetchVersion, judgeVersion, type UpdateState } from '../update/version'
import { classifyProbeClose, closeState, tokenMsg, type CheckRow, type CloseKind, type Msg } from './statusModel'

export interface ProbeDeps {
  online(): boolean
  fetcher: typeof fetch
  connector: WireConnector
  nowMs(): number
  versionUrl: string
  ownProto: number
  origin: string
  httpBudgetMs: number
  relayBudgetMs: number
  lanBudgetMs: number
  settleMs: number
  lanPort: number
  signal?: AbortSignal
  memo?: ProbeMemo
}

export const PROBE_GAP_MS = 60_000

export type ProbeMemo = Map<string, { at: number; row: CheckRow }>

export const sharedProbeMemo: ProbeMemo = new Map()

export interface MachineInput {
  machine: Machine
  link: LinkState
  rtt?: number
}

export interface UpdateInput {
  state: UpdateState
  waiting: boolean
}

export type ProbeKind = CloseKind | 'timeout' | 'unreachable'
export interface ProbeResult {
  kind: ProbeKind
  ms?: number
}

export function httpBase(relay: string): string {
  let base = relay.trim()
  if (base.startsWith('wss://')) base = `https://${base.slice(6)}`
  else if (base.startsWith('ws://')) base = `http://${base.slice(5)}`
  return base.replace(/\/+$/, '')
}

export function relayBases(machines: Machine[], origin: string): string[] {
  const seen = new Set<string>()
  for (const machine of machines) if (!machine.revoked && machine.relayUrl) seen.add(httpBase(machine.relayUrl))
  if (seen.size === 0) seen.add(httpBase(origin))
  return [...seen]
}

export function hostOf(url: string): string {
  try {
    return new URL(url).host
  } catch {
    return url
  }
}

export function initialRows(machines: MachineInput[], origin: string): CheckRow[] {
  const rows: CheckRow[] = [
    { id: 'net', state: 'run', label: { key: 'conn.net' } },
    ...relayBases(
      machines.map((m) => m.machine),
      origin,
    ).map((base): CheckRow => ({ id: `relay:${base}`, state: 'run', label: { key: 'conn.relay', args: { host: hostOf(base) } } })),
    { id: 'version', state: 'run', label: { key: 'conn.version' } },
  ]
  for (const { machine } of machines) {
    const name = machine.alias ?? machine.name
    rows.push({ id: `machine:${machine.id}`, state: 'run', label: { key: 'conn.machine', args: { name } } })
    if (machine.relayUrl) rows.push({ id: `token:${machine.id}`, state: 'run', label: { key: 'conn.token', args: { name } } })
  }
  return rows
}

export async function probeSocket(connector: WireConnector, url: string, budgetMs: number, settleMs: number, nowMs: () => number): Promise<ProbeResult> {
  const started = nowMs()
  let socket
  try {
    socket = await connector(url, budgetMs)
  } catch (error) {
    if (error instanceof WireTimeout) return { kind: 'timeout' }
    if (error instanceof SocketClosed && error.code !== null && error.code >= 4000) return { kind: classifyProbeClose(error.code) }
    return { kind: 'unreachable' }
  }
  const ms = Math.max(0, nowMs() - started)
  try {
    await socket.next(settleMs)
    return { kind: 'reachable', ms }
  } catch (error) {
    if (error instanceof SocketClosed) return { kind: error.code !== null && error.code >= 4000 ? classifyProbeClose(error.code) : 'refused', ms }
    return { kind: 'reachable', ms }
  } finally {
    socket.close()
  }
}

async function timed(fetcher: typeof fetch, url: string, init: RequestInit, budgetMs: number, outer?: AbortSignal): Promise<Response> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), budgetMs)
  const stop = () => controller.abort()
  if (outer?.aborted) controller.abort()
  outer?.addEventListener('abort', stop)
  try {
    return await fetcher(url, { ...init, signal: controller.signal })
  } finally {
    clearTimeout(timer)
    outer?.removeEventListener('abort', stop)
  }
}

export async function checkNet(deps: ProbeDeps): Promise<CheckRow> {
  const label: Msg = { key: 'conn.net' }
  if (!deps.online()) return { id: 'net', state: 'fail', label, detail: { key: 'conn.netOff' }, hint: { key: 'conn.hintNet' } }
  return { id: 'net', state: 'ok', label, detail: { key: 'conn.netOn' } }
}

export async function checkRelay(deps: ProbeDeps, base: string): Promise<CheckRow> {
  const id = `relay:${base}`
  const label: Msg = { key: 'conn.relay', args: { host: hostOf(base) } }
  const started = deps.nowMs()
  try {
    const response = await timed(deps.fetcher, `${base}/health`, { cache: 'no-store' }, deps.httpBudgetMs, deps.signal)
    const ms = Math.max(0, deps.nowMs() - started)
    if (response.ok) return { id, state: 'ok', label, detail: { key: 'conn.relayOk', args: { ms } } }
    return { id, state: 'fail', label, detail: { key: 'conn.relayHttp', args: { code: response.status } }, hint: { key: 'conn.hintRelayHttp' } }
  } catch {
    try {
      await timed(deps.fetcher, `${base}/health`, { cache: 'no-store', mode: 'no-cors' }, deps.httpBudgetMs, deps.signal)
      const ms = Math.max(0, deps.nowMs() - started)
      return { id, state: 'ok', label, detail: { key: 'conn.relayOk', args: { ms } } }
    } catch {
      return { id, state: 'fail', label, detail: { key: 'conn.relayDown' }, hint: { key: 'conn.hintRelay' } }
    }
  }
}

export async function checkVersion(deps: ProbeDeps, update: UpdateInput): Promise<CheckRow> {
  const label: Msg = { key: 'conn.version' }
  const info = await fetchVersion(deps.versionUrl, ((input: RequestInfo | URL, init?: RequestInit) => timed(deps.fetcher, String(input), init ?? {}, deps.httpBudgetMs, deps.signal)) as typeof fetch)
  if (!info) return { id: 'version', state: 'fail', label, detail: { key: 'conn.versionDown' }, hint: { key: 'conn.hintVersion' } }
  const short = info.web.slice(0, 8)
  if (judgeVersion(null, info, deps.ownProto) === 'protoOutdated' || update.state === 'protoOutdated') {
    return { id: 'version', state: 'fail', label, detail: { key: 'conn.versionProto' }, hint: { key: 'conn.hintProto' } }
  }
  if (update.state === 'newer' || update.waiting) {
    return { id: 'version', state: 'warn', label, detail: { key: 'conn.versionNewer', args: { web: short } }, hint: { key: 'conn.hintReload' } }
  }
  return { id: 'version', state: 'ok', label, detail: { key: 'conn.versionOk', args: { web: short } } }
}

export async function checkMachine(deps: ProbeDeps, input: MachineInput): Promise<CheckRow> {
  const { machine, link, rtt } = input
  const id = `machine:${machine.id}`
  const label: Msg = { key: 'conn.machine', args: { name: machine.alias ?? machine.name } }
  if (machine.revoked || link.status === 'revoked') {
    return { id, state: 'fail', label, detail: { key: 'conn.machineRevoked' }, hint: { key: 'conn.hintRevoked' } }
  }
  if (link.status === 'ready') {
    if (link.route === 'lan') return { id, state: 'ok', label, detail: { key: 'conn.liveLan', args: { ms: rtt ?? 0 } } }
    return { id, state: 'ok', label, detail: { key: 'conn.liveRelay' } }
  }
  const lan = machine.lastHost && machine.lanTls === true
  const life = tokenLife(machine.relayTokenExp, machine.relayToken, deps.nowMs())
  const relayOk = Boolean(machine.relayUrl && machine.relayToken && life.state !== 'expired' && life.state !== 'none')
  if (!lan && !relayOk) {
    if (machine.relayUrl && life.state === 'expired') return { id, state: 'fail', label, detail: { key: 'conn.tokenExpired' }, hint: { key: 'conn.hintTokenExpired' } }
    return { id, state: 'fail', label, detail: { key: 'conn.noRoute' }, hint: { key: 'conn.hintNoRoute' } }
  }
  const memo = deps.memo?.get(machine.id)
  if (memo && deps.nowMs() - memo.at >= 0 && deps.nowMs() - memo.at < PROBE_GAP_MS) return memo.row
  if (deps.signal?.aborted) return { id, state: 'skip', label }
  const at = deps.nowMs()
  const row = await probeMachine(deps, machine, lan ? (machine.lastHost as string) : null, relayOk)
  if (row.state !== 'skip') deps.memo?.set(machine.id, { at, row: { ...row, label } })
  return { ...row, label }
}

async function probeMachine(deps: ProbeDeps, machine: Machine, lanHost: string | null, relayOk: boolean): Promise<CheckRow> {
  const id = `machine:${machine.id}`
  const label: Msg = { key: 'conn.machine', args: { name: machine.alias ?? machine.name } }
  const [lanResult, relayResult] = await Promise.all([
    lanHost ? probeSocket(deps.connector, lanUrl(lanHost, machine.lastPort ?? deps.lanPort), deps.lanBudgetMs, deps.settleMs, deps.nowMs) : Promise.resolve(null),
    relayOk ? probeSocket(deps.connector, relayPhoneUrl(machine.relayUrl as string, machine.id, machine.relayToken as string), deps.relayBudgetMs, deps.settleMs, deps.nowMs) : Promise.resolve(null),
  ])
  if (deps.signal?.aborted) return { id, state: 'skip', label }
  if (lanResult?.kind === 'reachable') return { id, state: 'ok', label, detail: { key: 'conn.probeLan', args: { ms: lanResult.ms ?? 0 } } }
  if (relayResult?.kind === 'reachable') return { id, state: 'ok', label, detail: { key: 'conn.probeRelay', args: { ms: relayResult.ms ?? 0 } } }
  const worst = relayResult ?? lanResult
  const kind = worst?.kind ?? 'unreachable'
  const state = kind === 'timeout' || kind === 'unreachable' ? 'fail' : closeState(kind)
  return { id, state, label, detail: { key: `conn.probe.${kind}` }, hint: { key: `conn.probeHint.${kind}` } }
}

export function checkToken(deps: ProbeDeps, input: MachineInput): CheckRow {
  const { machine, link } = input
  const id = `token:${machine.id}`
  const label: Msg = { key: 'conn.token', args: { name: machine.alias ?? machine.name } }
  const life = tokenLife(machine.relayTokenExp, machine.relayToken, deps.nowMs())
  const detail = tokenMsg(life)
  if (life.state === 'none') return { id, state: 'warn', label, detail, hint: { key: 'conn.hintTokenNone' } }
  if (life.state === 'expired') return { id, state: 'fail', label, detail, hint: { key: 'conn.hintTokenExpired' } }
  if (life.state === 'soon') return { id, state: 'warn', label, detail, hint: { key: link.status === 'ready' ? 'conn.hintTokenRenewing' : 'conn.hintTokenSoon' } }
  return { id, state: 'ok', label, detail }
}

export async function runChecks(deps: ProbeDeps, machines: MachineInput[], update: UpdateInput, onRow: (row: CheckRow) => void): Promise<void> {
  const jobs: Array<Promise<void>> = []
  const emit = (job: Promise<CheckRow>) => jobs.push(job.then(onRow))
  emit(checkNet(deps))
  for (const base of relayBases(
    machines.map((m) => m.machine),
    deps.origin,
  )) emit(checkRelay(deps, base))
  emit(checkVersion(deps, update))
  for (const input of machines) {
    emit(checkMachine(deps, input))
    if (input.machine.relayUrl) onRow(checkToken(deps, input))
  }
  await Promise.all(jobs)
}
