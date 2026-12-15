import type { CrossEditor, PtyPreset, ToolSpan } from '@ccm/shared'
import { pathKey } from '../../git/lib/changesView'
import type { Clash } from './clash'

export const CROSS_WINDOW_MS = 600_000
export const CROSS_MAX_FILES = 2000
export const CROSS_MAX_EDITORS = 6
export const REAL_BATCH_MAX = 200
export const REAL_CACHE_MAX = 4000

export interface CrossTerm {
  name: string
  cwd?: string
  agent?: PtyPreset
}

interface Editor {
  name: string
  cwd: string
  at: number
}

const dirKey = (cwd: string | undefined): string => (cwd ? pathKey(cwd).replace(/\/+$/, '') : '')

export function recentEditPaths(spans: readonly ToolSpan[], terms: ReadonlyMap<string, CrossTerm>, now: number): string[] {
  const out = new Set<string>()
  for (const s of spans) {
    if (s.access !== 'edit' || !s.path || !terms.has(s.terminalId)) continue
    const at = Date.parse(s.start)
    if (Number.isNaN(at) || now - at > CROSS_WINDOW_MS) continue
    out.add(s.path)
    if (out.size >= CROSS_MAX_FILES) break
  }
  return [...out]
}

export function buildCrossClashes(spans: readonly ToolSpan[], terms: ReadonlyMap<string, CrossTerm>, now: number, keyOf: (path: string) => string = pathKey): Clash[] {
  const perFile = new Map<string, { path: string; by: Map<string, Editor> }>()
  for (const s of spans) {
    if (s.access !== 'edit' || !s.path) continue
    const term = terms.get(s.terminalId)
    if (!term) continue
    const at = Date.parse(s.start)
    if (Number.isNaN(at) || now - at > CROSS_WINDOW_MS) continue
    const key = keyOf(s.path)
    let slot = perFile.get(key)
    if (!slot) {
      if (perFile.size >= CROSS_MAX_FILES) continue
      slot = { path: s.path, by: new Map() }
      perFile.set(key, slot)
    }
    const prev = slot.by.get(s.terminalId)
    if (!prev && slot.by.size >= CROSS_MAX_EDITORS) continue
    if (!prev || at > prev.at) slot.by.set(s.terminalId, { name: term.name, cwd: term.cwd ?? '', at })
  }
  const out: Clash[] = []
  for (const [fileKey, slot] of perFile) {
    if (slot.by.size < 2) continue
    const peers = [...slot.by.entries()].map(([terminalId, e]) => ({ terminalId, name: e.name, at: e.at })).sort((a, b) => b.at - a.at)
    const roots = new Set([...slot.by.values()].map((e) => dirKey(e.cwd)))
    out.push({ fileKey, path: slot.path, peers, cross: true, crossProject: roots.size > 1 })
  }
  return out.sort((a, b) => a.fileKey.localeCompare(b.fileKey))
}

export function crossEditorsOf(
  spans: readonly ToolSpan[],
  terms: ReadonlyMap<string, CrossTerm>,
  now: number,
  keyOf: (path: string) => string,
  path: string,
  caller: { terminalId?: string; cwd?: string },
): CrossEditor[] {
  const want = keyOf(path)
  const mine = dirKey(caller.cwd)
  const best = new Map<string, { at: number; term: CrossTerm }>()
  for (const s of spans) {
    if (s.access !== 'edit' || !s.path || s.terminalId === caller.terminalId) continue
    const term = terms.get(s.terminalId)
    if (!term || !term.cwd || dirKey(term.cwd) === mine) continue
    const at = Date.parse(s.start)
    if (Number.isNaN(at) || now - at > CROSS_WINDOW_MS || keyOf(s.path) !== want) continue
    const prev = best.get(s.terminalId)
    if (!prev || at > prev.at) best.set(s.terminalId, { at, term })
  }
  return [...best.values()]
    .sort((a, b) => b.at - a.at)
    .slice(0, CROSS_MAX_EDITORS)
    .map(({ at, term }) => ({ name: safePeerName(term.name), agent: term.agent ?? 'shell', project: projectName(term.cwd ?? ''), editedAt: new Date(at).toISOString() }))
}

export function projectName(cwd: string): string {
  const parts = cwd.replace(/\\/g, '/').replace(/\/+$/, '').split('/')
  return parts[parts.length - 1] || 'project'
}

export function mergeClashes(base: readonly Clash[], cross: readonly Clash[]): Clash[] {
  const have = new Set(base.map((c) => c.fileKey))
  return [...base, ...cross.filter((c) => !have.has(c.fileKey))]
}

export function missingReal(paths: readonly string[], known: ReadonlyMap<string, string | null>): string[] {
  const out: string[] = []
  for (const p of paths) {
    if (known.has(p)) continue
    out.push(p)
    if (out.length >= REAL_BATCH_MAX) break
  }
  return out
}

export function rememberReal(known: Map<string, string | null>, asked: readonly string[], found: Record<string, unknown>): void {
  for (const p of asked) {
    const real = found[p]
    known.set(p, typeof real === 'string' && real ? real : null)
  }
  while (known.size > REAL_CACHE_MAX) {
    const first = known.keys().next().value
    if (first === undefined) break
    known.delete(first)
  }
}

export function realKeyOf(known: ReadonlyMap<string, string | null>): (path: string) => string {
  return (path) => pathKey(known.get(path) ?? path)
}

export function parseRealPaths(raw: unknown): Record<string, string> {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {}
  const out: Record<string, string> = {}
  for (const [k, v] of Object.entries(raw as Record<string, unknown>)) if (typeof v === 'string' && v) out[k] = v
  return out
}

export interface CrossPush {
  file: string
  projects: [string, string]
  terminalId: string
}

export function crossPushOf(c: Clash, cwdOf: (terminalId: string) => string | undefined): CrossPush | null {
  if (!c.crossProject) return null
  const named = c.peers.map((p) => ({ id: p.terminalId, cwd: cwdOf(p.terminalId) ?? '' })).filter((p) => p.cwd)
  const latest = named[0]
  if (!latest) return null
  const other = named.find((p) => dirKey(p.cwd) !== dirKey(latest.cwd))
  if (!other) return null
  const file = projectName(c.path)
  return { file, projects: [projectName(other.cwd), projectName(latest.cwd)], terminalId: latest.id }
}

export const safePeerName =(name: string): string => name.replace(/["\\\u0000-\u001f\u007f]/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 60) || 'another pane'

export function crossMessage(file: string, peerName: string): string {
  return `Another agent session ("${peerName}") edited ${file} in the last 10 minutes. Re-read the file before you change it, and do not overwrite their edits.`
}
