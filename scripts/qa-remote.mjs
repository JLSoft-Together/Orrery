import { spawn } from 'node:child_process'
import { createWriteStream, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const MIN_FILE = path.join(REPO, 'scripts/qa-remote.min.json')
const ALL = ['pwa', 'rust', 'host', 'e2e', 'mobile', 'android']
const DEFAULT = ['pwa', 'rust', 'e2e', 'mobile', 'android']

export const HELP = `node scripts/qa-remote.mjs [--only=pwa,rust,host,e2e,mobile,android] [--no-mobile] [--gradle] [--browsers=chromium,webkit] [--no-build] [--rust-filter=remote::] [--exe=<native app>] [--real-phone] [--selftest] [--update-min]
  pwa     vitest @ccm/pwa + vue-tsc
  rust    cargo test --locked -j <JIN_MAX_THREADS> -p host-core <filter> and -p core-remote-proto (apps/core); 0 test matched = FAIL, pass count below scripts/qa-remote.min.json = FAIL (ratchet, only goes up)
  host    scenarios remote-host-real + mcp-tools-matrix on the native QA build (fake phone, loopback relay); needs --exe=<path> or ORRERY_E2E_EXE, else listed as skipped
  e2e     PWA E2E scenario=remote (pair, layout 375/390/430, chat default, Fit screen, chat steps)
  mobile  node apps/mobile/scripts/check.mjs (Flutter, until cutover)
  android node --test scripts/dist-tauri.test.mjs apps/android/tool/tool.test.mjs; with --gradle also ./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug (apps/android, needs a prior Rust build)
  --selftest    check the verdict logic with canned cargo output (0 test matched must FAIL); no build, no network
  --real-phone  print the manual steps to pair one real phone and run the same host scenario
  --update-min  raise scripts/qa-remote.min.json to the pass counts of this run (never lowers)
Log: .jin/logs/qa-remote-<time>.log, failure shots: .jin/logs/qa-remote-<time>-shots/`

export function parseCargo(text) {
  const sums = [...text.matchAll(/test result: (\w+)\. (\d+) passed; (\d+) failed/g)]
  return {
    suites: sums.length,
    pass: sums.reduce((n, m) => n + Number(m[2]), 0),
    fail: sums.reduce((n, m) => n + Number(m[3]), 0),
  }
}

export function verdictRust({ code, tail, min, pkg, filter }) {
  const c = parseCargo(tail)
  if (c.fail > 0) return { ok: false, pass: c.pass, note: `${pkg}: ${c.pass} pass, ${c.fail} fail (${filter})` }
  if (c.pass === 0) return { ok: false, pass: 0, note: `${pkg}: ${c.suites ? '0 test matched' : `exit ${code}, no test summary`} (${filter}) = FAIL` }
  if (code !== 0) return { ok: false, pass: c.pass, note: `${pkg}: ${c.pass} pass but exit ${code}` }
  if (min !== undefined && c.pass < min) return { ok: false, pass: c.pass, note: `${pkg}: ${c.pass} pass < min ${min} (ratchet) = FAIL` }
  return { ok: true, pass: c.pass, note: `${pkg}: ${c.pass} pass${min !== undefined ? ` (min ${min})` : ''}` }
}

export function verdictHost(text, code) {
  const rows = [...text.matchAll(/^(pass|fail|flaky|skip)\s+(\S+)/gm)].map((m) => ({ status: m[1], id: m[2] }))
  const sum = text.match(/pass (\d+)\s+fail (\d+)\s+flaky (\d+)\s+skip (\d+)/)
  if (!sum) return { ok: false, note: `exit ${code}, no summary` }
  const [pass, fail, flaky, skip] = sum.slice(1).map(Number)
  const bad = rows.filter((r) => r.status === 'fail').map((r) => r.id)
  if (pass + flaky === 0 && fail === 0) return { ok: false, note: `0 scenario ran (${skip} skipped) = FAIL` }
  return { ok: code === 0 && fail === 0, note: `${pass} pass, ${fail} fail, ${flaky} flaky, ${skip} skip${bad.length ? `: ${bad.join(', ')}` : ''}` }
}

export function raiseMin(min, passes) {
  const next = { ...min }
  let changed = false
  for (const [k, v] of Object.entries(passes)) {
    if (v > (next[k] ?? 0)) {
      next[k] = v
      changed = true
    }
  }
  return { next, changed }
}

export function selftest() {
  const results = []
  const check = (name, got, want) => results.push({ name, ok: got === want, got, want })
  const zero = 'running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out'
  const good = 'test result: ok. 120 passed; 0 failed; 0 ignored'
  const bad = 'test result: FAILED. 10 passed; 2 failed; 0 ignored'
  const two = `${good}\ntest result: ok. 30 passed; 0 failed; 0 ignored`
  const args = { pkg: 'host-core', filter: 'remote::' }
  check('0 test matched exit 0 is FAIL', verdictRust({ ...args, code: 0, tail: zero }).ok, false)
  check('no summary is FAIL', verdictRust({ ...args, code: 0, tail: '' }).ok, false)
  check('compile error is FAIL', verdictRust({ ...args, code: 101, tail: 'error[E0432]' }).ok, false)
  check('failed test is FAIL', verdictRust({ ...args, code: 101, tail: bad }).ok, false)
  check('pass with exit 0 is OK', verdictRust({ ...args, code: 0, tail: good }).ok, true)
  check('sums several suites', verdictRust({ ...args, code: 0, tail: two }).pass, 150)
  check('below ratchet is FAIL', verdictRust({ ...args, code: 0, tail: good, min: 200 }).ok, false)
  check('at ratchet is OK', verdictRust({ ...args, code: 0, tail: good, min: 120 }).ok, true)
  check('pass but exit 1 is FAIL', verdictRust({ ...args, code: 1, tail: good }).ok, false)
  check('host: all skipped is FAIL', verdictHost('skip  remote-host-real 9ms x\npass 0  fail 0  flaky 0  skip 1', 0).ok, false)
  check('host: pass is OK', verdictHost('pass  remote-host-real 90ms\npass 1  fail 0  flaky 0  skip 0', 0).ok, true)
  check('host: fail is FAIL', verdictHost('fail  remote-host-real 9ms x\npass 0  fail 1  flaky 0  skip 0', 1).ok, false)
  check('host: no summary is FAIL', verdictHost('', 1).ok, false)
  check('ratchet only rises', JSON.stringify(raiseMin({ a: 10 }, { a: 5, b: 3 }).next), '{"a":10,"b":3}')
  check('ratchet unchanged', raiseMin({ a: 10 }, { a: 10 }).changed, false)
  return results
}

function readMin() {
  try {
    return JSON.parse(readFileSync(MIN_FILE, 'utf8'))
  } catch {
    return {}
  }
}

async function main() {
  const argv = process.argv.slice(2)
  const flag = (name) => argv.includes(`--${name}`)
  const opt = (name) => argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3)

  if (flag('help') || flag('h')) {
    console.log(HELP)
    return 0
  }
  if (flag('selftest')) {
    const r = selftest()
    for (const x of r) console.log(`${x.ok ? 'OK  ' : 'FAIL'} ${x.name}${x.ok ? '' : ` (got ${x.got}, want ${x.want})`}`)
    const bad = r.filter((x) => !x.ok).length
    console.log(`qa-remote selftest: ${r.length - bad} ok, ${bad} fail`)
    return bad ? 1 : 0
  }
  if (flag('real-phone')) {
    console.log(['1. Build and install the QA build on this machine (owner does it), start it with a sandbox data dir.', '2. Settings, Remote: turn on, scan the QR with Orrery Remote on a phone plugged in to this machine.', '3. node scripts/qa-remote.mjs --only=host --exe=<QA build>  (fake phone) and repeat the same steps on the real phone: summary, ws.patch after a seed change, push with 3 masked labels, tap a label types the key.', '4. Record the result in docs/qa/native/gates/G10-<date>.md.'].join('\n'))
    return 0
  }

  const only = opt('only') ? opt('only').split(',').map((s) => s.trim()) : DEFAULT
  const parts = ALL.filter((p) => only.includes(p) && !(p === 'mobile' && flag('no-mobile')))
  const stamp = new Date().toISOString().replace(/[-:]/g, '').replace('T', '-').slice(0, 15)
  const logDir = path.join(REPO, '.jin/logs')
  mkdirSync(logDir, { recursive: true })
  const logFile = path.join(logDir, `qa-remote-${stamp}.log`)
  const shotDir = path.join(logDir, `qa-remote-${stamp}-shots`)
  const log = createWriteStream(logFile)
  const win = process.platform === 'win32'
  const threads = process.env.JIN_MAX_THREADS || String(Math.max(1, Math.min(4, Math.floor(os.cpus().length * 0.5))))

  const run = (title, cmd, args, opts = {}) =>
    new Promise((resolve) => {
      log.write(`\n===== ${title}: ${cmd} ${args.join(' ')}\n`)
      const child = spawn(cmd, args, { cwd: opts.cwd ?? REPO, env: { ...process.env, JIN_RAW: '1', FORCE_COLOR: '0', NO_COLOR: '1', ...opts.env }, shell: win && cmd !== process.execPath })
      let tail = ''
      const take = (d) => {
        const s = String(d).replace(/\x1b\[[0-9;]*m/g, '')
        log.write(s)
        tail = (tail + s).slice(-20000)
      }
      child.stdout.on('data', take)
      child.stderr.on('data', take)
      child.on('close', (code) => resolve({ code: code ?? 1, tail }))
    })

  const pick = (text, re) => {
    const m = text.match(re)
    return m ? m[0].replace(/\s+/g, ' ').trim() : ''
  }

  const results = []
  const part = async (name, fn) => {
    const t = Date.now()
    const r = await fn()
    results.push({ name, ok: r.ok, note: r.note, skipped: r.skipped, s: ((Date.now() - t) / 1000).toFixed(0) })
  }

  if (parts.includes('pwa')) {
    await part('pwa vitest', async () => {
      const r = await run('vitest', 'npm', ['test', '-w', '@ccm/pwa'])
      return { ok: r.code === 0, note: pick(r.tail, /Tests\s+[^\n]+/g) || `exit ${r.code}` }
    })
    await part('pwa typecheck', async () => {
      const r = await run('vue-tsc', 'npm', ['run', 'typecheck', '-w', '@ccm/pwa'])
      return { ok: r.code === 0, note: r.code === 0 ? 'clean' : (r.tail.match(/error TS\d+/g) ?? []).length + ' errors' }
    })
  }

  if (parts.includes('rust')) {
    await part('rust remote', async () => {
      const filter = opt('rust-filter') ?? 'remote::'
      const min = readMin()
      const passes = {}
      const notes = []
      let ok = true
      const plan = [
        ['host-core', ['test', '--locked', '-j', threads, '-p', 'host-core', filter]],
        ['core-remote-proto', ['test', '--locked', '-j', threads, '-p', 'core-remote-proto']],
      ]
      for (const [pkg, args] of plan) {
        const r = await run(`cargo ${pkg}`, 'cargo', args, { cwd: path.join(REPO, 'apps/core') })
        const v = verdictRust({ code: r.code, tail: r.tail, min: min[pkg], pkg, filter: pkg === 'host-core' ? filter : 'all' })
        passes[pkg] = v.pass
        notes.push(v.note)
        ok = ok && v.ok
      }
      if (ok && flag('update-min')) {
        const { next, changed } = raiseMin(min, passes)
        if (changed) {
          writeFileSync(MIN_FILE, `${JSON.stringify(next, null, 2)}\n`)
          notes.push('min raised')
        }
      }
      return { ok, note: notes.join('\n       ') }
    })
  }

  if (parts.includes('host')) {
    await part('native host remote', async () => {
      const exe = opt('exe') || process.env.ORRERY_E2E_EXE
      if (!exe) return { ok: true, skipped: true, note: 'skipped: no --exe / ORRERY_E2E_EXE (needs the native QA build)' }
      if (!existsSync(exe)) return { ok: false, note: `exe not found: ${exe}` }
      const r = await run('host', process.execPath, ['apps/e2e-native/run.mjs', '--exe', exe, '--only', 'remote-host-real,mcp-tools-matrix'])
      const v = verdictHost(r.tail, r.code)
      return v
    })
  }

  if (parts.includes('e2e')) {
    await part('pwa e2e remote', async () => {
      const args = ['apps/pwa/e2e/run.mjs', '--scenario=remote', `--browsers=${opt('browsers') ?? 'chromium,webkit'}`, `--failDir=${shotDir}`]
      if (flag('no-build')) args.push('--no-build')
      const r = await run('e2e', process.execPath, args)
      const fails = [...r.tail.matchAll(/^FAIL (.+)$/gm)].map((m) => m[1].slice(0, 160))
      return { ok: r.code === 0, note: [pick(r.tail, /e2e: [^\n]+/g) || `exit ${r.code}`, ...fails.slice(0, 4)].join('\n       ') }
    })
  }

  if (parts.includes('mobile')) {
    await part('mobile check', async () => {
      const script = path.join(REPO, 'apps/mobile/scripts/check.mjs')
      if (!existsSync(script)) return { ok: false, note: 'apps/mobile/scripts/check.mjs missing' }
      const r = await run('mobile', process.execPath, [script], { cwd: path.join(REPO, 'apps/mobile') })
      const lines = r.tail.split(/\r?\n/).filter((l) => /^(OK|FAIL)/.test(l))
      return { ok: r.code === 0, note: lines.slice(0, 4).join('\n       ') || `exit ${r.code}` }
    })
  }

  if (parts.includes('android')) {
    await part('android tool tests', async () => {
      const r = await run('android-tool', process.execPath, ['--test', 'scripts/dist-tauri.test.mjs', 'apps/android/tool/tool.test.mjs'])
      const fail = pick(r.tail, /# fail \d+/)
      return { ok: r.code === 0, note: [pick(r.tail, /# pass \d+/), fail].filter(Boolean).join(', ') || `exit ${r.code}` }
    })
    if (flag('gradle')) {
      await part('android gradle', async () => {
        const gradlew = win ? 'gradlew.bat' : './gradlew'
        const r = await run('gradle', gradlew, ['--console=plain', '-Porrery.skipRust=true', ':app:testDebugUnitTest', ':app:verifyRoborazziDebug'], { cwd: path.join(REPO, 'apps/android') })
        return { ok: r.code === 0, note: pick(r.tail, /BUILD (SUCCESSFUL|FAILED)[^\n]*/) || `exit ${r.code}` }
      })
    }
  }

  log.end()
  for (const r of results) console.log(`${r.skipped ? 'SKIP' : r.ok ? 'OK  ' : 'FAIL'} ${r.name} (${r.s}s) ${r.note}`)
  const bad = results.filter((r) => !r.ok).length
  console.log(`qa-remote: ${results.length - bad} ok, ${bad} fail; log ${path.relative(REPO, logFile)}${bad && existsSync(shotDir) ? `; shots ${path.relative(REPO, shotDir)}` : ''}`)
  return bad ? 1 : 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().then((code) => {
    process.exitCode = code
  })
}
