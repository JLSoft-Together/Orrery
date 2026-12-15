import { nextTick } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import type { TerminalSession } from '@ccm/shared'
import { useTerminalsStore } from '../core/stores/terminals'
import { useWorkspaceStore, type Pane } from '../features/workspace/stores/workspace'

export interface WsStep {
  op: string
  args?: unknown[]
}

export interface WsScenarioInput {
  now?: number
  canvas?: { w: number; h: number }
  session?: unknown
  last?: unknown
  preset?: string
  recent?: unknown
  steps: WsStep[]
}

export interface WsScenarioOutput {
  results: unknown[]
  state: Record<string, unknown>
}

export const WS_NOW = Date.UTC(2026, 11, 9, 10)

const SESSION_KEY = 'ccm.workspace.panes'
const LAST_KEY = 'ccm.workspace.last'
const ALIAS = /^[pt]~[0-9a-z]+$/

type Store = ReturnType<typeof useWorkspaceStore>

const plain = (v: unknown): unknown => (v === undefined ? null : (JSON.parse(JSON.stringify(v)) as unknown))

const isObj = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v)

const isPane = (v: unknown): v is Pane => isObj(v) && typeof v.key === 'string' && typeof v.state === 'string'

const isTab = (v: unknown): v is { key: string } => isObj(v) && typeof v.key === 'string' && 'root' in v && 'focus' in v

function shape(v: unknown): unknown {
  if (isPane(v) || isTab(v)) return v.key
  if (Array.isArray(v)) return v.map(shape)
  if (isObj(v) && ('pane' in v || 'busy' in v || 'choices' in v)) return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, shape(x)]))
  return plain(v)
}

function mapStrings(v: unknown, f: (s: string) => string, keys = false): unknown {
  if (typeof v === 'string') return f(v)
  if (Array.isArray(v)) return v.map((x) => mapStrings(x, f, keys))
  if (isObj(v)) return Object.fromEntries(Object.entries(v).map(([k, x]) => [keys ? f(k) : k, mapStrings(x, f, keys)]))
  return v
}

function storageJson(store: Storage, key: string): unknown {
  const raw = store.getItem(key)
  if (raw === null) return null
  const v = JSON.parse(raw) as unknown
  if (isObj(v) && 'at' in v) {
    const { at: _at, ...rest } = v
    return rest
  }
  return v
}

function stateOf(ws: Store): Record<string, unknown> {
  return plain({
    panes: ws.panes,
    tabs: ws.tabs,
    activeKey: ws.activeKey,
    pendingClose: ws.pendingClose,
    closedStack: ws.closedStack,
    recentDirs: ws.recentDirs,
    preset: ws.preset,
    last: ws.last,
    pendingLaunch: ws.pendingLaunch,
    pendingAccount: ws.pendingAccount,
    pendingName: ws.pendingName,
  }) as Record<string, unknown>
}

export async function wsScenario(input: WsScenarioInput): Promise<WsScenarioOutput> {
  const realNow = Date.now
  const realUuid = globalThis.crypto.randomUUID
  let clock = input.now ?? WS_NOW
  let uuidSeq = 0
  const stamps = new Set<string>()
  const seqOf = new Map<string, number>()
  const realOf = new Map<string, string>()
  let base: number | null = null
  const aliasOf = (s: string): string => {
    const seq = seqOf.get(s)
    return seq === undefined || base === null ? s : `${s[0]}~${(seq - base).toString(36)}`
  }
  const discover = (v: unknown): void => {
    const found: Array<[string, number]> = []
    mapStrings(v, (s) => {
      if (seqOf.has(s) || (s[0] !== 'p' && s[0] !== 't')) return s
      for (const stamp of stamps) {
        if (!s.startsWith(stamp, 1)) continue
        const rest = s.slice(1 + stamp.length)
        if (/^[0-9a-z]+$/.test(rest)) found.push([s, parseInt(rest, 36)])
      }
      return s
    })
    if (!found.length) return
    if (base === null) base = Math.min(...found.map(([, n]) => n))
    for (const [s, n] of found) {
      seqOf.set(s, n)
      realOf.set(aliasOf(s), s)
    }
  }
  const alias = (v: unknown): unknown => mapStrings(v, aliasOf)

  Date.now = () => clock
  stamps.add(clock.toString(36))
  globalThis.crypto.randomUUID = () => `00000000-0000-4000-8000-${(uuidSeq++).toString(16).padStart(12, '0')}`
  try {
    localStorage.clear()
    sessionStorage.clear()
    if (input.session !== undefined) sessionStorage.setItem(SESSION_KEY, typeof input.session === 'string' ? input.session : JSON.stringify(input.session))
    if (input.last !== undefined) localStorage.setItem(LAST_KEY, typeof input.last === 'string' ? input.last : JSON.stringify(input.last))
    if (input.preset !== undefined) localStorage.setItem('ccm.workspace.preset', input.preset)
    if (input.recent !== undefined) localStorage.setItem('ccm.workspace.recent', JSON.stringify(input.recent))
    setActivePinia(createPinia())
    let ws = useWorkspaceStore()
    if (input.canvas) ws.canvasSize = { ...input.canvas }
    const results: unknown[] = []

    const pick = (v: unknown): unknown => {
      if (isObj(v)) return v.paneKey ?? v.pane ?? v.key ?? null
      return v
    }
    const resolve = (v: unknown): unknown =>
      mapStrings(v, (s) => {
        const m = /^\$(\d+)((?:\.[^.]+)*)$/.exec(s)
        if (m) {
          const segs = m[2] ? m[2].slice(1).split('.') : []
          const toTab = segs.at(-1) === 'tab'
          if (toTab) segs.pop()
          let cur: unknown = results[Number(m[1])]
          for (const seg of segs) cur = Array.isArray(cur) ? cur[Number(seg)] : isObj(cur) ? cur[seg] : undefined
          const key = String(segs.length ? cur : pick(cur))
          const real = realOf.get(key) ?? key
          return toTab ? (ws.tabOf(real)?.key ?? '') : real
        }
        return ALIAS.test(s) ? (realOf.get(s) ?? s) : s
      }, true)

    for (const step of input.steps) {
      const args = (resolve(step.args ?? []) as unknown[]) ?? []
      let out: unknown = null
      switch (step.op) {
        case 'clock':
          clock = Number(args[0])
          stamps.add(clock.toString(36))
          break
        case 'canvas':
          ws.canvasSize = { w: Number(args[0]), h: Number(args[1]) }
          break
        case 'persist':
          await nextTick()
          ws.persistNow()
          out = { saved: storageJson(sessionStorage, SESSION_KEY), last: storageJson(localStorage, LAST_KEY) }
          break
        case 'reload': {
          const canvas = ws.canvasSize
          setActivePinia(createPinia())
          ws = useWorkspaceStore()
          ws.canvasSize = { ...canvas }
          break
        }
        case 'clearSession':
          sessionStorage.clear()
          break
        case 'set':
          ;(ws as unknown as Record<string, unknown>)[String(args[0])] = args[1]
          break
        case 'terminals':
          useTerminalsStore().replaceAll(args[0] as TerminalSession[])
          break
        case 'namer':
          ws.setClosedNamer(args[0] ? (p) => `name:${p.preset}` : null)
          break
        case 'requestClose': {
          const busy = args[1]
          ws.requestClose(args[0] as string[], (p) => (Array.isArray(busy) ? busy.includes(p.key) : busy === true), (args[2] ?? {}) as { record?: boolean })
          break
        }
        case 'restoreLast':
          ws.restoreLast(args[0] ? new Set(args[0] as string[]) : undefined, args[1] ? new Set(args[1] as string[]) : undefined)
          break
        case 'reopenInterrupted':
          ws.reopenInterrupted(args[0] as never, (args[1] ?? {}) as Record<string, string>, args[2] ? new Set(args[2] as string[]) : undefined)
          break
        case 'openFromAgent': {
          const opts = (args[1] ?? {}) as { live?: string[]; setupBlocked?: boolean }
          out = ws.openFromAgent(args[0] as never, { setupBlocked: opts.setupBlocked, ...(opts.live ? { liveElsewhere: (id: string) => opts.live!.includes(id) } : {}) })
          break
        }
        case 'openSession': {
          const caller = (args[1] ?? {}) as { source: string; live?: string[]; setupBlocked?: boolean }
          out = ws.openSession(args[0] as never, { source: caller.source as never, setupBlocked: caller.setupBlocked, ...(caller.live ? { liveElsewhere: (id: string) => caller.live!.includes(id) } : {}) })
          break
        }
        default: {
          const fn = (ws as unknown as Record<string, unknown>)[step.op]
          if (typeof fn !== 'function') throw new Error(`unknown op ${step.op}`)
          out = (fn as (...a: unknown[]) => unknown)(...args)
        }
      }
      const shaped = shape(out)
      discover([shaped, stateOf(ws)])
      results.push(alias(shaped))
    }
    const state = stateOf(ws)
    discover(state)
    return { results, state: alias(state) as Record<string, unknown> }
  } finally {
    Date.now = realNow
    globalThis.crypto.randomUUID = realUuid
  }
}
