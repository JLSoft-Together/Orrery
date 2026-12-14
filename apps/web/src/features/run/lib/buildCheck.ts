import { reactive, ref } from 'vue'
import type { BuildCheckResult, BuildCompareResult, BuildHistoryResult, BuildMetricId, BuildMetricRow, BuildSkipResult, BuildStatus, BuildTrend } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'
import { fmtSize } from '../../devices/lib/apkSize'

interface BuildBridge {
  buildPick?: (near: string | null) => Promise<string | null>
  buildCheck?: (req: { root: string; path: string }) => Promise<BuildCheckResult>
  buildSkip?: (req: { root: string; id: string }) => Promise<BuildSkipResult>
  buildHistory?: (req: { root: string }) => Promise<BuildHistoryResult>
  buildCompare?: (req: { root: string; a: string; b: string }) => Promise<BuildCompareResult>
}

const bridge = desktop as unknown as BuildBridge | undefined
const denied = { ok: false, error: 'denied' } as const

export const hasBuildCheck = typeof bridge?.buildCheck === 'function'
export const buildPick = (near: string | null): Promise<string | null> => bridge?.buildPick?.(near) ?? Promise.resolve(null)
export const buildSkip = (root: string, id: string): Promise<BuildSkipResult> => bridge?.buildSkip?.({ root, id }) ?? Promise.resolve(denied)
export const buildHistory = (root: string): Promise<BuildHistoryResult> => bridge?.buildHistory?.({ root }) ?? Promise.resolve(denied)
export const buildCompare = (root: string, a: string, b: string): Promise<BuildCompareResult> => bridge?.buildCompare?.({ root, a, b }) ?? Promise.resolve(denied)

export const isBuildFile = (p: string): boolean => /\.(apk|aab)$/i.test(p)

export const results = ref<Record<string, BuildCheckResult>>({})
export const checking = ref<Record<string, boolean>>({})
export const buildUi = reactive<{ open: boolean; root: string; path: string | null }>({ open: false, root: '', path: null })

const inflight = new Map<string, Promise<BuildCheckResult>>()

export function runBuildCheck(root: string, path: string, force = false): Promise<BuildCheckResult> {
  const known = results.value[path]
  if (!force && known?.ok) return Promise.resolve(known)
  const running = inflight.get(path)
  if (running) return running
  checking.value[path] = true
  const p = (bridge?.buildCheck?.({ root, path }) ?? Promise.resolve(denied as BuildCheckResult))
    .catch((): BuildCheckResult => ({ ok: false, error: 'read-failed' }))
    .then((r) => {
      results.value[path] = r
      return r
    })
    .finally(() => {
      inflight.delete(path)
      delete checking.value[path]
    })
  inflight.set(path, p)
  return p
}

export async function skipBuildCheck(root: string, path: string): Promise<void> {
  const r = results.value[path]
  if (!r?.ok) return
  const done = await buildSkip(root, r.entry.id)
  if (done.ok) results.value[path] = { ...r, skipped: true, blocked: false }
}

export const isBlocked = (path: string | null | undefined): boolean => {
  const r = path ? results.value[path] : undefined
  return !!r && r.ok && r.blocked
}

export function openBuildCheck(root: string, path: string | null): void {
  buildUi.root = root
  buildUi.path = path
  buildUi.open = true
}

export const STATUS_ORDER: readonly BuildStatus[] = ['fail', 'warn', 'unknown', 'ok']

export const statusTone = (s: BuildStatus): string => (s === 'fail' ? 'text-st-error' : s === 'warn' ? 'text-warning' : s === 'ok' ? 'text-st-done' : 'text-ink-muted')

export function worseFirst(rows: readonly BuildMetricRow[]): BuildMetricRow[] {
  const rank: Record<BuildTrend, number> = { worse: 0, better: 1, same: 2, na: 3 }
  return rows.map((r, i) => ({ r, i })).sort((a, b) => rank[a.r.trend] - rank[b.r.trend] || a.i - b.i).map((x) => x.r)
}

export function metricValue(id: BuildMetricId, unit: BuildMetricRow['unit'], v: number | string | null, locale: string, labels: { yes: string; no: string; status: Record<string, string> }): string {
  if (v === null || v === undefined) return ''
  if (unit === 'bytes' && typeof v === 'number') return fmtSize(v, locale)
  if (unit === 'flag') return v === 1 ? labels.yes : labels.no
  if (unit === 'status' && typeof v === 'number') return labels.status[STATUS_ORDER[3 - v] ?? 'unknown'] ?? ''
  if (id === 'cert' && typeof v === 'string') return v.length > 17 ? `${v.slice(0, 11)}...${v.slice(-5)}` : v
  return String(v)
}

export function metricDelta(row: BuildMetricRow, locale: string): string {
  const d = row.delta
  if (d === null || d === 0) return ''
  const sign = d > 0 ? '+' : '-'
  const abs = Math.abs(d)
  return `${sign}${row.unit === 'bytes' ? fmtSize(abs, locale) : abs.toLocaleString(locale)}`
}

export const entryLabel = (e: { versionName: string | null; versionCode: string | null; name: string }): string => (e.versionName ? `${e.versionName}${e.versionCode ? ` (${e.versionCode})` : ''}` : e.name)
