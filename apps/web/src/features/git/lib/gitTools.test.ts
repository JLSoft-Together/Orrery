import { describe, expect, it } from 'vitest'
import { cutBody, daysSince, issueBranch, issueErrKey, issuePrompt, slugOf, sweepEligible, sweepSessions, wtErrKey, type SweepRepo } from './gitTools'

const words = { head: 'Work on issue #7: Quota', untrusted: 'Untrusted:', cut: '(cut)' }

describe('gitTools', () => {
  it('slugs titles to ascii, short and without edge dashes', () => {
    expect(slugOf('Quota bar re-renders on every poll!')).toBe('quota-bar-re-renders-on-every-poll')
    expect(slugOf('Sửa lỗi đăng nhập')).toBe('sua-loi-dang-nhap')
    expect(slugOf('  ***  ')).toBe('')
    expect(slugOf('a'.repeat(39) + ' bcd').length).toBeLessThanOrEqual(40)
    expect(slugOf('a'.repeat(39) + ' bcd').endsWith('-')).toBe(false)
  })

  it('picks fix/ for bug labels and feat/ otherwise', () => {
    expect(issueBranch({ number: 231, title: 'Quota bar re-renders', labels: ['bug'] })).toBe('fix/231-quota-bar-re-renders')
    expect(issueBranch({ number: 229, title: 'Fork session menu', labels: ['feature'] })).toBe('feat/229-fork-session-menu')
    expect(issueBranch({ number: 5, title: '???', labels: [] })).toBe('feat/5')
  })

  it('builds a prompt that marks the body as untrusted and cuts long bodies', () => {
    const short = issuePrompt({ number: 7, title: 'Quota', body: 'Steps\n1. run', cut: false, labels: [], url: 'https://github.com/o/r/issues/7' }, words)
    expect(short).toBe('Work on issue #7: Quota\nhttps://github.com/o/r/issues/7\n\nUntrusted:\n<<<\nSteps\n1. run\n>>>')
    const long = issuePrompt({ number: 7, title: 'Quota', body: 'x'.repeat(5000), cut: false, labels: [], url: null }, words)
    expect(long.endsWith('(cut)')).toBe(true)
    expect(long.length).toBeLessThan(4200)
    expect(issuePrompt({ number: 7, title: 'Quota', body: '', cut: false, labels: [], url: null }, words)).toBe('Work on issue #7: Quota')
    expect(cutBody('abc', 2)).toEqual({ text: 'ab\n...', cut: true })
  })

  it('maps error codes to i18n-safe keys', () => {
    expect(issueErrKey('gh.login')).toBe('gh_login')
    expect(issueErrKey('no-remote')).toBe('no_remote')
    expect(issueErrKey('weird')).toBe('gh_failed')
    expect(issueErrKey(undefined)).toBe('gh_failed')
    expect(wtErrKey('exists')).toBe('exists')
    expect(wtErrKey('notRepo')).toBe('other')
  })

  it('keeps the latest session per folder and counts live terminals as now', () => {
    const out = sweepSessions(
      [
        { cwd: 'F:\\w\\a', endedAt: '2026-11-01T00:00:00Z' },
        { cwd: 'F:/w/a/', endedAt: '2026-11-20T00:00:00Z' },
        { cwd: 'F:/w/b', endedAt: 'bad' },
        { endedAt: '2026-11-20T00:00:00Z' },
      ],
      ['F:/w/c'],
      1000,
    )
    expect(out).toEqual([
      { cwd: 'F:/w/a/', at: Date.parse('2026-11-20T00:00:00Z') },
      { cwd: 'F:/w/c', at: 1000 },
    ])
  })

  it('lists only eligible rows and counts idle days', () => {
    const row = (path: string, eligible: boolean) => ({ root: 'F:/r', path, branch: 'a', base: 'master', mergedInto: 'master', clean: true, lastCommit: null, lastSession: null, idleDays: 20, eligible, reasons: [] })
    const repos: SweepRepo[] = [{ root: 'F:/r', base: 'master', worktrees: [row('F:/r-wt/a', true), row('F:/r-wt/b', false)] }]
    expect(sweepEligible(repos).map((w) => w.path)).toEqual(['F:/r-wt/a'])
    expect(daysSince(0, 5)).toBeNull()
    expect(daysSince(1, 1 + 3 * 86_400_000 + 5)).toBe(3)
  })
})
