import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { parseArgs } from './build-rust.mjs'
import { plan } from './build.mjs'
import { syncVersion, versionProperties } from './sync-version.mjs'

test('versionProperties follows maj*10000+min*100+pat', () => {
  assert.equal(versionProperties('4.1.1'), 'versionName=4.1.1\nversionCode=40101\n')
  assert.equal(versionProperties('4.12.3'), 'versionName=4.12.3\nversionCode=41203\n')
  assert.equal(versionProperties('4.1'), null)
  assert.equal(versionProperties('4.100.0'), null)
})

test('syncVersion writes only when the text changes', () => {
  const file = path.join(mkdtempSync(path.join(os.tmpdir(), 'orrery-ver-')), 'version.properties')
  assert.equal(syncVersion('5.0.2', file).changed, true)
  assert.equal(readFileSync(file, 'utf8'), 'versionName=5.0.2\nversionCode=50002\n')
  assert.equal(syncVersion('5.0.2', file).changed, false)
})

test('build plan maps steps and refuses release', () => {
  assert.deepEqual(plan(['test', '--skip-rust']).tasks, [':app:testDebugUnitTest'])
  assert.deepEqual(plan(['debug', '--same-id', '--abis=arm64-v8a']).props, ['-Porrery.sameId=true', '-Porrery.abis=arm64-v8a'])
  assert.throws(() => plan(['debug', '--release']))
  assert.throws(() => plan(['nope']))
})

test('build-rust args parse ABIs and reject unknown ones', () => {
  assert.deepEqual(parseArgs(['--abis', 'arm64-v8a', '--host']).abis, ['arm64-v8a'])
  assert.equal(parseArgs([]).testkit, true)
  assert.equal(parseArgs(['--no-testkit']).testkit, false)
  assert.throws(() => parseArgs(['--abis', 'mips']))
})
