import { describe, expect, it } from 'vitest'
import { SETTINGS_PAGES, type SettingsEnv } from '../components'
import { lockedPages, pageLock } from './pageLock'

const env = (over: Partial<SettingsEnv>): SettingsEnv => ({ remote: false, devices: false, ...over }) as SettingsEnv

describe('pageLock', () => {
  it('locks remote without the remote bridge and explains why', () => {
    const lock = pageLock('remote', env({}))
    expect(lock?.reasonKey).toBe('v117set.lock.remote.reason')
    expect(lock?.target).toBe('general')
  })

  it('unlocks remote when the bridge exists', () => {
    expect(pageLock('remote', env({ remote: true }))).toBeNull()
  })

  it('keeps devices open when either adb or remote is present', () => {
    expect(pageLock('devices', env({ devices: true }))).toBeNull()
    expect(pageLock('devices', env({ remote: true }))).toBeNull()
    expect(pageLock('devices', env({}))?.reasonKey).toBe('v117set.lock.devices.reason')
  })

  it('never locks pages that have no requirement', () => {
    expect(pageLock('general', env({}))).toBeNull()
    expect(lockedPages(SETTINGS_PAGES, env({}))).toEqual(['remote', 'devices'])
  })
})
