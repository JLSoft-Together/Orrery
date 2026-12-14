export interface QaScenario {
  flow: string
  file: string
  name: string | null
  package: string | null
  ops: string[]
  error: string | null
}

export interface QaScnStep {
  i: number
  op: string
  arg: string
  ok: boolean
  msg: string | null
  ms: number | null
}

export interface QaScnShot {
  name: string
  file: string | null
  baseline: string | null
  diff: string | null
  status: string
  ratio: number | null
}

export interface QaScnResult {
  flow: string
  name?: string | null
  ok: boolean
  error?: string
  steps: QaScnStep[]
  shots: QaScnShot[]
  crashes: { kind: string; text: string | null }[]
  failures: (string | null)[]
  failShot?: string | null
  logFile?: string | null
  logMarks?: string[]
}

export interface QaScnSummary {
  stamp: string
  device: string
  flows: QaScnResult[]
  stopped: boolean
}

export type QaScnList =
  | { ok: true; dir: string; scenarios: QaScenario[]; runner: boolean; node: boolean; running: boolean; last: QaScnSummary | null }
  | { ok: false; error: string }

export type QaLabOk = { ok: true } | { ok: false; error: string; detail?: string }

export type QaLabEvent =
  | { kind: 'scenario'; root: string; type: 'flow-start'; flow: string; stamp: string }
  | { kind: 'scenario'; root: string; type: 'flow-done'; flow: string; stamp: string; result: QaScnResult }
  | { kind: 'scenario'; root: string; type: 'end'; stamp: string; summary: QaScnSummary }
  | { kind: 'case'; type: 'case-start' | 'case-end' | 'case-video-lost' | 'case-video-full'; device: string; root?: string; cancelled?: boolean }
  | { kind: 'watch'; type: 'state' | 'crash' | 'stopped'; state: QaWatchState; device?: string; keys?: string[] }

export interface QaCaseMark {
  ms: number
  note: string
}

export interface QaCaseCrash {
  key: string
  kind: string
  exception: string
  head: string
  top: string[]
  count: number
  firstMs: number
  times: number[]
  own: boolean | null
  lines: string[]
}

export interface QaTimelineItem {
  type: 'mark' | 'crash'
  ms: number
  label: string | null
  key?: string
}

export interface QaCase {
  stamp: string
  package: string
  startedAt: number
  endedAt: number
  durationMs: number
  device: { label: string; model: string | null; android: string | null }
  build: { versionName: string | null; versionCode: string | null }
  videos: string[]
  segMs: number
  marks: QaCaseMark[]
  crashes: QaCaseCrash[]
  timeline: QaTimelineItem[]
  jank: { total: number; janky: number; jankyPct: number; p50?: number | null; p90?: number | null } | null
  note: string
  logFile: string
  logLines: number
  logTruncated: boolean
  dir?: string
}

export interface QaCaseLive {
  device: string
  root: string
  package: string
  stamp: string
  startedAt: number
  marks: QaCaseMark[]
  segments: number
}

export interface QaCaseRow {
  stamp: string
  package: string
  startedAt: number
  durationMs: number
  crashes: number
  marks: number
  device: string
}

export interface QaWatchSig {
  key: string
  kind: string
  exception: string
  package: string | null
  top: string[]
  lines: string[]
  count: number
  devices: string[]
  first: number
  last: number
}

export interface QaWatchState {
  ok: true
  live: { device: string; label: string; since: number }[]
  sigs: QaWatchSig[]
  max: number
}
