import assert from 'node:assert/strict'
import test from 'node:test'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { androidVersionProperties, badgingVersionName, desktopVersion, expectedApkVersion, gradleReleaseArgs, phoneBackend, phoneLayout, phoneVersionCode, propertiesVersionName, pubspecVersionName, stagedApkProblem, syncPubspecVersion } from './phone-apk.mjs'
import { compute, readSource } from './version.mjs'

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

test('phone backend defaults to flutter until cutover and obeys flag then env', () => {
  assert.equal(phoneBackend([], {}), 'flutter')
  assert.equal(phoneBackend([], { ORRERY_PHONE_BUILD: 'compose' }), 'compose')
  assert.equal(phoneBackend(['--compose'], { ORRERY_PHONE_BUILD: 'flutter' }), 'compose')
  assert.equal(phoneBackend(['--flutter'], { ORRERY_PHONE_BUILD: 'compose' }), 'flutter')
  assert.equal(phoneBackend([], { ORRERY_PHONE_BUILD: 'nonsense' }), 'flutter')
})

test('android version.properties matches the desktop version rule', () => {
  const text = androidVersionProperties('4.1.1')
  assert.equal(text, 'versionName=4.1.1\nversionCode=40101\n')
  assert.equal(propertiesVersionName(text), '4.1.1')
  assert.equal(androidVersionProperties('4.1'), null)
  assert.equal(propertiesVersionName('foo=1\n'), null)
})

test('compose layout points at apps/android, flutter at apps/mobile', () => {
  const c = phoneLayout('compose')
  assert.ok(c.certFile.endsWith(path.join('apps', 'android', 'cert.sha256')))
  assert.ok(c.versionFile.endsWith(path.join('apps', 'android', 'version.properties')))
  assert.ok(c.apk.endsWith(path.join('app', 'build', 'outputs', 'apk', 'release', 'app-release.apk')))
  const f = phoneLayout('flutter')
  assert.ok(f.certFile.endsWith(path.join('apps', 'mobile', 'android', 'cert.sha256')))
})

test('gradle release args build arm64 release with bounded workers', () => {
  const args = gradleReleaseArgs('4')
  assert.equal(args[0], ':app:assembleRelease')
  assert.ok(args.includes('-Porrery.abis=arm64-v8a'))
  assert.ok(args.includes('-Dorg.gradle.workers.max=4'))
})

test('the phone app carries the native version in both channels', () => {
  for (const channel of ['preview', 'stable']) assert.equal(desktopVersion(), compute({ source: readSource(), channel }).macShort)
})

test('an APK from another version is a problem, its own version is read from the APK', () => {
  const name = badgingVersionName("package: name='dev.ccm.orrery.remote' versionCode='50000' versionName='5.0.0' platformBuildVersionName='17'\nsdkVersion:'26'\n")
  assert.equal(name, '5.0.0')
  assert.equal(badgingVersionName(''), null)
  assert.equal(stagedApkProblem('5.0.0', '5.0.0'), null)
  assert.match(stagedApkProblem('4.0.11', '5.0.0'), /4\.0\.11.*5\.0\.0/)
  assert.ok(stagedApkProblem(null, '5.0.0'))
})

test('a prebuilt phone APK follows version.properties, a fresh one follows the desktop', () => {
  const pinned = propertiesVersionName(readFileSync(phoneLayout('compose').versionFile, 'utf8'))
  assert.equal(expectedApkVersion('9.9.9', 'compose', true), pinned)
  assert.equal(expectedApkVersion('9.9.9', 'compose', false), '9.9.9')
  assert.equal(expectedApkVersion('9.9.9', 'flutter', true), '9.9.9')
})
