import type { ActivityEvent, Provider, TerminalSession, TerminalStatus, ToolSpan } from '@ccm/shared'
import { maskText } from '../../../core/lib/mask'
import { baseName } from '../../../core/lib/format'

export type FeedKind = 'started' | 'done' | 'asked' | 'error' | 'edit'
export type FeedChip = 'all' | 'waiting' | 'done' | 'error'
export type FeedAgent = Provider

export const FEED_MAX = 500
export const FEED_PAGE = 80
export const EDIT_MERGE_MS = 60_000
export const ERROR_DUPE_MS = 5_000
export const LABEL_MAX = 120
export const PATHS_MAX = 200
export const FILES_SHOWN = 4

export interface FeedRow {
  id: number
  at: number
  kind: FeedKind
  terminalId: string
  project: string
  agent: FeedAgent
  cwd: string
  label: string
  paths: string[]
}

export interface FeedFilter {
  chip: FeedChip
  project: string
  agent: '' | FeedAgent
}

export interface FeedGroup {
  minute: number
  rows: FeedRow[]
}

export const CHIPS: readonly FeedChip[] = ['all', 'waiting', 'done', 'error']

const CHIP_KINDS: Record<FeedChip, readonly FeedKind[] | null> = {
  all: null,
  waiting: ['asked'],
  done: ['done'],
  error: ['error'],
}

export function clip(text: string, max = LABEL_MAX): string {
  const one = maskText(text.replace(/\s+/g, ' ').trim())
  return one.length > max ? `${one.slice(0, max - 1)}…` : one
}

export function projectName(cwd: string | undefined): string {
  return cwd ? baseName(cwd) : ''
}

export function transitionKind(prev: TerminalStatus | undefined, next: TerminalStatus): FeedKind | null {
  if (prev === next) return null
  if (next === 'waiting') return 'asked'
  if (next === 'error') return 'error'
  if (next === 'working') return prev === 'waiting' || prev === 'stale' ? null : 'started'
  if (next === 'idle') return prev === 'working' || prev === 'waiting' ? 'done' : null
  return null
}

export function activityKind(kind: ActivityEvent['kind']): FeedKind | null {
  switch (kind) {
    case 'tool.failed':
    case 'agent.failed':
    case 'turn.failed':
    case 'launch.failed':
      return 'error'
    default:
      return null
  }
}

export function activityLabel(e: ActivityEvent): string {
  const tool = e.data?.tool ?? ''
  const err = e.data?.error ?? ''
  return clip([tool, err].filter(Boolean).join(': '))
}

export function rowOf(base: Omit<FeedRow, 'cwd' | 'paths' | 'label'> & Partial<Pick<FeedRow, 'cwd' | 'paths' | 'label'>>): FeedRow {
  return { cwd: '', paths: [], label: '', ...base }
}

export function describe(t: Pick<TerminalSession, 'id' | 'cwd' | 'provider'>): Pick<FeedRow, 'terminalId' | 'project' | 'agent' | 'cwd'> {
  return { terminalId: t.id, project: projectName(t.cwd), agent: t.provider ?? 'claude', cwd: t.cwd ?? '' }
}

export function pushRow(rows: readonly FeedRow[], row: FeedRow, max = FEED_MAX): FeedRow[] {
  const next = [row, ...rows]
  if (next.length > max) next.length = max
  return next
}

export function newestOf(rows: readonly FeedRow[], terminalId: string): number {
  return rows.findIndex((r) => r.terminalId === terminalId)
}

export function isErrorDupe(rows: readonly FeedRow[], terminalId: string, at: number): boolean {
  const i = newestOf(rows, terminalId)
  const hit = i < 0 ? undefined : rows[i]
  return !!hit && hit.kind === 'error' && Math.abs(at - hit.at) <= ERROR_DUPE_MS
}

export function relabelAsked(rows: readonly FeedRow[], terminalId: string, label: string): FeedRow[] | null {
  const i = newestOf(rows, terminalId)
  const hit = i < 0 ? undefined : rows[i]
  if (!hit || hit.kind !== 'asked' || hit.label === label) return null
  const next = rows.slice()
  next[i] = { ...hit, label }
  return next
}

export function isEditSpan(s: ToolSpan): s is ToolSpan & { path: string } {
  return s.access === 'edit' && !!s.end && !!s.path && s.outcome !== 'error' && s.outcome !== 'interrupted'
}

export function mergeEdit(rows: readonly FeedRow[], base: Pick<FeedRow, 'id' | 'terminalId' | 'project' | 'agent' | 'cwd'>, path: string, at: number, max = FEED_MAX): FeedRow[] {
  const i = newestOf(rows, base.terminalId)
  const hit = i < 0 ? undefined : rows[i]
  if (hit && hit.kind === 'edit' && at - hit.at <= EDIT_MERGE_MS) {
    const paths = hit.paths.includes(path) ? hit.paths : hit.paths.length >= PATHS_MAX ? hit.paths : [...hit.paths, path]
    const merged: FeedRow = { ...hit, at: Math.max(at, hit.at), paths }
    return [merged, ...rows.slice(0, i), ...rows.slice(i + 1)]
  }
  return pushRow(rows, rowOf({ ...base, at, kind: 'edit', paths: [path] }), max)
}

export function editNames(row: FeedRow): { names: string[]; more: number } {
  const names = row.paths.slice(0, FILES_SHOWN).map((p) => baseName(p))
  return { names, more: Math.max(0, row.paths.length - FILES_SHOWN) }
}

export function filterRows(rows: readonly FeedRow[], f: FeedFilter): FeedRow[] {
  const kinds = CHIP_KINDS[f.chip]
  return rows.filter((r) => (!kinds || kinds.includes(r.kind)) && (!f.project || r.project === f.project) && (!f.agent || r.agent === f.agent))
}

export function minuteOf(at: number): number {
  return Math.floor(at / 60_000) * 60_000
}

export function groupByMinute(rows: readonly FeedRow[]): FeedGroup[] {
  const out: FeedGroup[] = []
  for (const row of rows) {
    const minute = minuteOf(row.at)
    const last = out[out.length - 1]
    if (last && last.minute === minute) last.rows.push(row)
    else out.push({ minute, rows: [row] })
  }
  return out
}

export function facets(rows: readonly FeedRow[]): { projects: string[]; agents: FeedAgent[] } {
  const projects = new Set<string>()
  const agents = new Set<FeedAgent>()
  for (const r of rows) {
    if (r.project) projects.add(r.project)
    agents.add(r.agent)
  }
  return { projects: [...projects].sort((a, b) => a.localeCompare(b)), agents: [...agents].sort() }
}

export function countByChip(rows: readonly FeedRow[]): Record<FeedChip, number> {
  const out: Record<FeedChip, number> = { all: rows.length, waiting: 0, done: 0, error: 0 }
  for (const r of rows) {
    if (r.kind === 'asked') out.waiting++
    else if (r.kind === 'done') out.done++
    else if (r.kind === 'error') out.error++
  }
  return out
}

export function pinText(row: FeedRow, kindLabel: string): string {
  const head = [row.project, kindLabel].filter(Boolean).join(': ')
  const tail = row.kind === 'edit' ? row.paths.slice(0, 3).map((p) => baseName(p)).join(', ') : row.label
  const text = (tail ? `${head}: ${tail}` : head).replace(/\s+/g, ' ').trim()
  return text.length > 200 ? `${text.slice(0, 199)}…` : text
}
