import { describe, expect, it } from 'vitest'
import type { BuildMetricRow } from '@ccm/shared'
import { entryLabel, isBuildFile, isBlocked, metricDelta, metricValue, results, worseFirst } from './buildCheck'

const row = (over: Partial<BuildMetricRow>): BuildMetricRow => ({ id: 'fileSize', unit: 'bytes', before: 1, after: 2, delta: 1, trend: 'same', ...over })
const labels = { yes: 'yes', no: 'no', status: { ok: 'OK', warn: 'Warn', fail: 'Fail', unknown: 'Unknown' } }

describe('buildCheck lib', () => {
  it('sorts worse first, stable inside a group', () => {
    const rows = [row({ id: 'size', trend: 'same' }), row({ id: 'minSdk', trend: 'worse' }), row({ id: 'dexMethods', trend: 'better' }), row({ id: 'status', trend: 'worse' }), row({ id: 'cert', trend: 'na' })]
    expect(worseFirst(rows).map((r) => r.id)).toEqual(['minSdk', 'status', 'dexMethods', 'size', 'cert'])
  })

  it('formats values and never invents missing ones', () => {
    expect(metricValue('fileSize', 'bytes', null, 'en', labels)).toBe('')
    expect(metricValue('fileSize', 'bytes', 2048, 'en', labels)).toBe('2 KB')
    expect(metricValue('debuggable', 'flag', 1, 'en', labels)).toBe('yes')
    expect(metricValue('status', 'status', 3, 'en', labels)).toBe('Fail')
    expect(metricValue('status', 'status', 0, 'en', labels)).toBe('OK')
    expect(metricValue('cert', 'text', 'AA:BB:CC:DD:EE:FF:00:11:22:33:44:55', 'en', labels)).toBe('AA:BB:CC:DD...44:55')
  })

  it('formats delta with sign', () => {
    expect(metricDelta(row({ delta: 2048 }), 'en')).toBe('+2 KB')
    expect(metricDelta(row({ delta: -1024 }), 'en')).toBe('-1 KB')
    expect(metricDelta(row({ unit: 'count', delta: 12 }), 'en')).toBe('+12')
    expect(metricDelta(row({ delta: null }), 'en')).toBe('')
    expect(metricDelta(row({ delta: 0 }), 'en')).toBe('')
  })

  it('detects build files and blocked state', () => {
    expect(isBuildFile('/a/app-release.AAB')).toBe(true)
    expect(isBuildFile('/a/app.zip')).toBe(false)
    expect(isBlocked('/x.apk')).toBe(false)
    results.value['/x.apk'] = { ok: true, skipped: false, blocked: true, entry: {} as never }
    expect(isBlocked('/x.apk')).toBe(true)
    results.value['/x.apk'] = { ok: true, skipped: true, blocked: false, entry: {} as never }
    expect(isBlocked('/x.apk')).toBe(false)
    expect(isBlocked(null)).toBe(false)
  })

  it('labels an entry by version then name', () => {
    expect(entryLabel({ versionName: '1.2', versionCode: '7', name: 'a.apk' })).toBe('1.2 (7)')
    expect(entryLabel({ versionName: null, versionCode: null, name: 'a.apk' })).toBe('a.apk')
  })
})
