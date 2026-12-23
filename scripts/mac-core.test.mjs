import { test } from 'node:test'
import assert from 'node:assert/strict'
import { mkdtempSync, writeFileSync, utimesSync, rmSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { cacheKey, parseArgs, sameFile } from './mac-core.mjs'

test('parseArgs builds the arch Xcode is building, not the arch of this machine', () => {
  const env = { CONFIGURATION: 'Release', NATIVE_ARCH_ACTUAL: 'arm64' }
  assert.deepEqual(parseArgs(['--xcode'], { ...env, ARCHS: 'x86_64' }).archs, ['x86_64'])
  assert.deepEqual(parseArgs(['--xcode'], { ...env, ARCHS: 'arm64 x86_64' }).archs, ['arm64', 'x86_64'])
  assert.deepEqual(parseArgs(['--xcode'], env).archs, ['arm64'])
  assert.deepEqual(parseArgs([], { ARCHS: 'x86_64', NATIVE_ARCH_ACTUAL: 'arm64' }).archs, ['arm64'])
})

test('parseArgs ignores the undefined arch Xcode gives scheme pre-actions', () => {
  const host = process.arch === 'arm64' ? 'arm64' : 'x86_64'
  assert.deepEqual(parseArgs(['--xcode'], { NATIVE_ARCH_ACTUAL: 'undefined_arch' }).archs, [host])
  assert.deepEqual(parseArgs([], { NATIVE_ARCH_ACTUAL: 'x86_64' }).archs, ['x86_64'])
  assert.deepEqual(parseArgs(['--universal'], {}).archs, ['arm64', 'x86_64'])
  assert.equal(parseArgs([], { CONFIGURATION: 'Release' }).release, true)
  assert.equal(parseArgs([], { CONFIGURATION: 'Debug' }).release, false)
  assert.equal(parseArgs([], { CONFIGURATION: 'Debug' }).e2e, true)
  assert.equal(parseArgs([], { CONFIGURATION: 'QA' }).e2e, true)
  assert.equal(parseArgs([], { CONFIGURATION: 'Release' }).e2e, false)
  assert.equal(parseArgs(['--release', '--no-e2e'], {}).e2e, false)
})

test('sameFile skips a copy only when the target is as new and as big', () => {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'mac-core-'))
  const a = path.join(dir, 'a')
  const b = path.join(dir, 'b')
  writeFileSync(a, 'xyz')
  assert.equal(sameFile(a, b), false)
  writeFileSync(b, 'xyz')
  utimesSync(b, new Date(Date.now() + 5000), new Date(Date.now() + 5000))
  assert.equal(sameFile(a, b), true)
  writeFileSync(b, 'xy')
  assert.equal(sameFile(a, b), false)
  rmSync(dir, { recursive: true, force: true })
})

test('cacheKey changes with the channel, the updater keys and the version file', () => {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'mac-key-'))
  const version = path.join(dir, 'version.json')
  writeFileSync(version, '{"version":"5.0.0"}')
  const key = (env = {}) => cacheKey({ files: [], lock: 'l', rustc: 'r', release: true, archs: ['arm64'], env, version })
  const plain = key()
  assert.equal(key({ ORRERY_CHANNEL: '', ORRERY_UPDATER_PUBKEY_STABLE: '' }), plain)
  const seen = [
    plain,
    key({ ORRERY_CHANNEL: 'preview' }),
    key({ ORRERY_CHANNEL: 'stable' }),
    key({ ORRERY_UPDATER_PUBKEY_PREVIEW: 'k' }),
    key({ ORRERY_UPDATER_PUBKEY_STABLE: 'k' }),
    key({ ORRERY_UPDATER_PUBKEY_STABLE: 'k2' }),
  ]
  writeFileSync(version, '{"version":"5.0.1"}')
  seen.push(key())
  assert.equal(new Set(seen).size, seen.length)
  rmSync(dir, { recursive: true, force: true })
})
