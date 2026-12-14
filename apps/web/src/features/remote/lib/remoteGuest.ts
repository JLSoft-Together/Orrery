import type { RemoteTab } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'

export const GUEST_TTLS: readonly number[] = [1800, 3600, 7200, 14_400, 28_800, 86_400]
export const GUEST_TTL_DEFAULT = 3600
export const GUEST_MAX_LINKS = 5
export const GUEST_MAX_PANES = 16

export const hasRemoteGuest = typeof desktop?.remoteGuest === 'function'

export interface GuestLink {
  id: string
  panes: string[]
  exp: number
  created: number
  used: boolean
  live: boolean
}

export type GuestError = 'off' | 'no_relay' | 'invalid' | 'kind' | 'full' | 'rate' | 'internal' | 'notFound'

export type GuestState = 'unused' | 'live' | 'closed'

export interface GuestListReply {
  ok: boolean
  links: GuestLink[]
  error?: GuestError
}

export interface GuestCreateReply extends GuestListReply {
  id?: string
  url?: string
  exp?: number
}

export interface GuestPickRow {
  key: string
  title: string
  group: string
  agent: boolean
  busy: boolean
}

const ERRORS: readonly GuestError[] = ['off', 'no_relay', 'invalid', 'kind', 'full', 'rate', 'internal', 'notFound']

const num = (v: unknown): number => (typeof v === 'number' && Number.isFinite(v) ? v : 0)

export function parseLink(v: unknown): GuestLink | null {
  if (typeof v !== 'object' || v === null) return null
  const o = v as Record<string, unknown>
  if (typeof o.id !== 'string' || !o.id) return null
  const panes = Array.isArray(o.panes) ? o.panes.filter((p): p is string => typeof p === 'string') : []
  return { id: o.id, panes, exp: num(o.exp), created: num(o.created), used: o.used === true, live: o.live === true }
}

export function parseLinks(v: unknown): GuestLink[] {
  if (!Array.isArray(v)) return []
  return v.flatMap((x) => {
    const link = parseLink(x)
    return link ? [link] : []
  })
}

function parseError(v: unknown): GuestError | undefined {
  return ERRORS.find((e) => e === v)
}

export function parseListReply(v: unknown): GuestListReply {
  if (typeof v !== 'object' || v === null) return { ok: false, links: [], error: 'internal' }
  const o = v as Record<string, unknown>
  const ok = o.ok === true
  const error = parseError(o.error)
  return { ok, links: parseLinks(o.links), ...(ok ? {} : { error: error ?? 'internal' }) }
}

export function parseCreateReply(v: unknown): GuestCreateReply {
  const base = parseListReply(v)
  if (!base.ok) return base
  const o = v as Record<string, unknown>
  if (typeof o.url !== 'string' || !/^https:\/\//.test(o.url) || typeof o.id !== 'string') return { ok: false, links: base.links, error: 'internal' }
  return { ...base, id: o.id, url: o.url, exp: num(o.exp) }
}

async function call(op: Record<string, unknown>): Promise<unknown> {
  return (await desktop?.remoteGuest?.(op).catch(() => null)) ?? null
}

export const guestList = async (): Promise<GuestListReply> => parseListReply(await call({ op: 'list' }))
export const guestCreate = async (panes: string[], ttl: number): Promise<GuestCreateReply> => parseCreateReply(await call({ op: 'create', panes, ttl }))
export const guestRevoke = async (id: string): Promise<GuestListReply> => parseListReply(await call({ op: 'revoke', id }))

export function linkState(link: Pick<GuestLink, 'used' | 'live'>): GuestState {
  if (link.live) return 'live'
  return link.used ? 'closed' : 'unused'
}

export function timeLeft(expSec: number, nowMs: number): { h: number; m: number; expired: boolean } {
  const ms = expSec * 1000 - nowMs
  if (ms <= 0) return { h: 0, m: 0, expired: true }
  const mins = Math.ceil(ms / 60_000)
  return { h: Math.floor(mins / 60), m: mins % 60, expired: false }
}

export function ttlLabelKey(ttl: number): { unit: 'm' | 'h'; n: number } {
  return ttl < 3600 ? { unit: 'm', n: Math.round(ttl / 60) } : { unit: 'h', n: Math.round(ttl / 3600) }
}

export const GUEST_PRESETS: readonly string[] = ['claude', 'codex', 'shell']

export function shareable(pane: { kind?: string; agent?: string; preset?: string }): boolean {
  const preset = pane.agent ?? pane.preset
  return (pane.kind ?? 'term') === 'term' && preset !== undefined && GUEST_PRESETS.includes(preset)
}

export function pickRows(tabs: readonly RemoteTab[]): GuestPickRow[] {
  const rows: GuestPickRow[] = []
  const seen = new Set<string>()
  for (const tab of tabs) {
    for (const pane of tab.panes) {
      if (seen.has(pane.key) || !shareable(pane)) continue
      seen.add(pane.key)
      rows.push({ key: pane.key, title: pane.title || pane.key, group: tab.name || tab.project || '', agent: (pane.agent ?? pane.preset) !== 'shell', busy: pane.busy })
    }
  }
  return [...rows.filter((r) => r.agent), ...rows.filter((r) => !r.agent)]
}

export function toggleKey(picked: readonly string[], key: string): string[] {
  if (picked.includes(key)) return picked.filter((k) => k !== key)
  return picked.length >= GUEST_MAX_PANES ? [...picked] : [...picked, key]
}

export function canCreate(input: { enabled: boolean; relayReady: boolean; picked: number; links: number }): boolean {
  return input.enabled && input.relayReady && input.picked > 0 && input.picked <= GUEST_MAX_PANES && input.links < GUEST_MAX_LINKS
}

export function linkPaneNames(link: Pick<GuestLink, 'panes'>, titles: ReadonlyMap<string, string>, max = 3): { names: string[]; more: number } {
  const names = link.panes.slice(0, max).map((k) => titles.get(k) ?? k)
  return { names, more: Math.max(0, link.panes.length - max) }
}
