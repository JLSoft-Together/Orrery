import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
export const MAP_FILE = path.join(HERE, 'qa-native-map.json')
const NATIVE_HINT = /^apps\/(win|mac|android)\/|^apps\/core\/crates\/|^scripts\/(qa-native-map|instance-matrix|gate|golden-export|native-arch-check)|^scripts\/lib\/golden-lock|^docs\/qa\/native\/gates\.json$/

export function loadMap(file = MAP_FILE) {
  return JSON.parse(fs.readFileSync(file, 'utf8'))
}

export function hostPlatform(p = process.platform) {
  return p === 'darwin' ? 'mac' : p === 'win32' ? 'win' : 'linux'
}

export function touchesNative(changed) {
  return changed.some((f) => NATIVE_HINT.test(f))
}

const any = (list, f) => list.some((s) => new RegExp(s).test(f))

export function swiftFilters(changed, map) {
  const out = new Set()
  let all = false
  for (const f of changed) {
    if (any(map.swiftAllTests, f)) all = true
    let m = f.match(/^apps\/mac\/Sources\/([^/]+)\//)
    if (m) for (const t of map.swiftSourceTests[m[1]] ?? []) out.add(t)
    m = f.match(/^apps\/mac\/Tests\/([^/]+)\//)
    if (m) out.add(m[1])
    m = f.match(/^apps\/core\/crates\/([^/]+)\//)
    if (m && map.swiftBridgeCrates.includes(m[1])) out.add('OrreryBridgeTests')
  }
  return { all, filters: [...out].sort() }
}

export function planNative(changed, opts = {}) {
  const map = opts.map ?? loadMap()
  const platform = opts.platform ?? hostPlatform()
  const threads = String(opts.threads ?? 2)
  const steps = []
  const push = (s) => steps.push({ needs: null, ...s })

  if (changed.some((f) => any(map.goldenPaths, f))) {
    push({ id: 'golden', name: 'golden-export check', cmd: 'node', args: ['scripts/golden-export.mjs', '--check'], cwd: '.' })
  }
  if (changed.some((f) => new RegExp(map.archCheck).test(f))) {
    push({ id: 'arch', name: 'native-arch-check', cmd: 'node', args: ['scripts/native-arch-check.mjs'], cwd: '.' })
  }
  const tests = new Set()
  for (const f of changed) for (const [re, t] of Object.entries(map.scriptTests)) if (new RegExp(re).test(f)) tests.add(t)
  for (const t of [...tests].sort()) {
    if (opts.exists && !opts.exists(t)) continue
    push({ id: `node-test:${t}`, name: `node --test ${t}`, cmd: 'node', args: ['--test', t], cwd: '.' })
  }
  if (changed.some((f) => new RegExp(map.win.match).test(f))) {
    push({ id: 'win', name: 'cargo test apps/win', cmd: 'cargo', args: ['test', '--locked', '-j', threads], cwd: map.win.cwd, needs: 'win' })
  }
  const sw = swiftFilters(changed, map)
  if (sw.all || sw.filters.length) {
    const args = ['test', ...(sw.all ? [] : sw.filters.flatMap((t) => ['--filter', t]))]
    push({ id: 'swift', name: `swift test ${sw.all ? '(all)' : sw.filters.join(', ')}`, cmd: 'swift', args, cwd: 'apps/mac', needs: 'mac' })
  }
  if (changed.some((f) => new RegExp(map.android.match).test(f))) {
    push({ id: 'android', name: 'gradle unit test', cmd: './gradlew', args: [...map.android.gradle, '--max-workers', threads], cwd: map.android.cwd, needs: 'any' })
  }
  if (changed.some((f) => new RegExp(map.android.toolMatch).test(f))) {
    push({ id: 'android-tool', name: 'android tool test', cmd: 'node', args: ['--test', map.android.toolTest], cwd: '.' })
  }
  return steps.map((s) => ({ ...s, skip: skipReason(s, platform) }))
}

export function skipReason(step, platform) {
  if (!step.needs || step.needs === 'any') return null
  if (platform === 'any' || platform === step.needs) return null
  return `cần ${step.needs}, máy này ${platform}`
}

export function describeNative(steps) {
  if (!steps.length) return '-'
  return steps.map((s) => `${s.name}${s.skip ? ` [treo: ${s.skip}]` : ''}`).join(', ')
}
