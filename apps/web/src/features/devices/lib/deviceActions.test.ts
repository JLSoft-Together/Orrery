import { describe, expect, it } from 'vitest'
import type { DevPkgVersion } from './devices'
import type { DeviceRow } from './mergeDevices'
import { compareVersions, installedVersion, isOlder, isX86Emulator, rowAction, type ActionContext } from './deviceActions'

const row = (over: Partial<DeviceRow> = {}): DeviceRow =>
  ({ key: 'k', kind: 'phone', name: 'Pixel', model: 'Pixel', remote: null, adb: null, avd: null, link: null, suggestion: null, ...over }) as DeviceRow

const adb = (over: Record<string, unknown> = {}) => ({ id: 'R58M', state: 'ready', online: true, ...over }) as unknown as DeviceRow['adb']
const remote = (over: Record<string, unknown> = {}) => ({ deviceId: 'd', ...over }) as unknown as DeviceRow['remote']
const avd = (abi: string | null) => ({ name: 'Pixel_7', abi }) as unknown as DeviceRow['avd']

const installed = (versionName: string): DevPkgVersion => ({ ok: true, installed: true, versionName, versionCode: 1 })
const ctx = (pkg: Record<string, DevPkgVersion | undefined>, over: Partial<ActionContext> = {}): ActionContext => ({ desktopVersion: '1.4.0', pkg, canInstall: true, ...over })

describe('device versions', () => {
  it('compares dotted versions with a leading v and ignores suffixes', () => {
    expect(compareVersions('1.2.3', '1.2.4')).toBe(-1)
    expect(compareVersions('v2.0', '2')).toBe(0)
    expect(compareVersions('1.10', '1.9')).toBe(1)
    expect(compareVersions(' 3.1.0-beta', '3.1.0')).toBe(0)
    expect(compareVersions('abc', '1.0')).toBeNull()
    expect(compareVersions('1.', '1.0.0')).toBe(0)
    expect(isOlder('1.3.9', '1.4.0')).toBe(true)
    expect(isOlder('1.4.0', '1.4.0')).toBe(false)
    expect(isOlder('x', '1.4.0')).toBe(false)
  })

  it('reads the installed version from adb first, then the paired app', () => {
    const r = row({ remote: remote({ appVersion: '1.0.0' }) })
    expect(installedVersion(r, installed('1.2.0'))).toBe('1.2.0')
    expect(installedVersion(r, { ok: true, installed: false })).toBe('1.0.0')
    expect(installedVersion(r, undefined)).toBe('1.0.0')
    expect(installedVersion(row(), { ok: false, error: 'denied' })).toBe('')
  })

  it('spots x86 emulators', () => {
    expect(isX86Emulator(row({ avd: avd('x86_64') }))).toBe(true)
    expect(isX86Emulator(row({ avd: avd('arm64-v8a') }))).toBe(false)
    expect(isX86Emulator(row({ avd: avd(null) }))).toBe(false)
    expect(isX86Emulator(row())).toBe(false)
  })
})

describe('device row action', () => {
  it('boots an emulator that is not running and skips revoking rows', () => {
    expect(rowAction(row({ kind: 'emulator', avd: avd('x86_64') }), ctx({}))).toBe('boot')
    expect(rowAction(row({ remote: remote({ revoking: true }), avd: avd('x86') }), ctx({}))).toBeNull()
  })

  it('needs a ready online adb device and install support', () => {
    const pkg = { R58M: { ok: true, installed: false } as DevPkgVersion }
    expect(rowAction(row(), ctx(pkg))).toBeNull()
    expect(rowAction(row({ adb: adb({ online: false }) }), ctx(pkg))).toBeNull()
    expect(rowAction(row({ adb: adb({ state: 'unauthorized' }) }), ctx(pkg))).toBeNull()
    expect(rowAction(row({ adb: adb() }), ctx(pkg, { canInstall: false }))).toBeNull()
    expect(rowAction(row({ adb: adb() }), ctx({}))).toBeNull()
    expect(rowAction(row({ adb: adb() }), ctx({ R58M: { ok: false, error: 'denied' } }))).toBeNull()
  })

  it('installs when missing, blocks x86 emulators, updates older apps', () => {
    const missing = { R58M: { ok: true, installed: false } as DevPkgVersion }
    expect(rowAction(row({ adb: adb() }), ctx(missing))).toBe('install')
    expect(rowAction(row({ kind: 'emulator', adb: adb(), avd: avd('x86_64') }), ctx(missing))).toBe('blocked')
    expect(rowAction(row({ kind: 'emulator', adb: adb(), avd: avd('arm64-v8a') }), ctx(missing))).toBe('install')
    expect(rowAction(row({ adb: adb() }), ctx({ R58M: installed('1.3.0') }))).toBe('update')
    expect(rowAction(row({ adb: adb() }), ctx({ R58M: installed('1.4.0') }))).toBeNull()
    expect(rowAction(row({ adb: adb() }), ctx({ R58M: installed('1.3.0') }, { desktopVersion: '' }))).toBeNull()
    expect(rowAction(row({ adb: adb(), remote: remote({ appVersion: '1.0.0' }) }), ctx({ R58M: { ok: true, installed: false } }))).toBe('install')
  })
})
