import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { describeNative, hostPlatform, loadMap, planNative, skipReason, swiftFilters, touchesNative } from './qa-native-map.mjs'

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const map = loadMap()
const ids = (files, o = {}) => planNative(files, { map, platform: 'mac', ...o }).map((s) => s.id)

test('diff chi o web khong cham native', () => {
  const f = ['apps/web/src/features/chat/ChatDialog.vue', 'packages/shared/src/types.ts']
  assert.equal(touchesNative(f), false)
  assert.deepEqual(ids(f), [])
  assert.equal(describeNative([]), '-')
})

test('core-vm: golden check + arch', () => {
  assert.deepEqual(ids(['apps/core/crates/core-vm/src/rail/mod.rs']), ['golden', 'arch'])
})

test('ui-api va web golden cung ra golden check', () => {
  assert.ok(ids(['apps/core/crates/ui-api/src/lib.rs']).includes('golden'))
  assert.ok(ids(['apps/web/src/golden/text.ts']).includes('golden'))
  assert.ok(!ids(['apps/core/crates/term-core/src/lib.rs']).includes('golden'))
})

test('term-core, host-core: chi arch (cargo -p do qa-fast lo)', () => {
  assert.deepEqual(ids(['apps/core/crates/term-core/src/lib.rs']), ['arch'])
  assert.deepEqual(ids(['apps/core/crates/host-core/src/mcp.rs']), ['arch'])
})

test('ffi-swift: swift filter OrreryBridgeTests', () => {
  const s = planNative(['apps/core/crates/ffi-swift/src/lib.rs'], { map, platform: 'mac' }).find((x) => x.id === 'swift')
  assert.deepEqual(s.args, ['test', '--filter', 'OrreryBridgeTests'])
  assert.equal(s.cwd, 'apps/mac')
  assert.equal(s.skip, null)
})

test('mac Sources va Tests map sang filter, gom trung', () => {
  const r = swiftFilters(['apps/mac/Sources/FeatureRail/A.swift', 'apps/mac/Sources/FeatureRail/B.swift', 'apps/mac/Tests/FeatureGitTests/X.swift', 'apps/mac/Sources/Router/R.swift'], map)
  assert.deepEqual(r, { all: false, filters: ['AppShellTests', 'FeatureGitTests', 'FeatureRailTests'] })
})

test('Package.swift chay swift test toan bo', () => {
  const s = planNative(['apps/mac/Package.swift'], { map, platform: 'mac' }).find((x) => x.id === 'swift')
  assert.deepEqual(s.args, ['test'])
})

test('swift treo tren Windows, win treo tren mac', () => {
  const w = planNative(['apps/mac/Sources/FeatureRun/R.swift', 'apps/win/src/main.rs'], { map, platform: 'win' })
  assert.match(w.find((s) => s.id === 'swift').skip, /mac/)
  assert.equal(w.find((s) => s.id === 'win').skip, null)
  const m = planNative(['apps/win/src/main.rs'], { map, platform: 'mac' })
  assert.match(m.find((s) => s.id === 'win').skip, /win/)
  assert.match(describeNative(m), /treo/)
})

test('win: cargo test --locked -j N trong apps/win', () => {
  const s = planNative(['apps/win/src/app/host_bridge.rs'], { map, platform: 'win', threads: 3 }).find((x) => x.id === 'win')
  assert.deepEqual(s.args, ['test', '--locked', '-j', '3'])
  assert.equal(s.cwd, 'apps/win')
})

test('android: gradle co -Porrery.skipRust=true', () => {
  const s = planNative(['apps/android/app/src/main/java/x/Y.kt'], { map, platform: 'linux' }).find((x) => x.id === 'android')
  assert.equal(s.cmd, './gradlew')
  assert.ok(s.args.includes('-Porrery.skipRust=true'))
  assert.ok(s.args.includes(':app:testDebugUnitTest'))
  assert.equal(s.skip, null)
  assert.ok(!ids(['apps/android/tool/build.mjs']).includes('android'))
  assert.ok(ids(['apps/android/tool/build.mjs']).includes('android-tool'))
})

test('script test map: qa-native-map, gate, instance-matrix', () => {
  assert.ok(ids(['scripts/qa-native-map.json']).includes('node-test:scripts/qa-native-map.test.mjs'))
  assert.ok(ids(['scripts/gate.mjs']).includes('node-test:scripts/gate.test.mjs'))
  assert.deepEqual(ids(['scripts/instance-matrix.mjs'], { exists: () => false }), [])
})

test('skipReason', () => {
  assert.equal(skipReason({ needs: null }, 'mac'), null)
  assert.equal(skipReason({ needs: 'mac' }, 'any'), null)
  assert.equal(hostPlatform('darwin'), 'mac')
  assert.equal(hostPlatform('win32'), 'win')
})

test('bang map khop thu muc that', () => {
  const tests = fs.readdirSync(path.join(ROOT, 'apps/mac/Tests'))
  const src = fs.readdirSync(path.join(ROOT, 'apps/mac/Sources'))
  for (const [k, v] of Object.entries(map.swiftSourceTests)) {
    assert.ok(src.includes(k), `Sources/${k}`)
    for (const t of v) assert.ok(tests.includes(t), `Tests/${t}`)
  }
  for (const s of src) assert.ok(map.swiftSourceTests[s], `thieu map cho Sources/${s}`)
  for (const t of Object.values(map.scriptTests)) if (!t.includes('instance-matrix')) assert.ok(fs.existsSync(path.join(ROOT, t)), t)
  for (const c of map.swiftBridgeCrates) assert.ok(fs.existsSync(path.join(ROOT, 'apps/core/crates', c)))
})
