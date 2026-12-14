export type BuildStatus = 'ok' | 'warn' | 'fail' | 'unknown'
export type BuildCheckId = 'manifest' | 'debuggable' | 'testAds' | 'cert'
export type BuildCheckSource = 'manifest' | 'strings' | 'signature'

export interface BuildCheckRow {
  id: BuildCheckId
  source: BuildCheckSource
  status: BuildStatus
  reason: string
  params: { ids?: string[]; n?: number; sha?: string; prev?: string }
}

export interface BuildEntry {
  id: string
  key: string
  at: number
  machine: string
  path: string
  name: string
  kind: 'apk' | 'aab'
  applicationId: string | null
  versionName: string | null
  versionCode: string | null
  minSdk: string | null
  targetSdk: string | null
  debuggable: boolean | null
  permissions: string[] | null
  fileSize: number
  compressed: number
  size: number
  dexMethods: number | null
  testAds: string[] | null
  certSha: string | null
  certSubject: string | null
  certDebug: boolean
  status: BuildStatus
  checks: BuildCheckRow[]
  filesTruncated: boolean
  skipped?: boolean
}

export type BuildCheckError = 'denied' | 'invalid' | 'missing' | 'not-zip' | 'zip64' | 'too-large' | 'read-failed' | 'machine'
export type BuildFailure = { ok: false; error: BuildCheckError }

export type BuildCheckResult = { ok: true; entry: BuildEntry; skipped: boolean; blocked: boolean } | BuildFailure
export type BuildSkipResult = { ok: true; skipped: true; id: string } | BuildFailure
export type BuildHistoryResult = { ok: true; machine: string; entries: BuildEntry[] } | BuildFailure

export type BuildMetricId = 'fileSize' | 'compressed' | 'size' | 'dexMethods' | 'permissions' | 'testAds' | 'debuggable' | 'targetSdk' | 'minSdk' | 'status' | 'cert'
export type BuildTrend = 'worse' | 'better' | 'same' | 'na'

export interface BuildMetricRow {
  id: BuildMetricId
  unit: 'bytes' | 'count' | 'flag' | 'sdk' | 'status' | 'text'
  before: number | string | null
  after: number | string | null
  delta: number | null
  trend: BuildTrend
}

export interface BuildFileRow {
  name: string
  compressed: number
  size: number
}

export interface BuildManifestDiff {
  versionName: [string | null, string | null]
  versionCode: [string | null, string | null]
  applicationId: [string | null, string | null]
  permissionsAdded: string[]
  permissionsRemoved: string[]
  testAdsBefore: string[]
  testAdsAfter: string[]
}

export type BuildCompareResult =
  | {
      ok: true
      rows: BuildMetricRow[]
      manifest: BuildManifestDiff
      added: BuildFileRow[]
      removed: BuildFileRow[]
      addedCount: number
      removedCount: number
      filesPartial: boolean
      before: BuildEntry
      after: BuildEntry
    }
  | BuildFailure
