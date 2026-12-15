import { describe, expect, it } from 'vitest'
import type { gen } from '@ccm/shared'
import { buildTone, caseTone, commitGroups, crashTone, isFailure, preflightTone, qaTone, scnTone, stateTone, stepState, versionText } from './releaseBoard'

const app = (steps: gen.BoardStep[]): gen.BoardApp => ({
  kind: 'flutter',
  dir: '/p',
  name: 'demo',
  version: { name: '1.4.2', code: 37 },
  label: '1.4.2 (37)',
  variants: ['release'],
  preflight: { green: true, fail: 0, warn: 0 },
  released: null,
  lastBuild: null,
  review: null,
  steps,
})

describe('release board helpers', () => {
  it('reads step states and falls back to waiting', () => {
    const a = app([{ id: 'check', state: 'warn' }, { id: 'bump', state: 'odd' }])
    expect(stepState(a, 'check')).toBe('warn')
    expect(stepState(a, 'bump')).toBe('wait')
    expect(stepState(a, 'send')).toBe('wait')
    expect(['done', 'ready', 'wait', 'warn', 'fail'].map((s) => stateTone(s as never))).toEqual(['ok', 'idle', 'none', 'warn', 'fail'])
  })

  it('maps each source to a tone and none when missing', () => {
    expect(buildTone(null)).toBe('none')
    const b: gen.BoardBuild = { name: 'a.apk', path: '/p/a.apk', kind: 'apk', status: 'fail', versionName: '1', versionCode: '2', fileSize: 1, at: 1, skipped: false }
    expect(buildTone(b)).toBe('fail')
    expect(buildTone({ ...b, skipped: true })).toBe('ok')
    expect(preflightTone({ green: false, fail: 1, warn: 0 })).toBe('fail')
    expect(qaTone({ exists: false, source: 'template', items: 6, lastRun: null })).toBe('none')
    expect(qaTone({ exists: true, source: 'json', items: 3, lastRun: { stamp: 's', fails: 0, checked: 2, total: 3 } })).toBe('warn')
    expect(scnTone({ count: 2, broken: 0, running: false, last: { stamp: 's', passed: 2, failed: 0, stopped: false } })).toBe('ok')
    expect(scnTone({ count: 0, broken: 0, running: false, last: null })).toBe('none')
    expect(caseTone({ count: 1, latest: { stamp: 's', crashes: 2, marks: 0 } })).toBe('fail')
    expect(crashTone({ live: 0, sigs: 0, total: 0, last: null, top: null })).toBe('none')
    expect(crashTone({ live: 1, sigs: 0, total: 0, last: null, top: null })).toBe('ok')
  })

  it('formats versions and groups commits', () => {
    expect(versionText({ name: '1.4.2', code: 37 })).toBe('1.4.2+37')
    expect(versionText({ name: '2.0', code: null })).toBe('2.0')
    expect(versionText({ name: null, code: null })).toBe('')
    const git: gen.BoardGit = { available: true, tag: 'v1', total: 3, feat: 1, fix: 1, other: 1, commits: [{ hash: 'a', kind: 'fix', subject: 'fix: x' }, { hash: 'b', kind: 'other', subject: 'docs' }, { hash: 'c', kind: 'feat', subject: 'feat: y' }] }
    expect(commitGroups(git).map((g) => [g.kind, g.items.map((i) => i.hash)])).toEqual([['feat', ['c']], ['fix', ['a']], ['other', ['b']]])
    expect(isFailure({ ok: false })).toBe(true)
    expect(isFailure({ ok: true })).toBe(false)
  })
})
