import type { gen } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'

export type BoardResult = gen.ReleaseBoard | gen.ReleaseFailure
export type BumpResult = gen.ReleaseBump | gen.ReleaseFailure
export type StepId = 'check' | 'bump' | 'build' | 'send'
export type StepState = 'done' | 'ready' | 'wait' | 'warn' | 'fail'
export type Tone = 'ok' | 'warn' | 'fail' | 'idle' | 'none'

interface BoardBridge {
  releaseBoard?: (req: { root: string }) => Promise<BoardResult>
  releaseBumpPlan?: (req: { root: string; app: string }) => Promise<BumpResult>
  releaseBumpApply?: (req: { root: string; app: string; from: gen.BoardVersion }) => Promise<BumpResult>
}

const bridge = desktop as unknown as BoardBridge | undefined
const UNAVAILABLE: gen.ReleaseFailure = { ok: false, error: 'unavailable' }

export const hasBoard = typeof bridge?.releaseBoard === 'function'

export const loadBoard = (root: string): Promise<BoardResult> => bridge?.releaseBoard?.({ root }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

export const planBump = (root: string, app: string): Promise<BumpResult> => bridge?.releaseBumpPlan?.({ root, app }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

export const applyBump = (root: string, app: string, from: gen.BoardVersion): Promise<BumpResult> =>
  bridge?.releaseBumpApply?.({ root, app, from }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

export const isFailure = (r: { ok: boolean } | null | undefined): r is gen.ReleaseFailure => !!r && r.ok === false

export const STEP_IDS: readonly StepId[] = ['check', 'bump', 'build', 'send']

export function stepState(app: gen.BoardApp, id: StepId): StepState {
  const s = app.steps.find((x) => x.id === id)?.state
  return s === 'done' || s === 'ready' || s === 'wait' || s === 'warn' || s === 'fail' ? s : 'wait'
}

export const stateTone = (s: StepState): Tone => (s === 'done' ? 'ok' : s === 'warn' ? 'warn' : s === 'fail' ? 'fail' : s === 'ready' ? 'idle' : 'none')

export const TONE_CLASS: Record<Tone, string> = { ok: 'text-st-done', warn: 'text-warning', fail: 'text-st-error', idle: 'text-ink', none: 'text-ink-faint' }

export function buildTone(b: gen.BoardBuild | null): Tone {
  if (!b) return 'none'
  if (b.status === 'fail' && !b.skipped) return 'fail'
  return b.status === 'warn' ? 'warn' : b.status === 'ok' || b.skipped ? 'ok' : 'idle'
}

export const preflightTone = (p: gen.BoardPreflight): Tone => (p.fail > 0 ? 'fail' : p.warn > 0 ? 'warn' : 'ok')

export function qaTone(c: gen.BoardChecklist | null): Tone {
  if (!c?.exists || !c.lastRun) return 'none'
  if (c.lastRun.fails > 0) return 'fail'
  return c.lastRun.checked < c.lastRun.total ? 'warn' : 'ok'
}

export function scnTone(s: gen.BoardScenarios | null): Tone {
  if (!s || s.count === 0) return 'none'
  if (!s.last) return s.broken > 0 ? 'warn' : 'idle'
  return s.last.failed > 0 ? 'fail' : s.broken > 0 || s.last.stopped ? 'warn' : 'ok'
}

export function caseTone(c: gen.BoardCases | null): Tone {
  if (!c?.latest) return 'none'
  return c.latest.crashes > 0 ? 'fail' : 'ok'
}

export function crashTone(c: gen.BoardCrash | null): Tone {
  if (!c || (c.sigs === 0 && c.live === 0)) return 'none'
  return c.sigs > 0 ? 'fail' : 'ok'
}

export function versionText(v: gen.BoardVersion | null | undefined): string {
  if (!v?.name && (v?.code === null || v?.code === undefined)) return ''
  if (!v?.name) return String(v?.code)
  return v.code === null || v.code === undefined ? v.name : `${v.name}+${v.code}`
}

export function commitGroups(git: gen.BoardGit): { kind: 'feat' | 'fix' | 'other'; items: gen.BoardCommit[] }[] {
  return (['feat', 'fix', 'other'] as const).map((kind) => ({ kind, items: git.commits.filter((c) => (kind === 'other' ? c.kind !== 'feat' && c.kind !== 'fix' : c.kind === kind)) })).filter((g) => g.items.length > 0)
}
