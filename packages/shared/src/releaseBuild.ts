export type PreflightId = 'keystore' | 'googleServices' | 'admobTest' | 'version'
export type PreflightStatus = 'ok' | 'warn' | 'fail'
export type ReleaseVariant = 'release' | 'noAds'
export type ReleaseArtifact = 'apk' | 'aab'

export interface PreflightRow {
  id: PreflightId
  status: PreflightStatus
  detail: string
  file: string | null
  line: number | null
  params: { name?: string; code?: number; prev?: number | string; raw?: string; store?: string; id?: string }
}

export interface ReleaseBuildApp {
  kind: 'flutter' | 'android'
  dir: string
  name: string
  version: { code: number | null; name: string | null }
  variants: ReleaseVariant[]
  noAds: { name: string; flavor: boolean } | null
  rows: PreflightRow[]
  green: boolean
}

export type ReleaseBuildError = 'invalid' | 'denied' | 'no-app' | 'preflight' | 'variant' | 'unavailable'

export type ReleaseBuildPlan = { ok: true; root: string; apps: ReleaseBuildApp[]; at: number } | { ok: false; error: ReleaseBuildError }

export interface ReleaseFileInfo {
  ok: true
  path: string
  name: string
  kind: ReleaseArtifact
  size: number
  sha256: string | null
  applicationId: string | null
  versionName: string | null
  versionCode: string | null
  prev: { name: string; versionName: string | null; fileSize: number; at: number } | null
  delta: number | null
}

export type ReleaseFileInfoResult = ReleaseFileInfo | { ok: false; error: string }

export type ReleaseSendTarget = 'telegram' | 'usb' | 'phone'
export type ReleaseSendResult = { ok: true; to: ReleaseSendTarget; topic?: string; uploading?: boolean; linkOnly?: boolean; sent?: number } | { ok: false; error: string }

export type ReviewStatus = 'uploaded' | 'inReview' | 'approved' | 'rejected'
export const REVIEW_STATUSES: readonly ReviewStatus[] = ['uploaded', 'inReview', 'approved', 'rejected']

export interface ReviewItem {
  app: string
  version: string
  status: ReviewStatus
  since: number
  at: number
  source: 'manual'
}

export type ReviewListResult = { ok: true; items: ReviewItem[] } | { ok: false; error: string }

export type QaTag = 'ads' | 'iap'
export type QaMark = 'pass' | 'fail' | 'skip'

export interface QaItem {
  id: string
  screen: string
  step: string
  expect: string
  tag: QaTag | null
}

export type QaLoadResult = { ok: true; exists: boolean; source: 'json' | 'md' | 'template'; file: string; items: QaItem[] } | { ok: false; error: string; file?: string }

export interface QaResult {
  mark: QaMark
  note?: string
  shot?: string | null
}

export type QaFailResult = { ok: true; line: string; shot: string | null; todo: string | null; shotTried: boolean } | { ok: false; error: string }
export type QaExportResult = { ok: true; file: string; fails: number; checked: number; total: number } | { ok: false; error: string }
