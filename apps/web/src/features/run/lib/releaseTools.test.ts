import { describe, expect, it } from 'vitest'
import type { PreflightRow, QaItem, ReleaseBuildApp, ReviewItem, RunDevice, RunSession } from '@ccm/shared'
import { blockers, canBuild, deltaText, isReleaseSession, lastRelease, liveRelease, parseStart, rowParams, versionLabel } from './releaseBuild'
import { isAab, phoneNotes, phoneVersion, sendCaption, targetState, usbDevices } from './releaseSend'
import { daysSince, isOverdue, reviewOf, tagName } from './reviewStatus'
import { counts, groupByScreen, mark, parseSession, stampOf, whenOf } from './qaChecklist'

const row = (over: Partial<PreflightRow>): PreflightRow => ({ id: 'keystore', status: 'ok', detail: 'found', file: null, line: null, params: {}, ...over })
const app = (over: Partial<ReleaseBuildApp> = {}): ReleaseBuildApp => ({ kind: 'flutter', dir: '/p', name: 'demo', version: { code: 12, name: '1.4.3' }, variants: ['release'], noAds: null, rows: [row({})], green: true, ...over })
const session = (over: Record<string, unknown>): RunSession => ({ id: 's', cwd: '/p', state: 'stopped', startedAt: 1, ...over }) as unknown as RunSession
const device = (over: Partial<RunDevice>): RunDevice => ({ id: 'R5', name: 'Pixel', platform: 'android', emulator: false, state: 'ready', source: 'adb', ...over })
const labels = { version: 'Version', size: 'Size', sha: 'SHA-256', changes: 'Changes' }

describe('release build lib', () => {
  it('only builds green plans with a known variant', () => {
    expect(canBuild(app(), 'release')).toBe(true)
    expect(canBuild(app(), 'noAds')).toBe(false)
    expect(canBuild(app({ green: false }), 'release')).toBe(false)
    expect(canBuild(null, 'release')).toBe(false)
    expect(blockers(app({ rows: [row({ status: 'fail', id: 'version' }), row({ status: 'warn' })] })).map((r) => r.id)).toEqual(['version'])
  })

  it('parses start results from the core and the run manager', () => {
    expect(parseStart({ ok: true, sessionId: 'abc' })).toEqual({ ok: true, sessionId: 'abc' })
    expect(parseStart({ ok: false, error: 'preflight' })).toEqual({ ok: false, code: 'preflight' })
    expect(parseStart({ ok: false, error: { code: 'run-pending' } })).toEqual({ ok: false, code: 'run-pending' })
    expect(parseStart(null)).toEqual({ ok: false, code: 'unavailable' })
  })

  it('formats params, deltas and versions', () => {
    expect(rowParams(row({ file: '/p/android/key.properties', params: { store: 'up.jks' } }))).toEqual({ store: 'up.jks', file: 'key.properties' })
    expect(deltaText(2048, 'en')).toBe('+2 KB')
    expect(deltaText(-2048, 'en')).toBe('-2 KB')
    expect(deltaText(null, 'en')).toBe('')
    expect(deltaText(0, 'en')).toBe('0')
    expect(versionLabel({ name: '1.4.3', code: 12 })).toBe('1.4.3 (12)')
    expect(versionLabel({ name: null, code: 1 })).toBe('')
  })

  it('finds release sessions', () => {
    const list = [session({ id: 'a' }), session({ id: 'b', release: true, state: 'building' }), session({ id: 'c', release: true })]
    expect(isReleaseSession(list[0])).toBe(false)
    expect(liveRelease(list)?.id).toBe('b')
    expect(lastRelease(list)?.id).toBe('b')
    expect(liveRelease([list[2]!])).toBeNull()
  })
})

describe('release send lib', () => {
  it('builds a caption with version, size, sha and a cut changelog', () => {
    const text = sendCaption({ name: 'app-release.apk', versionName: '1.4.3', versionCode: '43', sha256: 'ab12', size: 2048, changelog: ` Fix login\n${'x'.repeat(900)}` }, 'en', labels)
    expect(text.startsWith('app-release.apk\nVersion: 1.4.3 (43)\nSize: 2 KB\nSHA-256: ab12\n\nChanges:\nFix login')).toBe(true)
    expect(text.length).toBeLessThanOrEqual(1000)
    expect(sendCaption({ name: 'a.aab', versionName: null, versionCode: null, sha256: null, size: 1, changelog: '' }, 'en', labels)).toBe('a.aab\nSize: 1 B')
  })

  it('says which targets can take the file', () => {
    const base = { path: '/p/app.apk', blocked: false, hasPhone: true, devices: [device({})], device: 'R5' }
    expect(targetState('telegram', { ...base, path: '/p/app.aab' })).toBe('ok')
    expect(targetState('usb', { ...base, path: '/p/app.aab' })).toBe('aab')
    expect(targetState('usb', base)).toBe('ok')
    expect(targetState('usb', { ...base, device: 'gone' })).toBe('noDevice')
    expect(targetState('phone', { ...base, hasPhone: false })).toBe('noPhone')
    expect(targetState('phone', base)).toBe('ok')
    expect(targetState('phone', { ...base, path: '/p/app.aab' })).toBe('aab')
    expect(targetState('phone', { ...base, blocked: true })).toBe('blocked')
    expect(targetState('usb', { ...base, blocked: true })).toBe('blocked')
    expect(targetState('telegram', { ...base, blocked: true })).toBe('ok')
    expect(isAab('/x/A.AAB')).toBe(true)
    expect(usbDevices([device({}), device({ id: 'o', state: 'offline' }), device({ id: 'w', platform: 'web-javascript' })]).map((d) => d.id)).toEqual(['R5'])
    expect(phoneVersion('1.4.3', '43')).toBe('1.4.3 (43)')
    expect(phoneVersion(null, '43')).toBe('')
    expect(phoneNotes(` Fix\n\nlogin ${'x'.repeat(400)}`)).toBe(`Fix login ${'x'.repeat(230)}`)
  })
})

describe('review status lib', () => {
  const item = (over: Partial<ReviewItem>): ReviewItem => ({ app: '/p', version: '1.4.2 (12)', status: 'inReview', since: 0, at: 0, source: 'manual', ...over })
  const day = 86_400_000

  it('counts days and flags overdue reviews', () => {
    expect(daysSince(0, 3 * day + 5)).toBe(3)
    expect(daysSince(10, 0)).toBe(0)
    expect(isOverdue(item({}), 3 * day)).toBe(true)
    expect(isOverdue(item({}), 2 * day)).toBe(false)
    expect(isOverdue(item({ status: 'approved' }), 30 * day)).toBe(false)
    expect(isOverdue(null, 30 * day)).toBe(false)
    expect(reviewOf([item({})], '/p', '1.4.2 (12)')?.status).toBe('inReview')
    expect(reviewOf([item({})], '/p', '1.4.3')).toBeNull()
  })

  it('suggests a tag name only from the version', () => {
    expect(tagName('1.4.2 (12)')).toBe('v1.4.2')
    expect(tagName('v2.0')).toBe('v2.0')
    expect(tagName('')).toBe('')
  })
})

describe('qa checklist lib', () => {
  const items: QaItem[] = [
    { id: 'a', screen: 'Home', step: 'Open', expect: 'ok', tag: null },
    { id: 'b', screen: 'Ads', step: 'No-fill', expect: 'no hang', tag: 'ads' },
    { id: 'c', screen: 'Home', step: 'Back', expect: '', tag: null },
  ]

  it('groups by screen and counts marks', () => {
    expect(groupByScreen(items).map((g) => [g.screen, g.items.length])).toEqual([['Home', 2], ['Ads', 1]])
    let r = mark({}, 'a', 'pass')
    r = mark(r, 'b', 'fail', { note: 'spinner' })
    expect(counts(items, r)).toEqual({ pass: 1, fail: 1, skip: 0, open: 1 })
    r = mark(r, 'b', 'fail', { shot: '/p/x.png' })
    expect(r.b).toEqual({ mark: 'fail', note: 'spinner', shot: '/p/x.png' })
    expect(counts(items, mark(r, 'a', null))).toEqual({ pass: 0, fail: 1, skip: 0, open: 2 })
  })

  it('stamps and restores a session safely', () => {
    const d = new Date(2026, 11, 15, 9, 5, 7)
    expect(stampOf(d)).toBe('20261215-090507')
    expect(whenOf(d)).toBe('2026-12-15 09:05')
    expect(parseSession({ stamp: '20261215-090507', build: '1.4.3', results: { a: { mark: 'pass' }, b: { mark: 'odd' }, c: { mark: 'fail', note: 'x' } } })).toEqual({ stamp: '20261215-090507', build: '1.4.3', results: { a: { mark: 'pass' }, c: { mark: 'fail', note: 'x' } } })
    expect(parseSession({ stamp: '../x', build: '' })).toBeNull()
    expect(parseSession(null)).toBeNull()
  })
})
