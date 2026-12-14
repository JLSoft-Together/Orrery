import { isAgentSessionId, maskSecrets, type PtyPreset } from '@ccm/shared'
import { maskText } from '../../../core/lib/mask'
import { cleanGroups, leaves, removeLeaf, type LayoutNode } from './splitLayout'

export const TAIL_LINES = 20
export const TAIL_COLS = 240
export const INTERRUPTED_VERSION = 1
export const INTERRUPTED_MAX = 40
export const INTERRUPTED_TTL_MS = 7 * 24 * 3_600_000

export interface TailStore {
  v: number
  at: string
  tails: Record<string, string>
}

export interface SnapPane {
  key: string
  preset: PtyPreset
  cwd?: string
  home?: string
  project?: string
  resume?: string
  account?: string
  kind?: string
}

export interface SnapTab {
  key: string
  root: LayoutNode
  focus: string
  project?: string
  [extra: string]: unknown
}

export interface SnapLike {
  at: string
  panes: SnapPane[]
  tabs: SnapTab[]
}

export interface InterruptedPane {
  key: string
  preset: PtyPreset
  cwd?: string
  project?: string
  sessionId?: string
  tail: string
}

export interface InterruptedSession {
  v: number
  at: string
  panes: InterruptedPane[]
  snap: SnapLike
}

const isTermPane = (p: Pick<SnapPane, 'kind'>): boolean => !p.kind || p.kind === 'term'

export function maskTail(lines: readonly string[], n = TAIL_LINES): string {
  let end = lines.length
  while (end > 0 && !lines[end - 1]!.trim()) end--
  return lines
    .slice(Math.max(0, end - n), end)
    .map((l) => maskSecrets(maskText(l.replace(/\s+$/, '').slice(0, TAIL_COLS)), '', ''))
    .join('\n')
}

export function resumeCommand(preset: PtyPreset, sessionId: string | undefined): string | null {
  if (!sessionId || !isAgentSessionId(sessionId)) return null
  if (preset === 'claude') return `claude --resume ${sessionId}`
  if (preset === 'codex') return `codex resume ${sessionId}`
  return null
}

export function crashDetected(unclean: boolean, snap: SnapLike | null): boolean {
  return unclean && !!snap && snap.panes.some(isTermPane)
}

export function buildInterrupted(unclean: boolean, snap: SnapLike | null, tails: TailStore | null): InterruptedSession | null {
  if (!snap || !crashDetected(unclean, snap)) return null
  const known = tails && tails.v === INTERRUPTED_VERSION ? tails.tails : {}
  const panes = snap.panes
    .filter(isTermPane)
    .slice(0, INTERRUPTED_MAX)
    .map<InterruptedPane>((p) => ({
      key: p.key,
      preset: p.preset,
      cwd: p.cwd,
      project: p.project,
      sessionId: resumeCommand(p.preset, p.resume) ? p.resume : undefined,
      tail: typeof known[p.key] === 'string' ? known[p.key]!.split('\n').slice(-TAIL_LINES).join('\n') : '',
    }))
  const keep = new Set(panes.map((p) => p.key))
  return { v: INTERRUPTED_VERSION, at: snap.at, panes, snap: pick(snap, keep) }
}

export function pick(snap: SnapLike, keys: ReadonlySet<string>): SnapLike {
  const tabs: SnapTab[] = []
  for (const tab of snap.tabs) {
    let root: LayoutNode | null = tab.root
    for (const k of leaves(tab.root)) if (!keys.has(k)) root = root && removeLeaf(root, k)
    if (!root) continue
    root = cleanGroups(root)
    const left = leaves(root)
    tabs.push({ ...tab, root, focus: left.includes(tab.focus) ? tab.focus : left[0]! })
  }
  const inTabs = new Set(tabs.flatMap((t) => leaves(t.root)))
  return { at: snap.at, panes: snap.panes.filter((p) => keys.has(p.key) && inTabs.has(p.key)), tabs }
}

export interface ReopenPlan {
  snap: SnapLike
  commands: Record<string, string>
}

export function planReopen(session: InterruptedSession, picked: ReadonlySet<string>): ReopenPlan | null {
  const byKey = new Map(session.panes.map((p) => [p.key, p]))
  const keys = new Set([...picked].filter((k) => byKey.has(k)))
  if (!keys.size) return null
  const snap = pick(session.snap, keys)
  if (!snap.panes.length) return null
  const commands: Record<string, string> = {}
  const panes = snap.panes.map((p) => {
    const cmd = resumeCommand(byKey.get(p.key)!.preset, byKey.get(p.key)!.sessionId)
    if (cmd) commands[p.key] = cmd
    return { ...p, preset: 'shell' as PtyPreset, resume: undefined }
  })
  return { snap: { ...snap, panes }, commands }
}

export function parseInterrupted(raw: unknown): InterruptedSession | null {
  if (!raw || typeof raw !== 'object') return null
  const s = raw as Partial<InterruptedSession>
  if (s.v !== INTERRUPTED_VERSION || !Array.isArray(s.panes) || !s.snap || !Array.isArray(s.snap.panes) || !Array.isArray(s.snap.tabs)) return null
  const panes = s.panes.filter((p) => p && typeof p.key === 'string' && typeof p.preset === 'string')
  const at = String(s.at ?? '')
  return panes.length && !isStale(at) ? { v: s.v, at, panes: panes.slice(0, INTERRUPTED_MAX), snap: s.snap } : null
}

export function parseTails(raw: unknown): TailStore | null {
  if (!raw || typeof raw !== 'object') return null
  const s = raw as Partial<TailStore>
  if (s.v !== INTERRUPTED_VERSION || !s.tails || typeof s.tails !== 'object') return null
  return { v: s.v, at: String(s.at ?? ''), tails: s.tails }
}

export function isStale(at: string, now = Date.now()): boolean {
  const t = Date.parse(at)
  return Number.isNaN(t) || now - t > INTERRUPTED_TTL_MS || t - now > 3_600_000
}

export function collectTails(keys: readonly string[], read: (key: string, rows: number) => string[]): Record<string, string> {
  const out: Record<string, string> = {}
  for (const key of keys.slice(0, INTERRUPTED_MAX)) {
    const text = maskTail(read(key, TAIL_LINES))
    if (text) out[key] = text
  }
  return out
}
