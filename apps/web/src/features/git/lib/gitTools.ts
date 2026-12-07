import { desktop } from '../../../core/lib/desktop'

export interface GhIssueRow {
  number: number
  title: string
  labels: string[]
  updatedAt?: string | null
  author?: string | null
  url: string | null
}

export interface GhIssue {
  number: number
  title: string
  body: string
  cut: boolean
  labels: string[]
  state?: string | null
  url: string | null
}

export type GhIssueError = 'gh.login' | 'gh.missing' | 'no-remote' | 'gh.notFound' | 'gh.issuesOff' | 'gh.failed' | 'timeout' | 'denied' | 'invalid'

export type GhIssueFail = { ok: false; error: GhIssueError; detail?: string }
export type GhIssueList = { ok: true; issues: GhIssueRow[] } | GhIssueFail
export type GhIssueView = { ok: true; issue: GhIssue } | GhIssueFail

export type SweepReason = 'missing' | 'locked' | 'base' | 'notMerged' | 'dirty' | 'unknown' | 'link' | 'tooBig' | 'open' | 'recent'

export interface SweepRow {
  root: string
  path: string
  branch: string | null
  base: string | null
  mergedInto: string | null
  clean: boolean | null
  lastCommit: { sha: string; at: number; subject: string } | null
  lastSession: number | null
  idleDays: number | null
  eligible: boolean
  reasons: SweepReason[]
}

export interface SweepRepo {
  root: string
  base: string | null
  worktrees: SweepRow[]
}

export type SweepScan = { ok: true; repos: SweepRepo[]; idleDays: number } | { ok: false; error: string }
export interface SweepResultRow {
  path: string
  removed: boolean
  branch?: 'deleted' | 'kept' | 'none'
  error?: string
  detail?: string
}
export type SweepRemove = { ok: true; results: SweepResultRow[]; skipped: Array<{ path: string; reasons: SweepReason[] }> } | { ok: false; error: string }

export interface SweepActivity {
  sessions: Array<{ cwd: string; at: number }>
  busy: string[]
}

interface GitToolsBridge {
  ghIssues?: (req: { op: 'list' | 'view'; root: string; number?: number }) => Promise<unknown>
  wtSweep?: (req: { op: 'scan' | 'remove'; roots?: string[]; paths?: string[] } & SweepActivity) => Promise<unknown>
}

const bridge = desktop as unknown as GitToolsBridge | undefined

export const hasGhIssues = typeof bridge?.ghIssues === 'function'
export const hasWtSweep = typeof bridge?.wtSweep === 'function'

const fail = <T>(error: string): Promise<T> => Promise.resolve({ ok: false, error } as T)

export const ghIssueList = (root: string): Promise<GhIssueList> => (bridge?.ghIssues?.({ op: 'list', root }) as Promise<GhIssueList> | undefined) ?? fail('denied')
export const ghIssueView = (root: string, number: number): Promise<GhIssueView> => (bridge?.ghIssues?.({ op: 'view', root, number }) as Promise<GhIssueView> | undefined) ?? fail('denied')
export const wtSweepScan = (roots: string[], act: SweepActivity): Promise<SweepScan> => (bridge?.wtSweep?.({ op: 'scan', roots, ...act }) as Promise<SweepScan> | undefined) ?? fail('denied')
export const wtSweepRemove = (paths: string[], act: SweepActivity): Promise<SweepRemove> => (bridge?.wtSweep?.({ op: 'remove', paths, ...act }) as Promise<SweepRemove> | undefined) ?? fail('denied')

const ISSUE_ERRORS = new Set(['gh_login', 'gh_missing', 'no_remote', 'gh_notFound', 'gh_issuesOff', 'gh_failed', 'timeout', 'denied', 'invalid'])

export function issueErrKey(code: string | undefined): string {
  const k = (code ?? '').replace(/[.-]/g, '_')
  return ISSUE_ERRORS.has(k) ? k : 'gh_failed'
}

const WT_ERRORS = new Set(['branch', 'exists', 'git', 'busy'])

export const wtErrKey = (code: string | undefined): string => (code && WT_ERRORS.has(code) ? code : 'other')

const SLUG_MAX = 40
const PROMPT_BODY_MAX = 4000

export function slugOf(title: string): string {
  const ascii = title
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/[đĐ]/g, 'd')
    .toLowerCase()
  const slug = ascii.replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '')
  return slug.slice(0, SLUG_MAX).replace(/-+$/g, '')
}

export function issueBranch(issue: Pick<GhIssueRow, 'number' | 'title' | 'labels'>): string {
  const bug = issue.labels.some((l) => /bug|fix|defect|regression/i.test(l))
  const slug = slugOf(issue.title)
  return `${bug ? 'fix' : 'feat'}/${issue.number}${slug ? `-${slug}` : ''}`
}

export function cutBody(body: string, max = PROMPT_BODY_MAX): { text: string; cut: boolean } {
  const text = body.trim()
  if (text.length <= max) return { text, cut: false }
  return { text: `${text.slice(0, max).trimEnd()}\n...`, cut: true }
}

export interface PromptWords {
  head: string
  untrusted: string
  cut: string
}

export function issuePrompt(issue: GhIssue, words: PromptWords): string {
  const body = cutBody(issue.body)
  const parts = [words.head]
  if (issue.url) parts.push(issue.url)
  if (body.text) parts.push('', words.untrusted, '<<<', body.text, '>>>')
  if (body.cut || issue.cut) parts.push(words.cut)
  return parts.join('\n')
}

const norm = (p: string): string => p.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase()

export function sweepSessions(records: ReadonlyArray<{ cwd?: string; endedAt?: string; startedAt?: string }>, live: ReadonlyArray<string>, now: number): SweepActivity['sessions'] {
  const best = new Map<string, { cwd: string; at: number }>()
  const put = (cwd: string, at: number): void => {
    const k = norm(cwd)
    const old = best.get(k)
    if (!old || old.at < at) best.set(k, { cwd, at })
  }
  for (const r of records) {
    const at = Date.parse(r.endedAt ?? r.startedAt ?? '')
    if (r.cwd && Number.isFinite(at)) put(r.cwd, at)
  }
  for (const cwd of live) if (cwd) put(cwd, now)
  return [...best.values()].slice(0, 5000)
}

export const sweepEligible = (repos: readonly SweepRepo[]): SweepRow[] => repos.flatMap((r) => r.worktrees.filter((w) => w.eligible))

export const daysSince = (at: number | null | undefined, now: number): number | null => (at ? Math.max(0, Math.floor((now - at) / 86_400_000)) : null)
