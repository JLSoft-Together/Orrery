import { spawn, execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { describeNative, hostPlatform, planNative, touchesNative } from './qa-native-map.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const argv = process.argv.slice(2)
const flag = (name) => argv.includes(`--${name}`)
const opt = (name) => argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3)

const HELP = `node scripts/qa-fast.mjs [options]
  --base=<ref>      so sánh với ref này (mặc định: thay đổi chưa commit + file mới)
  --no-cargo        bỏ cargo test
  --no-native       bỏ check native (win / mac / android / golden / arch)
  --platform=<p>    win | mac | any: check native cần OS khác thì treo (mặc định: máy này)
  --dry             chỉ in kế hoạch`
if (flag('help') || flag('h')) {
  console.log(HELP)
  process.exit(0)
}

const git = (...a) => execFileSync('git', a, { cwd: REPO, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).split('\n').map((s) => s.trim()).filter(Boolean)
const base = opt('base')
const changed = [...new Set([...(base ? git('diff', '--name-only', `${base}...HEAD`) : []), ...git('diff', '--name-only', 'HEAD'), ...git('ls-files', '--others', '--exclude-standard')])]
  .filter((f) => !/(^|\/)(\.vitest|node_modules|target|dist|stage|release)\//.test(f) && existsSync(path.join(REPO, f)))

const WS = {
  'apps/pwa': '@ccm/pwa',
  'packages/shared': '@ccm/shared',
}
const SRC = /\.(ts|tsx|vue|mts|cts|js|mjs)$/
const wsOf = (f) => Object.keys(WS).find((w) => f.startsWith(w + '/'))
const touchedWs = new Set(changed.filter((f) => SRC.test(f)).map(wsOf).filter(Boolean))
const typecheckWs = touchedWs.has('packages/shared') ? Object.keys(WS) : [...touchedWs]
const relatedBy = {}
for (const f of changed) {
  const w = wsOf(f)
  if (w && SRC.test(f)) (relatedBy[w] ??= []).push(path.relative(w, f).replace(/\\/g, '/'))
}
const crates = new Set()
for (const f of changed) {
  const m = f.match(/^apps\/core\/crates\/([^/]+)\//)
  if (m && /\.rs$|Cargo\.toml$|\.json$/.test(f)) crates.add(m[1])
  if (/(^|\/)Cargo\.(toml|lock)$/.test(f) || /^apps\/core\/crates\/[^/]+\/src\/.*\.rs$/.test(f)) crates.add('layer-rules')
}

const tsGen = changed.some((f) => /^apps\/core\/crates\/ui-api\/src\/.*\.rs$|^packages\/shared\/src\/gen\/|^scripts\/ts-gen\.mjs$/.test(f))
const lintUi = changed.some((f) => /^apps\/win\/src\/.*\.rs$|^apps\/mac\/Sources\/.*\.swift$|^apps\/core\/crates\/ui-base\/i18n\/|^scripts\/lint-ui-strings\./.test(f))
const lintFeedback = changed.some((f) => /^apps\/win\/src\/features\/.*\.rs$|^apps\/mac\/Sources\/Feature[^/]*\/.*\.swift$|^scripts\/lint-feedback\./.test(f))
const lintIds = changed.some((f) => /^apps\/win\/src\/.*\.rs$|^apps\/mac\/Sources\/.*\.swift$|^apps\/e2e-native\/scenarios\/|^scripts\/lint-test-ids\./.test(f))
const bridgeScan = changed.some((f) => /^scripts\/check-no-bridge\./.test(f))
const e2eNative = changed.some((f) => /^apps\/e2e-native\/(lib|perf|fixtures)\//.test(f))
const e2eCoverage = changed.some((f) => /^apps\/e2e-native\/scenarios\/|^docs\/qa\/native\/e2e-map\.md$|^scripts\/e2e-coverage\./.test(f))
const qaRemote = changed.some((f) => /^scripts\/qa-remote\./.test(f))
const threads = Number(process.env.JIN_MAX_THREADS) || Math.max(2, Math.floor(os.cpus().length * 0.6))

const platform = opt('platform') ?? hostPlatform()
const nativeSteps = flag('no-native') || !touchesNative(changed) ? [] : planNative(changed, { platform, threads, exists: (p) => existsSync(path.join(REPO, p)) })
const plan = [
  `file đổi: ${changed.length}`,
  `typecheck: ${typecheckWs.map((w) => WS[w]).join(', ') || '-'}`,
  `vitest related: ${Object.entries(relatedBy).map(([w, l]) => `${WS[w]} (${l.length})`).join(', ') || '-'}`,
  `cargo test: ${flag('no-cargo') ? 'bỏ' : [...crates].map((c) => `-p ${c}`).join(', ') || '-'}`,
  `ts-gen parity: ${tsGen && !flag('no-cargo') ? 'ui-api -> packages/shared/src/gen' : '-'}`,
  `native checks: ${[lintUi && 'lint-ui-strings', lintIds && 'lint-test-ids', lintFeedback && 'lint-feedback', bridgeScan && 'check-no-bridge', e2eNative && 'e2e-native lib', e2eCoverage && 'e2e-coverage', qaRemote && 'qa-remote selftest'].filter(Boolean).join(', ') || '-'}`,
  `native (${platform}): ${describeNative(nativeSteps)}`,
]
console.log(plan.join('\n'))
if (flag('dry') || !changed.length) process.exit(0)

const npx = process.platform === 'win32' ? 'npx.cmd' : 'npx'
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm'
const results = []
function run(name, cmd, args, opts = {}) {
  const t0 = Date.now()
  return new Promise((resolve) => {
    let out = ''
    const child = spawn(cmd, args, { cwd: opts.cwd ?? REPO, env: { ...process.env, ...opts.env }, shell: process.platform === 'win32' && /\.(cmd|bat)$/.test(cmd), windowsHide: true })
    child.stdout.on('data', (d) => (out += d))
    child.stderr.on('data', (d) => (out += d))
    child.on('close', (code) => {
      const r = { name, ok: code === 0, s: ((Date.now() - t0) / 1000).toFixed(1), out }
      results.push(r)
      console.log(`${r.ok ? 'PASS' : 'FAIL'} ${name} (${r.s}s)`)
      resolve(r)
    })
  })
}
async function pool(tasks, n) {
  const queue = [...tasks]
  await Promise.all(Array.from({ length: Math.min(n, queue.length) }, async (_, w) => { while (queue.length) await queue.shift()(w) }))
}

const T0 = Date.now()
const checks = []
for (const w of typecheckWs) checks.push(() => run(`typecheck ${WS[w]}`, npm, ['run', 'typecheck', '-w', WS[w]]))
for (const [w, files] of Object.entries(relatedBy)) checks.push(() => run(`vitest related ${WS[w]}`, npx, ['vitest', 'related', '--run', '--passWithNoTests', '--retry=1', ...files], { cwd: path.join(REPO, w) }))
if (tsGen && !flag('no-cargo')) checks.push(() => run('ts-gen parity', process.execPath, ['scripts/ts-gen.mjs', '--check']))
if (lintUi) checks.push(() => run('lint-ui-strings', process.execPath, ['--test', 'scripts/lint-ui-strings.test.mjs']).then(() => run('lint-ui-strings scan', process.execPath, ['scripts/lint-ui-strings.mjs'])))
if (lintIds) checks.push(() => run('lint-test-ids', process.execPath, ['--test', 'scripts/lint-test-ids.test.mjs']).then(() => run('lint-test-ids scan', process.execPath, ['scripts/lint-test-ids.mjs'])))
if (lintFeedback) checks.push(() => run('lint-feedback', process.execPath, ['--test', 'scripts/lint-feedback.test.mjs']).then(() => run('lint-feedback scan', process.execPath, ['scripts/lint-feedback.mjs'])))
if (bridgeScan) checks.push(() => run('check-no-bridge', process.execPath, ['--test', 'scripts/check-no-bridge.test.mjs']))
if (e2eNative) checks.push(() => run('e2e-native lib', process.execPath, ['--test', 'lib/*.test.mjs', 'perf/*.test.mjs', 'fixtures/*.test.mjs'], { cwd: path.join(REPO, 'apps/e2e-native') }))
if (e2eCoverage) checks.push(() => run('e2e-coverage', process.execPath, ['--test', 'scripts/e2e-coverage.test.mjs']).then(() => run('e2e-coverage scan', process.execPath, ['scripts/e2e-coverage.mjs'])))
if (qaRemote) checks.push(() => run('qa-remote selftest', process.execPath, ['--test', 'scripts/qa-remote.test.mjs']).then(() => run('qa-remote selftest cli', process.execPath, ['scripts/qa-remote.mjs', '--selftest'])))
if (!flag('no-cargo')) {
  if (crates.size) checks.push(() => run(`cargo test ${[...crates].join(' ')}`, 'cargo', ['test', '--no-fail-fast', '-j', String(threads), ...[...crates].flatMap((c) => ['-p', c])], { cwd: path.join(REPO, 'apps/core') }))
}
for (const st of nativeSteps) if (!st.skip && !(st.id === 'golden' && flag('no-cargo'))) checks.push(() => run(st.name, st.cmd === 'node' ? process.execPath : st.cmd === './gradlew' && process.platform === 'win32' ? '.\\gradlew.bat' : st.cmd, st.args, { cwd: path.join(REPO, st.cwd) }))
await pool(checks, Math.max(2, Math.min(4, Math.floor(threads / 2))))

const fails = results.filter((r) => !r.ok)
for (const r of fails) {
  const lines = r.out.split('\n').filter((l) => /FAIL|Error|error\[|error TS|✗|×|panicked|AssertionError/.test(l)).slice(0, 25)
  console.log(`\n── ${r.name} ──\n${(lines.length ? lines : r.out.split('\n').slice(-25)).join('\n')}`)
}
console.log(`\n${results.length - fails.length}/${results.length} pass · ${((Date.now() - T0) / 1000).toFixed(0)}s`)
process.exit(fails.length ? 1 : 0)
