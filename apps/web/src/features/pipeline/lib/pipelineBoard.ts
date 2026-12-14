import { maskSecrets } from '@ccm/shared'

export const PIPELINE_MAX_BYTES = 64 * 1024
export const TEXT_MAX = 200
export const PHASES_MAX = 60
export const WP_MAX = 40
export const ROOTS_MAX = 8

export type Column = 'waiting' | 'running' | 'todo' | 'done'
export const COLUMNS: readonly Column[] = ['waiting', 'running', 'todo', 'done']

export type PhaseState = 'todo' | 'running' | 'done' | 'failed'
export type PipelineStatus = 'running' | 'waiting' | 'done' | 'stopped'
export type ReportStatus = 'DONE' | 'PARTIAL' | 'BLOCKED'

export interface PipelinePhase {
  id: string
  status: PhaseState
  note?: string
}

export interface Pipeline {
  kind: string
  args: string
  status: PipelineStatus
  phases: PipelinePhase[]
  waiting?: { gate: string; note: string }
  updatedAt?: number
}

export interface WpFile {
  n: string
  spec: boolean
  report?: ReportStatus
}

export interface PaneRef {
  key: string
  cwd?: string
  project?: string
  title?: string
  branch?: string
  agent: boolean
  waiting: boolean
  progress?: number
  note?: string
}

export interface DiffStat {
  files: number
  added: number
  removed: number
  ahead: number
  merged: boolean
}

export type Reason =
  | { kind: 'gate'; gate: string; note: string }
  | { kind: 'failed'; note: string }
  | { kind: 'stopped' }
  | { kind: 'agent' }
  | { kind: 'partial' }
  | { kind: 'blocked' }

export interface BoardCard {
  id: string
  root: string
  project: string
  type: 'phase' | 'wp'
  label: string
  column: Column
  reason?: Reason
  paneKey?: string
  paneLabel?: string
  progress: number | null
  note?: string
  diff?: DiffStat
  mergeCmd?: string
}

export interface ProjectBoard {
  root: string
  project: string
  kind?: string
  args?: string
  status?: PipelineStatus
  done: number
  total: number
}

export interface Board {
  projects: ProjectBoard[]
  cards: BoardCard[]
  counts: Record<Column, number>
}

export interface RootData {
  root: string
  pipeline: Pipeline | null
  wps: WpFile[]
  diffs: Record<string, DiffStat>
}

const clip = (v: unknown, max: number): string => (typeof v === 'string' ? maskSecrets(v.replace(/\s+/g, ' ').trim(), '', '').slice(0, max) : '')

const PHASES: readonly PhaseState[] = ['todo', 'running', 'done', 'failed']
const STATUSES: readonly PipelineStatus[] = ['running', 'waiting', 'done', 'stopped']

export function parsePipeline(text: string | undefined, size: number): Pipeline | null {
  if (text === undefined || size > PIPELINE_MAX_BYTES) return null
  let raw: unknown
  try {
    raw = JSON.parse(text.charCodeAt(0) === 0xfeff ? text.slice(1) : text)
  } catch {
    return null
  }
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null
  const o = raw as Record<string, unknown>
  if (!Array.isArray(o.phases)) return null
  const phases: PipelinePhase[] = []
  for (const p of o.phases.slice(0, PHASES_MAX)) {
    if (!p || typeof p !== 'object') continue
    const r = p as Record<string, unknown>
    const id = clip(r.id, 40)
    if (!id) continue
    const status = PHASES.includes(r.status as PhaseState) ? (r.status as PhaseState) : 'todo'
    const note = clip(r.note, TEXT_MAX)
    phases.push({ id, status, ...(note ? { note } : {}) })
  }
  if (!phases.length) return null
  const status = STATUSES.includes(o.status as PipelineStatus) ? (o.status as PipelineStatus) : 'running'
  const w = o.waiting && typeof o.waiting === 'object' ? (o.waiting as Record<string, unknown>) : null
  const at = typeof o.updatedAt === 'string' ? Date.parse(o.updatedAt) : NaN
  return {
    kind: clip(o.kind, 60),
    args: clip(o.args, TEXT_MAX),
    status,
    phases,
    ...(w ? { waiting: { gate: clip(w.gate, 60), note: clip(w.note, TEXT_MAX) } } : {}),
    ...(Number.isNaN(at) ? {} : { updatedAt: at }),
  }
}

export function parseReportStatus(text: string | undefined): ReportStatus | null {
  if (!text) return null
  const lines = text.split(/\r?\n/)
  for (let i = lines.length - 1; i >= 0; i--) {
    const m = /^\s*[*_`]*STATUS[*_`]*\s*:\s*[*_`]*\s*(DONE|PARTIAL|BLOCKED)\b/i.exec(lines[i]!)
    if (m) return m[1]!.toUpperCase() as ReportStatus
  }
  const h = /^##\s*WP-\S+\s*[—–-]+\s*(DONE|PARTIAL|BLOCKED)\s*$/im.exec(text)
  return h ? (h[1]!.toUpperCase() as ReportStatus) : null
}

const WP_NAME = /^WP-([0-9A-Za-z]+?)(-report|\.report)?\.md$/

export function wpFilesOf(names: readonly string[]): { n: string; spec: boolean; reportName?: string }[] {
  const by = new Map<string, { n: string; spec: boolean; reportName?: string }>()
  for (const name of names) {
    const m = WP_NAME.exec(name)
    if (!m) continue
    const n = m[1]!
    const cur = by.get(n) ?? { n, spec: false }
    if (m[2]) cur.reportName = name
    else cur.spec = true
    by.set(n, cur)
  }
  return [...by.values()].sort((a, b) => a.n.localeCompare(b.n, undefined, { numeric: true })).slice(0, WP_MAX)
}

const WT = /^(.*)\.wp[\\/]([0-9A-Za-z]+)-([^\\/]+?)[\\/]?$/
const BRANCH = /^wp\/([0-9A-Za-z]+)-(.+)$/

export function wpOfPane(p: Pick<PaneRef, 'cwd' | 'branch' | 'project'>): { n: string; slug: string; root: string | null; branch: string } | null {
  const m = p.cwd ? WT.exec(p.cwd) : null
  if (m) return { n: m[2]!, slug: m[3]!, root: m[1]!, branch: `wp/${m[2]}-${m[3]}` }
  const b = p.branch ? BRANCH.exec(p.branch) : null
  if (b) return { n: b[1]!, slug: b[2]!, root: p.project ?? null, branch: p.branch! }
  return null
}

export function wpBranches(names: readonly string[]): Map<string, string> {
  const out = new Map<string, string>()
  for (const name of names) {
    const m = BRANCH.exec(name)
    if (m && !out.has(m[1]!)) out.set(m[1]!, name)
  }
  return out
}

export function rootOfPane(p: Pick<PaneRef, 'cwd' | 'branch' | 'project'>): string | null {
  const wp = wpOfPane(p)
  return wp?.root ?? p.project ?? p.cwd ?? null
}

const norm = (s: string): string => s.replace(/\\/g, '/').replace(/\/+$/, '')
const sameRoot = (a: string, b: string): boolean => norm(a).toLowerCase() === norm(b).toLowerCase()
const baseName = (p: string): string => norm(p).split('/').pop() || p

export function rootsOf(panes: readonly Pick<PaneRef, 'cwd' | 'branch' | 'project'>[]): string[] {
  const out: string[] = []
  for (const p of panes) {
    const r = rootOfPane(p)
    if (r && !out.some((x) => sameRoot(x, r))) out.push(r)
    if (out.length >= ROOTS_MAX) break
  }
  return out
}

export function shellQuote(value: string): string | null {
  if (/[\u0000-\u001f"`$!]/.test(value)) return null
  return /^[\w@%+=:,./~-]+$/.test(value) ? value : `"${value}"`
}

export const WP_SCRIPT = '~/.claude/jin/scripts/wp-pane.mjs'

export function mergeCommand(n: string, root: string): string | null {
  if (!/^[0-9A-Za-z]+$/.test(n)) return null
  const dir = shellQuote(norm(root))
  return dir ? `node ${WP_SCRIPT} merge ${n} --repo ${dir}` : null
}

function phaseCards(root: string, project: string, pl: Pipeline, panes: readonly PaneRef[]): BoardCard[] {
  const here = panes.find((p) => p.agent && p.cwd && sameRoot(p.cwd, root) && !wpOfPane(p)) ?? null
  const gate = pl.status === 'waiting' ? pl.waiting : undefined
  const firstOpen = pl.phases.find((p) => p.status !== 'done')
  return pl.phases.map((ph): BoardCard => {
    const base = { id: `${root}#${ph.id}`, root, project, type: 'phase' as const, label: ph.id }
    const note = ph.note ? { note: ph.note } : {}
    if (ph.status === 'done') return { ...base, ...note, column: 'done', progress: 1 }
    if (ph.status === 'failed') return { ...base, ...note, column: 'waiting', reason: { kind: 'failed', note: ph.note ?? '' }, progress: 0 }
    const current = ph === firstOpen
    if (gate && current) return { ...base, ...note, column: 'waiting', reason: { kind: 'gate', gate: gate.gate, note: gate.note }, progress: ph.status === 'running' ? (here?.progress ?? null) : 0, ...(here ? { paneKey: here.key, ...(here.title ? { paneLabel: here.title } : {}) } : {}) }
    if (pl.status === 'stopped' && current) return { ...base, ...note, column: 'waiting', reason: { kind: 'stopped' }, progress: here?.progress ?? null, ...(here ? { paneKey: here.key, ...(here.title ? { paneLabel: here.title } : {}) } : {}) }
    if (ph.status === 'running') return { ...base, ...note, column: 'running', progress: here?.progress ?? null, ...(here ? { paneKey: here.key, ...(here.title ? { paneLabel: here.title } : {}) } : {}) }
    return { ...base, ...note, column: 'todo', progress: 0 }
  })
}

function wpCards(data: RootData, project: string, panes: readonly PaneRef[]): BoardCard[] {
  const ns = new Set<string>(data.wps.map((w) => w.n))
  const paneOf = new Map<string, PaneRef>()
  for (const p of panes) {
    const wp = wpOfPane(p)
    if (!wp || (wp.root && !sameRoot(wp.root, data.root))) continue
    if (!wp.root && p.project && !sameRoot(p.project, data.root)) continue
    ns.add(wp.n)
    if (!paneOf.has(wp.n)) paneOf.set(wp.n, p)
  }
  const out: BoardCard[] = []
  for (const n of [...ns].sort((a, b) => a.localeCompare(b, undefined, { numeric: true })).slice(0, WP_MAX)) {
    const file = data.wps.find((w) => w.n === n)
    const pane = paneOf.get(n)
    const diff = data.diffs[n]
    const card: BoardCard = { id: `${data.root}@wp${n}`, root: data.root, project, type: 'wp', label: `WP-${n}`, column: 'todo', progress: 0 }
    if (pane) {
      card.paneKey = pane.key
      if (pane.title) card.paneLabel = pane.title
      if (pane.note) card.note = pane.note
    }
    if (diff) card.diff = diff
    const mergeable = !!diff && !diff.merged && (diff.ahead > 0 || diff.files > 0)
    if (diff?.merged || file?.report === 'DONE') {
      card.column = 'done'
      card.progress = 1
      if (mergeable) card.mergeCmd = mergeCommand(n, data.root) ?? undefined
    } else if (file?.report === 'PARTIAL' || file?.report === 'BLOCKED') {
      card.column = 'waiting'
      card.reason = { kind: file.report === 'PARTIAL' ? 'partial' : 'blocked' }
      card.progress = pane?.progress ?? 0.9
      if (mergeable && file.report === 'PARTIAL') card.mergeCmd = mergeCommand(n, data.root) ?? undefined
    } else if (pane?.waiting) {
      card.column = 'waiting'
      card.reason = { kind: 'agent' }
      card.progress = pane.progress ?? null
    } else if (pane) {
      card.column = 'running'
      card.progress = pane.progress ?? null
    }
    if (card.mergeCmd === undefined) delete card.mergeCmd
    out.push(card)
  }
  return out
}

const waitingAt = (c: BoardCard): number => (c.reason?.kind === 'failed' ? 0 : c.reason?.kind === 'gate' ? 1 : 2)

export function buildBoard(roots: readonly RootData[], panes: readonly PaneRef[]): Board {
  const cards: BoardCard[] = []
  const projects: ProjectBoard[] = []
  for (const data of roots) {
    const project = baseName(data.root)
    const own = [...(data.pipeline ? phaseCards(data.root, project, data.pipeline, panes) : []), ...wpCards(data, project, panes)]
    if (!own.length) continue
    const phases = data.pipeline?.phases ?? []
    projects.push({
      root: data.root,
      project,
      ...(data.pipeline ? { kind: data.pipeline.kind, args: data.pipeline.args, status: data.pipeline.status } : {}),
      done: phases.filter((p) => p.status === 'done').length,
      total: phases.length,
    })
    cards.push(...own)
  }
  const order = new Map(COLUMNS.map((c, i) => [c, i]))
  cards.sort((a, b) => order.get(a.column)! - order.get(b.column)! || (a.column === 'waiting' ? waitingAt(a) - waitingAt(b) : 0) || a.project.localeCompare(b.project) || a.id.localeCompare(b.id, undefined, { numeric: true }))
  const counts: Record<Column, number> = { waiting: 0, running: 0, todo: 0, done: 0 }
  for (const c of cards) counts[c.column]++
  return { projects, cards, counts }
}

export function cardsOf(board: Board, column: Column): BoardCard[] {
  return board.cards.filter((c) => c.column === column)
}

export function barPercent(progress: number | null): number | null {
  return progress === null ? null : Math.round(Math.min(1, Math.max(0, progress)) * 100)
}
