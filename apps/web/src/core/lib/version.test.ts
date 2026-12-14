import { describe, expect, it } from 'vitest'
import { compareVersions, isOlderVersion } from './version'

describe('compareVersions', () => {
  it('compares numeric segments, not text', () => {
    expect(compareVersions('2.1.340', '2.1.289')).toBe(1)
    expect(compareVersions('0.9.0', '0.162.0')).toBe(-1)
    expect(compareVersions('v2.1.289', '2.1.289')).toBe(0)
  })
})

describe('isOlderVersion', () => {
  it('is true only when the installed build is older than the verified one', () => {
    expect(isOlderVersion('2.1.200', '2.1.289')).toBe(true)
    expect(isOlderVersion('2.1.289', '2.1.289')).toBe(false)
    expect(isOlderVersion('2.1.340', '2.1.289')).toBe(false)
  })

  it('never warns on a version string without digits', () => {
    expect(isOlderVersion('unknown', '2.1.289')).toBe(false)
    expect(isOlderVersion('2.1.200', '')).toBe(false)
  })
})
