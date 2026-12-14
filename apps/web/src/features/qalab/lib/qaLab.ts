import type { QaCase, QaCaseLive, QaCaseRow, QaLabEvent, QaLabOk, QaScnList, QaScnResult, QaScnStep, QaWatchSig, QaWatchState, RunDevice, RunLogLine, RunSession } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'

type Res<T> = Promise<({ ok: true } & T) | { ok: false; error: string; detail?: string }>

interface QaLabBridge {
  qaScnList?: (req: { root: string }) => Promise<QaScnList>
  qaScnRun?: (req: { root: string; stamp: string; device: string; label: string; flows: string[] }) => Res<{ stamp: string }>
  qaScnStop?: (req: { root: string }) => Promise<QaLabOk>
  qaScnImage?: (req: { root: string; path: string }) => Res<{ png: string }>
  qaScnExport?: (req: { root: string; stamp: string; day: string }) => Res<{ file: string }>
  qaCaseStart?: (req: { root: string; device: string; package: string; stamp: string; label: string }) => Res<{ startedAt: number; segMs: number; segsMax: number }>
  qaCaseMark?: (req: { device: string; note: string }) => Res<{ ms: number; count: number }>
  qaCaseStop?: (req: { device: string; note: string }) => Res<{ case: QaCase }>
  qaCaseCancel?: (req: { device: string }) => Promise<QaLabOk>
  qaCaseState?: () => Promise<{ ok: true; live: QaCaseLive[]; segMs: number; segsMax: number }>
  qaCaseList?: (req: { root: string }) => Res<{ dir: string; cases: QaCaseRow[] }>
  qaCaseRead?: (req: { root: string; stamp: string }) => Res<{ case: QaCase }>
  qaCaseSend?: (req: { root: string; stamp: string; caption: string }) => Promise<QaLabOk>
  qaWatchState?: () => Promise<QaWatchState>
  qaWatchSet?: (req: { device: string; on: boolean; label: string }) => Promise<QaWatchState | { ok: false; error: string }>
  qaWatchClear?: (req: { key: string | null }) => Promise<QaWatchState>
  onQaLabEvent?: (handler: (event: unknown) => void) => () => void
}

const bridge = desktop as unknown as QaLabBridge | undefined
const NONE = { ok: false as const, error: 'unavailable' }
const none = <T>(): Promise<T> => Promise.resolve(NONE as T)

export const hasQaLab = typeof bridge?.qaScnList === 'function'

export const qa = {
  scnList: (root: string) => bridge?.qaScnList?.({ root }).catch(() => NONE) ?? none<QaScnList>(),
  scnRun: (req: Parameters<NonNullable<QaLabBridge['qaScnRun']>>[0]) => bridge?.qaScnRun?.(req).catch(() => NONE) ?? none(),
  scnStop: (root: string) => bridge?.qaScnStop?.({ root }).catch(() => NONE) ?? none<QaLabOk>(),
  scnImage: (root: string, path: string) => bridge?.qaScnImage?.({ root, path }).catch(() => NONE) ?? none(),
  scnExport: (root: string, stamp: string, day: string) => bridge?.qaScnExport?.({ root, stamp, day }).catch(() => NONE) ?? none(),
  caseStart: (req: Parameters<NonNullable<QaLabBridge['qaCaseStart']>>[0]) => bridge?.qaCaseStart?.(req).catch(() => NONE) ?? none(),
  caseMark: (device: string, note: string) => bridge?.qaCaseMark?.({ device, note }).catch(() => NONE) ?? none(),
  caseStop: (device: string, note: string) => bridge?.qaCaseStop?.({ device, note }).catch(() => NONE) ?? none(),
  caseCancel: (device: string) => bridge?.qaCaseCancel?.({ device }).catch(() => NONE) ?? none<QaLabOk>(),
  caseState: () => bridge?.qaCaseState?.().catch(() => null) ?? Promise.resolve(null),
  caseList: (root: string) => bridge?.qaCaseList?.({ root }).catch(() => NONE) ?? none(),
  caseRead: (root: string, stamp: string) => bridge?.qaCaseRead?.({ root, stamp }).catch(() => NONE) ?? none(),
  caseSend: (root: string, stamp: string, caption: string) => bridge?.qaCaseSend?.({ root, stamp, caption }).catch(() => NONE) ?? none<QaLabOk>(),
  watchState: () => bridge?.qaWatchState?.().catch(() => null) ?? Promise.resolve(null),
  watchSet: (device: string, on: boolean, label: string) => bridge?.qaWatchSet?.({ device, on, label }).catch(() => NONE) ?? none(),
  watchClear: (key: string | null) => bridge?.qaWatchClear?.({ key }).catch(() => null) ?? Promise.resolve(null),
  onEvent: (handler: (e: QaLabEvent) => void): (() => void) => bridge?.onQaLabEvent?.((e) => handler(e as QaLabEvent)) ?? (() => undefined),
}

const pad = (n: number): string => String(n).padStart(2, '0')
export const stampOf = (d: Date): string => `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}-${pad(d.getHours())}${pad(d.getMinutes())}${pad(d.getSeconds())}`
export const dayOf = (d: Date): string => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`

export function clock(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000))
  return `${pad(Math.floor(s / 60))}:${pad(s % 60)}`
}

export const androidDevices = (list: readonly RunDevice[]): RunDevice[] => list.filter((d) => d.platform.startsWith('android') && d.state === 'ready')

export type StepState = 'pass' | 'fail' | 'skip' | 'wait' | 'run'

export function stepStates(ops: readonly string[], result: QaScnResult | null, running: boolean): StepState[] {
  return ops.map((_, i) => {
    const s = result?.steps.find((x) => x.i === i + 1)
    if (s) return s.ok ? 'pass' : 'fail'
    if (result) return 'skip'
    return running ? 'run' : 'wait'
  })
}

export const failedShots = (r: QaScnResult): QaScnResult['shots'] => r.shots.filter((s) => s.status === 'DIFF')

export const firstFail = (r: QaScnResult): QaScnStep | null => r.steps.find((s) => !s.ok) ?? null

export function scenarioPrompt(r: QaScnResult, device: string, mention: (path: string) => string): string {
  const out = [`QA scenario "${r.flow}" failed on ${device}:`]
  const step = firstFail(r)
  if (step) out.push(`- step ${step.i} ${step.op}${step.arg ? ` ${step.arg}` : ''}: ${step.msg ?? ''}`)
  for (const f of r.failures.filter((x): x is string => !!x).slice(0, 5)) out.push(`- ${f}`)
  for (const c of r.crashes.slice(0, 3)) out.push(`- crash [${c.kind}] ${c.text ?? ''}`)
  for (const s of failedShots(r).slice(0, 4)) {
    const files = [s.file, s.baseline, s.diff].filter((x): x is string => !!x).map(mention)
    out.push(`- screenshot ${s.name} differs ${s.ratio == null ? '' : `${(s.ratio * 100).toFixed(2)}% `}${files.join(' ')}`.trimEnd())
  }
  if (r.failShot) out.push(`- screen at failure ${mention(r.failShot)}`)
  if (r.logFile) out.push(`- log ${mention(r.logFile)}`)
  const marks = (r.logMarks ?? []).slice(-8)
  if (marks.length) out.push('Log marks:', ...marks.map((l) => `  ${l}`))
  return out.join('\n').slice(0, 4096)
}

export function casePrompt(c: QaCase, mention: (path: string) => string): string {
  const dir = c.dir ?? ''
  const sep = dir.includes('\\') ? '\\' : '/'
  const file = (name: string): string => mention(`${dir}${sep}${name}`)
  const build = c.build.versionName ? ` ${c.build.versionName}${c.build.versionCode ? ` (${c.build.versionCode})` : ''}` : ''
  const out = [`QA case ${c.stamp}: ${c.package}${build} on ${c.device.label || c.device.model || 'device'}, ${clock(c.durationMs)}.`]
  out.push(`Read ${file('case.md')} and the masked log ${file(c.logFile)}.`)
  if (c.note) out.push(`Note: ${c.note}`)
  for (const m of c.marks.slice(0, 10)) out.push(`- mark ${clock(m.ms)} ${m.note}`)
  for (const x of c.crashes.slice(0, 5)) out.push(`- crash x${x.count} ${x.head} (first at ${clock(x.firstMs)})`)
  return out.join('\n').slice(0, 4096)
}

const TAG: Record<string, string> = { android: 'AndroidRuntime', anr: 'ActivityManager', flutter: 'flutter' }

export function sigLines(sig: QaWatchSig): RunLogLine[] {
  const tag = TAG[sig.kind]
  return sig.lines.map((text): RunLogLine => ({ stream: 'logcat', text, at: sig.last, level: 'E', ...(tag ? { tag } : {}) }))
}

export function sigRoot(sig: QaWatchSig, sessions: readonly RunSession[]): string | null {
  const own = sessions.filter((s) => !!sig.package && s.appId === sig.package).sort((a, b) => (b.startedAt ?? 0) - (a.startedAt ?? 0))
  if (own[0]) return own[0].cwd
  const any = [...sessions].sort((a, b) => (b.startedAt ?? 0) - (a.startedAt ?? 0))
  return any[0]?.cwd ?? null
}

export function timelinePct(ms: number, duration: number): number {
  if (duration <= 0) return 0
  return Math.min(100, Math.max(0, (ms / duration) * 100))
}

export function newestCasePackage(sessions: readonly RunSession[], inRoot: (dir: string) => boolean): string {
  const own = sessions.filter((s) => !!s.appId && inRoot(s.cwd)).sort((a, b) => (b.startedAt ?? 0) - (a.startedAt ?? 0))
  return own[0]?.appId ?? ''
}

export const isPackage = (p: string): boolean => /^[A-Za-z][\w]*(\.[A-Za-z][\w]*)+$/.test(p) && p.length <= 200
