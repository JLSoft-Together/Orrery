import { providerOf, railOf, type Provider, type Rail } from './monitorModel'

export interface GuestPane {
  key: string
  kind: string
  preset?: string
  agent?: string
  title: string
  state: string
  rail: Rail
  waitText?: string
  attention?: 'waiting' | 'done'
  subagents: number
  busy: boolean
}

export interface GuestTab {
  key: string
  name: string
  panes: GuestPane[]
}

export interface GuestSnapshot {
  rev: number
  exp: number | null
  tabs: GuestTab[]
}

export interface GuestRow {
  key: string
  title: string
  provider: Provider
  rail: Rail
  waitText: string | null
  subagents: number
  busy: boolean
  chat: boolean
}

export interface GuestGroup {
  key: string
  name: string
  rows: GuestRow[]
}

export interface GuestHello {
  name: string
  exp: number | null
}

type Obj = Record<string, unknown>

const isObj = (v: unknown): v is Obj => !!v && typeof v === 'object' && !Array.isArray(v)
const str = (v: unknown, max: number): string | null => (typeof v === 'string' && v.length > 0 ? v.slice(0, max) : null)
const num = (v: unknown): number | null => (typeof v === 'number' && Number.isFinite(v) ? v : null)
const RAILS: readonly string[] = ['working', 'asked', 'failed', 'done', 'idle']

export function guestRail(rail: unknown, state: unknown): Rail {
  return typeof rail === 'string' && RAILS.includes(rail) ? (rail as Rail) : railOf(state)
}

function parsePane(raw: unknown): GuestPane | null {
  if (!isObj(raw)) return null
  const key = str(raw.key, 128)
  if (!key) return null
  const attention = raw.attention === 'waiting' || raw.attention === 'done' ? raw.attention : undefined
  const preset = str(raw.preset, 40)
  const agent = str(raw.agent, 40)
  const waitText = str(raw.waitText, 300)
  const subagents = num(raw.subagents)
  return {
    key,
    kind: str(raw.kind, 40) ?? 'terminal',
    ...(preset ? { preset } : {}),
    ...(agent ? { agent } : {}),
    title: str(raw.title, 200) ?? '',
    state: str(raw.state, 40) ?? 'idle',
    rail: guestRail(raw.rail, raw.state),
    ...(waitText ? { waitText } : {}),
    ...(attention ? { attention } : {}),
    subagents: subagents !== null && subagents > 0 ? Math.floor(subagents) : 0,
    busy: raw.busy === true,
  }
}

function parseTab(raw: unknown): GuestTab | null {
  if (!isObj(raw)) return null
  const key = str(raw.key, 128)
  if (!key) return null
  const panes = Array.isArray(raw.panes) ? raw.panes.flatMap((p) => parsePane(p) ?? []) : []
  return { key, name: str(raw.name, 120) ?? '', panes }
}

export function parseGuestSnapshot(event: Obj): GuestSnapshot | null {
  if (event.t !== 'ws.snapshot' || !Array.isArray(event.tabs)) return null
  return { rev: num(event.rev) ?? 0, exp: num(event.exp), tabs: event.tabs.flatMap((t) => parseTab(t) ?? []) }
}

export function parseGuestHello(reply: Obj): GuestHello | null {
  if (reply.guest !== true) return null
  return { name: str(reply.name, 120) ?? '', exp: num(reply.exp) }
}

export function acceptSnapshot(prev: GuestSnapshot | null, next: GuestSnapshot): boolean {
  return !prev || next.rev >= prev.rev
}

export function canChat(pane: GuestPane): boolean {
  return pane.agent === 'claude' || pane.agent === 'codex'
}

export function guestGroups(snapshot: GuestSnapshot | null): GuestGroup[] {
  if (!snapshot) return []
  return snapshot.tabs
    .filter((tab) => tab.panes.length > 0)
    .map((tab) => ({
      key: tab.key,
      name: tab.name,
      rows: tab.panes.map((pane) => ({
        key: pane.key,
        title: pane.title,
        provider: providerOf(pane.agent ?? (pane.kind === 'terminal' ? 'shell' : undefined)),
        rail: pane.rail,
        waitText: pane.rail === 'asked' ? (pane.waitText ?? null) : null,
        subagents: pane.subagents,
        busy: pane.busy,
        chat: canChat(pane),
      })),
    }))
}

export function paneCount(groups: readonly GuestGroup[]): number {
  return groups.reduce((n, g) => n + g.rows.length, 0)
}

export function findRow(groups: readonly GuestGroup[], key: string): GuestRow | null {
  for (const group of groups) {
    const row = group.rows.find((r) => r.key === key)
    if (row) return row
  }
  return null
}
