import type { QaExportResult, QaFailResult, QaItem, QaLoadResult, QaMark, QaResult } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'
import { dirKey } from '../../../core/stores/favorites'

interface QaBridge {
  qaChecklistLoad?: (req: { root: string; lang: string }) => Promise<QaLoadResult>
  qaChecklistCreate?: (req: { root: string; lang: string }) => Promise<QaLoadResult>
  qaFail?: (req: { root: string; stamp: string; device: string | null; item: QaItem; note: string }) => Promise<QaFailResult>
  qaExport?: (req: { root: string; stamp: string; build: string; when: string; lang: string; results: Record<string, QaResult> }) => Promise<QaExportResult>
}

const bridge = desktop as unknown as QaBridge | undefined
const UNAVAILABLE = { ok: false as const, error: 'unavailable' }
export const QA_KEY = 'ccm.qa.session'

export const hasQa = typeof bridge?.qaChecklistLoad === 'function'
export const loadChecklist = (root: string, lang: string): Promise<QaLoadResult> => bridge?.qaChecklistLoad?.({ root, lang }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)
export const createChecklist = (root: string, lang: string): Promise<QaLoadResult> => bridge?.qaChecklistCreate?.({ root, lang }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)
export const reportFail = (req: { root: string; stamp: string; device: string | null; item: QaItem; note: string }): Promise<QaFailResult> => bridge?.qaFail?.(req).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)
export const exportQa = (req: { root: string; stamp: string; build: string; when: string; lang: string; results: Record<string, QaResult> }): Promise<QaExportResult> =>
  bridge?.qaExport?.(req).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

const pad = (n: number): string => String(n).padStart(2, '0')

export const stampOf = (d: Date): string => `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}-${pad(d.getHours())}${pad(d.getMinutes())}${pad(d.getSeconds())}`

export const whenOf = (d: Date): string => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`

export interface QaCounts {
  pass: number
  fail: number
  skip: number
  open: number
}

export function counts(items: readonly QaItem[], results: Record<string, QaResult>): QaCounts {
  const c: QaCounts = { pass: 0, fail: 0, skip: 0, open: 0 }
  for (const it of items) {
    const m = results[it.id]?.mark
    if (m) c[m]++
    else c.open++
  }
  return c
}

export function groupByScreen(items: readonly QaItem[]): { screen: string; items: QaItem[] }[] {
  const out: { screen: string; items: QaItem[] }[] = []
  for (const it of items) {
    const g = out.find((x) => x.screen === it.screen)
    if (g) g.items.push(it)
    else out.push({ screen: it.screen, items: [it] })
  }
  return out
}

export function mark(results: Record<string, QaResult>, id: string, m: QaMark | null, extra: Partial<QaResult> = {}): Record<string, QaResult> {
  const next = { ...results }
  if (m === null) delete next[id]
  else next[id] = { ...next[id], ...extra, mark: m }
  return next
}

export interface QaSession {
  stamp: string
  build: string
  results: Record<string, QaResult>
}

const MARKS: readonly QaMark[] = ['pass', 'fail', 'skip']

export function parseSession(raw: unknown): QaSession | null {
  if (typeof raw !== 'object' || raw === null) return null
  const r = raw as Record<string, unknown>
  if (typeof r.stamp !== 'string' || !/^\d{8}-\d{6}$/.test(r.stamp) || typeof r.build !== 'string') return null
  const results: Record<string, QaResult> = {}
  if (typeof r.results === 'object' && r.results !== null) {
    for (const [id, v] of Object.entries(r.results as Record<string, unknown>)) {
      const x = v as { mark?: unknown; note?: unknown; shot?: unknown }
      if (!MARKS.includes(x?.mark as QaMark)) continue
      results[id] = { mark: x.mark as QaMark, ...(typeof x.note === 'string' ? { note: x.note } : {}), ...(typeof x.shot === 'string' ? { shot: x.shot } : {}) }
    }
  }
  return { stamp: r.stamp, build: r.build.slice(0, 64), results }
}

const keyOf = (root: string): string => `${QA_KEY}:${dirKey(root)}`

export function loadSession(root: string): QaSession | null {
  try {
    return parseSession(JSON.parse(localStorage.getItem(keyOf(root)) ?? 'null'))
  } catch {
    return null
  }
}

export function saveSession(root: string, s: QaSession | null): void {
  try {
    if (s) localStorage.setItem(keyOf(root), JSON.stringify(s))
    else localStorage.removeItem(keyOf(root))
  } catch {
    return
  }
}
