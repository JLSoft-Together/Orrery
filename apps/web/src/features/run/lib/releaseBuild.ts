import type { PreflightRow, PreflightStatus, ReleaseArtifact, ReleaseBuildApp, ReleaseBuildPlan, ReleaseFileInfoResult, ReleaseVariant, RunSession } from '@ccm/shared'
import { isRunLive } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'
import { fmtSize } from '../../devices/lib/apkSize'

interface ReleaseBuildBridge {
  releaseBuildPlan?: (root: string) => Promise<ReleaseBuildPlan>
  releaseBuildStart?: (req: { root: string; app: string; variant: ReleaseVariant; artifact: ReleaseArtifact }) => Promise<unknown>
  releaseBuildInfo?: (req: { root: string; path: string }) => Promise<ReleaseFileInfoResult>
}

const bridge = desktop as unknown as ReleaseBuildBridge | undefined
const UNAVAILABLE = { ok: false, error: 'unavailable' } as const

export const hasReleaseBuild = typeof bridge?.releaseBuildPlan === 'function'

export const loadPlan = (root: string): Promise<ReleaseBuildPlan> => bridge?.releaseBuildPlan?.(root).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

export type StartResult = { ok: true; sessionId: string | null } | { ok: false; code: string; detail?: string }

export function parseStart(raw: unknown): StartResult {
  if (typeof raw !== 'object' || raw === null) return { ok: false, code: 'unavailable' }
  const r = raw as { ok?: unknown; sessionId?: unknown; error?: unknown }
  if (r.ok === true) return { ok: true, sessionId: typeof r.sessionId === 'string' ? r.sessionId : null }
  if (typeof r.error === 'string') return { ok: false, code: r.error }
  const e = r.error as { code?: unknown; detail?: unknown } | undefined
  return { ok: false, code: typeof e?.code === 'string' ? e.code : 'unavailable', ...(typeof e?.detail === 'string' ? { detail: e.detail } : {}) }
}

export async function startBuild(req: { root: string; app: string; variant: ReleaseVariant; artifact: ReleaseArtifact }): Promise<StartResult> {
  return parseStart(await (bridge?.releaseBuildStart?.(req).catch(() => null) ?? null))
}

export const fileInfo = (root: string, path: string): Promise<ReleaseFileInfoResult> => bridge?.releaseBuildInfo?.({ root, path }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

export const canBuild = (app: ReleaseBuildApp | null | undefined, variant: ReleaseVariant): boolean => !!app && app.green && app.variants.includes(variant)

export const blockers = (app: ReleaseBuildApp): PreflightRow[] => app.rows.filter((r) => r.status === 'fail')

export const rowTone = (s: PreflightStatus): string => (s === 'fail' ? 'text-st-error' : s === 'warn' ? 'text-warning' : 'text-st-done')

export function rowParams(row: PreflightRow): Record<string, string | number> {
  const out: Record<string, string | number> = {}
  for (const [k, v] of Object.entries(row.params ?? {})) if (typeof v === 'string' || typeof v === 'number') out[k] = v
  out.file = row.file ? row.file.split(/[\\/]/).pop() ?? '' : ''
  return out
}

export function deltaText(delta: number | null | undefined, locale: string): string {
  if (delta === null || delta === undefined) return ''
  if (delta === 0) return '0'
  return `${delta > 0 ? '+' : '-'}${fmtSize(Math.abs(delta), locale)}`
}

export const isReleaseSession = (s: RunSession | null | undefined): boolean => !!s && (s as { release?: unknown }).release === true

export const liveRelease = (sessions: readonly RunSession[]): RunSession | null => sessions.find((s) => isReleaseSession(s) && isRunLive(s.state)) ?? null

export const lastRelease = (sessions: readonly RunSession[]): RunSession | null => sessions.find((s) => isReleaseSession(s)) ?? null

export const versionLabel = (v: { name: string | null; code: number | string | null } | null | undefined): string => (v?.name ? `${v.name}${v.code !== null && v.code !== undefined ? ` (${v.code})` : ''}` : '')
