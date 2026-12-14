import { maskSecrets } from '@ccm/shared'
import { maskText } from '../../../core/lib/mask'
import { dirKey } from '../../../core/stores/favorites'
import { isInside } from './worktreeFlow'

export const MAX_SIDES = 3
export const MIN_SIDES = 2
export const TEST_STORE_KEY = 'ccm.compare.test.v1'
export const TEST_STORE_VERSION = 1
export const TEST_STORE_MAX = 40
export const TEST_CMD_MAX = 400
export const TIMEOUT_CHOICES = [5, 10, 30] as const
export const DEFAULT_TIMEOUT_MIN = 10
export const LOG_LINES = 30
export const LOG_COLS = 200

export interface WtLike {
  path: string
  branch?: string
  main: boolean
  prunable: boolean
}

export interface CmpLike {
  ok: boolean
  ahead?: number
  files?: number
  added?: number
  removed?: number
  merged?: boolean
  base?: string
}

export interface SideStat {
  files: number
  added: number
  removed: number
  ahead: number
  merged: boolean
  uncommitted: number | null
}

export type TestState = 'idle' | 'running' | 'pass' | 'fail' | 'timeout' | 'stopped' | 'lost'

export interface TestOutcome {
  state: TestState
  code: number | null
  ms: number | null
  log: string
}

export interface SideFacts {
  key: string
  stat: SideStat | null
  elapsedMs: number | null
  tokens: number | null
  costUsd: number | null
  test: TestOutcome | null
}

export type RowId = 'files' | 'lines' | 'commits' | 'uncommitted' | 'time' | 'tokens' | 'cost' | 'test'

export interface Cell {
  value: number | null
  best: boolean
}

export interface Row {
  id: RowId
  cells: Cell[]
}

export type WinReason = 'onlyPass' | 'onlyChanges' | 'smaller' | 'faster' | 'cheaper'

export interface Winner {
  key: string
  reason: WinReason
}

export interface PaneLike {
  key: string
  kind?: string
  preset: string
  agent?: string
}

const AGENTS = new Set(['claude', 'codex'])

export const isAgentPane = (p: PaneLike): boolean => (!p.kind || p.kind === 'term') && AGENTS.has(p.agent ?? p.preset)

export const comparable = (panes: readonly PaneLike[]): boolean => panes.length >= MIN_SIDES && panes.length <= MAX_SIDES && panes.every(isAgentPane)

export function worktreeOf<T extends WtLike>(dir: string | undefined, list: readonly T[]): T | null {
  if (!dir) return null
  const hits = list.filter((w) => !w.prunable && isInside(dir, w.path)).sort((a, b) => b.path.length - a.path.length)
  const hit = hits[0]
  return hit && !hit.main && hit.branch ? hit : null
}

const count = (n: unknown): number => (typeof n === 'number' && Number.isFinite(n) && n >= 0 ? Math.floor(n) : 0)

export function sideStat(cmp: CmpLike | null | undefined, uncommitted: number | null): SideStat | null {
  if (!cmp?.ok) return null
  return {
    files: count(cmp.files),
    added: count(cmp.added),
    removed: count(cmp.removed),
    ahead: count(cmp.ahead),
    merged: cmp.merged === true,
    uncommitted: uncommitted === null ? null : count(uncommitted),
  }
}

const ts = (iso: string | undefined): number | null => {
  if (!iso) return null
  const n = Date.parse(iso)
  return Number.isFinite(n) ? n : null
}

export function elapsedOf(startedAt: string | undefined, endAt: string | undefined): number | null {
  const a = ts(startedAt)
  const b = ts(endAt)
  return a === null || b === null || b < a ? null : b - a
}

export interface TokenLike {
  totalTokens?: number
  inputTokens?: number
  outputTokens?: number
}

export function sumTokens(agents: readonly TokenLike[] | undefined): number | null {
  let any = false
  let total = 0
  for (const a of agents ?? []) {
    if (a.totalTokens === undefined) continue
    any = true
    total += count(a.inputTokens) + count(a.outputTokens)
  }
  return any ? total : null
}

export const costOf = (n: number | undefined): number | null => (typeof n === 'number' && Number.isFinite(n) && n >= 0 ? n : null)

const lines = (s: SideStat | null): number | null => (s ? s.added + s.removed : null)

function lowestBest(values: (number | null)[]): Cell[] {
  const known = values.filter((v): v is number => v !== null)
  const min = known.length > 1 ? Math.min(...known) : null
  const unique = min !== null && known.filter((v) => v === min).length === 1
  return values.map((value) => ({ value, best: unique && value === min }))
}

const plain = (values: (number | null)[]): Cell[] => values.map((value) => ({ value, best: false }))

const testValue = (t: TestOutcome | null): number | null => (t && (t.state === 'pass' || t.state === 'fail') ? (t.state === 'pass' ? 1 : 0) : null)

export function buildRows(sides: readonly SideFacts[]): Row[] {
  const tests = sides.map((s) => testValue(s.test))
  const passCount = tests.filter((v) => v === 1).length
  return [
    { id: 'files', cells: plain(sides.map((s) => s.stat?.files ?? null)) },
    { id: 'lines', cells: plain(sides.map((s) => lines(s.stat))) },
    { id: 'commits', cells: plain(sides.map((s) => s.stat?.ahead ?? null)) },
    { id: 'uncommitted', cells: plain(sides.map((s) => s.stat?.uncommitted ?? null)) },
    { id: 'time', cells: lowestBest(sides.map((s) => s.elapsedMs)) },
    { id: 'tokens', cells: lowestBest(sides.map((s) => s.tokens)) },
    { id: 'cost', cells: lowestBest(sides.map((s) => s.costUsd)) },
    { id: 'test', cells: tests.map((value) => ({ value, best: value === 1 && passCount < sides.length })) },
  ]
}

const hasChanges = (s: SideFacts): boolean => !!s.stat && (s.stat.ahead > 0 || (s.stat.uncommitted ?? 0) > 0)

type Metric = { reason: WinReason; of: (s: SideFacts) => number | null }

const METRICS: Metric[] = [
  { reason: 'smaller', of: (s) => lines(s.stat) },
  { reason: 'faster', of: (s) => s.elapsedMs },
  { reason: 'cheaper', of: (s) => s.costUsd },
]

export function pickWinner(sides: readonly SideFacts[]): Winner | null {
  const changed = sides.filter(hasChanges)
  if (!changed.length) return null
  const tested = sides.some((s) => testValue(s.test) !== null)
  let pool = changed
  if (tested) {
    pool = changed.filter((s) => testValue(s.test) === 1)
    if (!pool.length) return null
    if (pool.length === 1) return { key: pool[0]!.key, reason: changed.length > 1 ? 'onlyPass' : 'onlyChanges' }
  } else if (pool.length === 1) return { key: pool[0]!.key, reason: 'onlyChanges' }
  for (const m of METRICS) {
    const vals = pool.map((s) => ({ s, v: m.of(s) }))
    if (vals.some((x) => x.v === null)) continue
    const min = Math.min(...vals.map((x) => x.v as number))
    const top = vals.filter((x) => x.v === min)
    if (top.length === 1) return { key: top[0]!.s.key, reason: m.reason }
    pool = top.map((x) => x.s)
  }
  return null
}

const CONTROL = /[\u0000-\u0008\u000b-\u001f\u007f]/g

export function trimLog(text: string, n = LOG_LINES, cols = LOG_COLS): string {
  const rows = text.replace(/\r\n?/g, '\n').split('\n')
  let end = rows.length
  while (end > 0 && !rows[end - 1]!.trim()) end--
  return rows
    .slice(Math.max(0, end - n), end)
    .map((l) => maskSecrets(maskText(l.replace(CONTROL, '').replace(/\s+$/, '').slice(0, cols)), '', ''))
    .join('\n')
}

export function testOutcome(res: { code: number; ms?: number } | null, why: 'done' | 'timeout' | 'stopped', startedMs: number, nowMs: number, log: string): TestOutcome {
  const ms = res?.ms ?? Math.max(0, nowMs - startedMs)
  if (why === 'timeout') return { state: 'timeout', code: null, ms, log }
  if (why === 'stopped') return { state: 'stopped', code: res?.code ?? null, ms, log }
  if (!res) return { state: 'lost', code: null, ms, log }
  return { state: res.code === 0 ? 'pass' : 'fail', code: res.code, ms, log }
}

export interface TestPref {
  cmd: string
  timeoutMin: number
}

interface TestStore {
  v: number
  map: Record<string, TestPref & { at: number }>
}

function readStore(raw: string | null): TestStore {
  try {
    const parsed = raw ? (JSON.parse(raw) as Partial<TestStore>) : null
    if (parsed && parsed.v === TEST_STORE_VERSION && parsed.map && typeof parsed.map === 'object') return { v: TEST_STORE_VERSION, map: parsed.map }
  } catch {
    return { v: TEST_STORE_VERSION, map: {} }
  }
  return { v: TEST_STORE_VERSION, map: {} }
}

const cleanTimeout = (n: unknown): number => ((TIMEOUT_CHOICES as readonly number[]).includes(n as number) ? (n as number) : DEFAULT_TIMEOUT_MIN)

export const cleanCmd = (cmd: string): string => cmd.replace(/[\r\n]+/g, ' ').trim().slice(0, TEST_CMD_MAX)

export function readTestPref(raw: string | null, repo: string): TestPref {
  const hit = readStore(raw).map[dirKey(repo)]
  return { cmd: typeof hit?.cmd === 'string' ? cleanCmd(hit.cmd) : '', timeoutMin: cleanTimeout(hit?.timeoutMin) }
}

export function writeTestPref(raw: string | null, repo: string, pref: TestPref, at: number): string {
  const store = readStore(raw)
  store.map[dirKey(repo)] = { cmd: cleanCmd(pref.cmd), timeoutMin: cleanTimeout(pref.timeoutMin), at }
  const keep = Object.entries(store.map)
    .sort((a, b) => (b[1].at ?? 0) - (a[1].at ?? 0))
    .slice(0, TEST_STORE_MAX)
  return JSON.stringify({ v: TEST_STORE_VERSION, map: Object.fromEntries(keep) })
}

export const sideLetter = (i: number): string => String.fromCharCode(65 + i)

export function spanText(ms: number): string {
  let s = Math.max(0, Math.floor(ms / 1000))
  const h = Math.floor(s / 3600)
  s -= h * 3600
  const m = Math.floor(s / 60)
  s -= m * 60
  if (h > 0) return `${h}h ${String(m).padStart(2, '0')}m`
  if (m > 0) return `${m}m ${String(s).padStart(2, '0')}s`
  return `${s}s`
}
