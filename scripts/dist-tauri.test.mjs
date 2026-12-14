import assert from 'node:assert/strict'
import test from 'node:test'
import { phoneVersionCode, pubspecVersionName, syncPubspecVersion } from './dist-tauri.mjs'

test('the phone version code grows with the desktop version', () => {
  assert.equal(phoneVersionCode('4.1.1'), 40101)
  assert.equal(phoneVersionCode('4.2.0'), 40200)
  assert.ok(phoneVersionCode('4.1.10') > phoneVersionCode('4.1.9'))
  assert.ok(phoneVersionCode('5.0.0') > phoneVersionCode('4.99.99'))
})

test('a version the code cannot hold is refused', () => {
  assert.equal(phoneVersionCode('4.1.100'), null)
  assert.equal(phoneVersionCode('4.1'), null)
  assert.equal(phoneVersionCode('4.1.1-beta'), null)
})

test('pubspec takes the desktop version and keeps the rest', () => {
  const before = 'name: orrery_remote\nversion: 4.0.11+1\n\nenvironment:\n  sdk: ^3.0.0\n'
  const after = syncPubspecVersion(before, '4.1.1')
  assert.equal(pubspecVersionName(after), '4.1.1')
  assert.match(after, /^version: 4\.1\.1\+40101$/m)
  assert.equal(after.replace(/^version:.*$/m, ''), before.replace(/^version:.*$/m, ''))
  assert.equal(syncPubspecVersion(after, '4.1.1'), after)
})

test('a pubspec without a version line is not rewritten', () => {
  assert.equal(syncPubspecVersion('name: x\n', '4.1.1'), null)
})
