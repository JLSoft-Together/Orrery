import { spawn, execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import net from 'node:net'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { inDirWin, isOrreryWin, listWinProcs, sweepWin, winExeVersion } from './lib/e2e-baseline-win.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const E2E_DIR = path.join(REPO, 'apps/shell/e2e')
export const HELPERS = new Set(['cdp', 'run', 'ui-gen'])
export const CLASSIC_ONLY = new Set(['v25', 'tier2', 'extensions', 'push', 'split-diff', 'v70-tools'])
export const TAURI_ONLY = {
  'desktop-only': 'desktop-only: checks the Tauri shim, not applicable to the embedded UI',
  csp: 'csp: Tauri webview CSP',
  'window-restore': 'window-restore: Tauri window state restore',
  'v111q-launch-argv': 'v111q-launch-argv: Tauri launch argv handling',
}
export const COLUMNS = ['script', 'run1', 'run2', 'run3', 'result', 'applies_embed', 'reason']
export const RUNS = 3
const DEFAULT_TIMEOUT_S = 900
const BASE_PORT = 4399
const BASE_DBG = 9333

export function listScripts(dir = E2E_DIR) {
  return readdirSync(dir).filter((f) => f.endsWith('.cjs')).map((f) => f.slice(0, -4)).filter((n) => !HELPERS.has(n)).sort()
}

export function classify(name) {
  if (TAURI_ONLY[name]) return { applies: 'no', reason: TAURI_ONLY[name] }
  if (CLASSIC_ONLY.has(name)) return { applies: 'no', reason: 'CLASSIC_ONLY: runs only on the classic UI, not on the embedded UI' }
  return { applies: 'yes', reason: '' }
}

export function groupOf(name) {
  if (name === 'v103-polish') return 'polish'
  if (/^v101-/.test(name)) return 'disk'
  const m = name.match(/^(v\d+[a-z]?|p\d|t\d)(-|$)/)
  return m ? m[1] : name
}

export function analyze(stdout, code, timedOut) {
  if (timedOut) return { status: 'fail', note: 'timeout' }
  const lines = stdout.split('\n')
  const fails = lines.filter((l) => /^FAIL /.test(l))
  const passes = lines.filter((l) => /^PASS /.test(l)).length
  if (fails.length) return { status: 'fail', note: fails[0].slice(0, 120) }
  if (code !== 0) return { status: 'fail', note: `exit ${code}` }
  if (!passes) return { status: 'fail', note: 'no PASS line' }
  return { status: 'pass', note: '' }
}

export function resultOf(runs) {
  const done = runs.filter(Boolean)
  if (done.length < RUNS) return ''
  const p = done.filter((r) => r === 'pass').length
  return p === RUNS ? 'pass' : p === 0 ? 'fail' : 'flaky'
}

const csvCell = (v) => (/[",\n]/.test(v) ? `"${v.replaceAll('"', '""')}"` : v)

export function toCsv(rows) {
  const lines = [COLUMNS.join(',')]
  for (const r of rows) {
    const c = classify(r.script)
    const reason = [c.reason, r.note].filter(Boolean).join('; ')
    lines.push([r.script, ...[0, 1, 2].map((i) => r.runs[i] || ''), resultOf(r.runs), c.applies, reason].map(csvCell).join(','))
  }
  return `${lines.join('\n')}\n`
}

function splitCsvLine(line) {
  const out = []
  let cur = ''
  let q = false
  for (let i = 0; i < line.length; i++) {
    const ch = line[i]
    if (q) {
      if (ch === '"' && line[i + 1] === '"') { cur += '"'; i++ } else if (ch === '"') q = false
      else cur += ch
    } else if (ch === '"') q = true
    else if (ch === ',') { out.push(cur); cur = '' } else cur += ch
  }
  out.push(cur)
  return out
}

export function parseCsv(text) {
  const [head, ...rest] = text.split('\n').filter(Boolean)
  if (!head || head !== COLUMNS.join(',')) return []
  return rest.map((l) => {
    const c = splitCsvLine(l)
    const c0 = classify(c[0])
    const note = c[6] && c0.reason && c[6].startsWith(c0.reason) ? c[6].slice(c0.reason.length).replace(/^; /, '') : c0.reason ? '' : c[6] || ''
    return { script: c[0], runs: [c[1], c[2], c[3]].map((x) => x || ''), note }
  })
}

export function isDone(row) {
  return !!row && row.runs.filter(Boolean).length >= RUNS
}

export function parseArgs(argv) {
  const o = { jobs: null, only: null, resume: false, dry: false, exe: null, csv: null, runs: RUNS, timeout: DEFAULT_TIMEOUT_S, log: null, allowVersion: false }
  for (let i = 0; i < argv.length; i++) {
    const [k, inline] = argv[i].split(/=(.*)/s)
    const val = () => inline ?? argv[++i]
    if (k === '--dry') o.dry = true
    else if (k === '--resume') o.resume = true
    else if (k === '--allow-version') o.allowVersion = true
    else if (k === '--jobs') o.jobs = Number(val())
    else if (k === '--only') o.only = val().split(',').map((s) => s.trim()).filter(Boolean)
    else if (k === '--exe') o.exe = val()
    else if (k === '--csv') o.csv = val()
    else if (k === '--runs') o.runs = Number(val())
    else if (k === '--timeout') o.timeout = Number(val())
    else if (k === '--log') o.log = val()
    else throw new Error(`unknown arg ${argv[i]}`)
  }
  return o
}

export function jobsFor(requested, env = process.env, cpus = os.cpus().length) {
  const budget = Number(env.JIN_MAX_THREADS) || cpus
  const base = requested || Math.floor(budget / 3)
  return Math.max(1, Math.min(3, base, budget))
}

const platformName = () => ({ darwin: 'mac', win32: 'win' })[process.platform] || process.platform
const defaultExe = () => (process.platform === 'darwin' ? '/Applications/Orrery.app/Contents/MacOS/Orrery' : process.platform === 'win32' && process.env.LOCALAPPDATA ? path.join(process.env.LOCALAPPDATA, 'Orrery', 'Orrery.exe') : null)
const defaultCsv = () => path.join(REPO, 'docs/qa/native', `e2e-baseline-4.1-${platformName()}.csv`)

function sampleRows(names) {
  return names.slice(0, 3).map((script, i) => ({ script, runs: i === 2 ? ['pass', 'fail', 'pass'] : ['pass', 'pass', 'pass'], note: i === 2 ? 'FAIL sample check' : '' }))
}

function listProcs() {
  const out = process.platform === 'win32'
    ? listWinProcs().map((p) => ({ pid: p.pid, ppid: p.ppid, cmd: p.name, exe: p.exe }))
    : execFileSync('ps', ['-A', '-o', 'pid=,ppid=,command='], { encoding: 'utf8', maxBuffer: 64 << 20 }).split('\n').map((l) => l.trim().match(/^(\d+)\s+(\d+)\s+(.*)$/)).filter(Boolean).map((m) => ({ pid: Number(m[1]), ppid: Number(m[2]), cmd: m[3] }))
  return out
}

const isOrrery = (cmd) => (process.platform === 'darwin' ? /\.app\/Contents\/MacOS\/(Orrery|orrery-)/.test(cmd) : isOrreryWin(cmd))

function ownProcs(exe) {
  const all = listProcs()
  const own = all.filter((p) => isOrrery(p.cmd) && (process.platform !== 'win32' || inDirWin(p.exe, path.dirname(exe))))
  const ids = new Set(own.map((p) => p.pid))
  const roots = own.filter((p) => !ids.has(p.ppid)).map((p) => p.pid)
  return { own, roots, all }
}

export function descendants(procs, root) {
  const kids = new Map()
  for (const p of procs) (kids.get(p.ppid) || kids.set(p.ppid, []).get(p.ppid)).push(p.pid)
  const out = []
  const walk = (pid) => { for (const k of kids.get(pid) || []) { out.push(k); walk(k) } }
  walk(root)
  return out
}

export function e2eOwned(envCmd, out) {
  return envCmd.includes(`CCM_E2E_OUT=${out}`) || /CCM_DATA_DIR=\S*\/ccm-e2e[^\s/]*\//.test(envCmd)
}

function sweepLeaks(out, keep, rootPid, startMs, exeDir) {
  if (process.platform === 'win32') return sweepWin({ keep, rootPid, out, self: process.pid, startMs, exeDir })
  const rows = execFileSync('ps', ['-E', '-ww', '-A', '-o', 'pid=,command='], { encoding: 'utf8', maxBuffer: 256 << 20 }).split('\n')
  let n = 0
  for (const l of rows) {
    const m = l.trim().match(/^(\d+)\s+(.*)$/)
    if (!m) continue
    const pid = Number(m[1])
    if (pid === process.pid || keep.has(pid) || !e2eOwned(m[2], out)) continue
    try { process.kill(pid, 'SIGKILL'); n++ } catch {}
  }
  return n
}

const rmQuiet = (p) => { try { rmSync(p, { recursive: true, force: true, maxRetries: 20, retryDelay: 300 }) } catch {} }
const alive = (pid) => { try { process.kill(pid, 0); return true } catch (e) { return e.code === 'EPERM' } }
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const stamp = () => new Date().toTimeString().slice(0, 8)

function portBusy(port) {
  return new Promise((res) => {
    const s = net.connect({ port, host: '127.0.0.1' })
    s.once('connect', () => { s.destroy(); res(true) })
    s.once('error', () => res(false))
  })
}

function exeVersion(exe) {
  if (process.platform === 'win32') return winExeVersion(exe)
  if (process.platform !== 'darwin') return null
  const plist = path.resolve(path.dirname(exe), '..', 'Info.plist')
  if (!existsSync(plist)) return null
  return execFileSync('/usr/libexec/PlistBuddy', ['-c', 'Print CFBundleShortVersionString', plist], { encoding: 'utf8' }).trim()
}

function runOnce(name, slot, n, opts, env) {
  const out = path.join(os.tmpdir(), 'ccm-e2e-baseline', `slot${slot}-${Date.now().toString(36)}`)
  rmQuiet(out)
  mkdirSync(out, { recursive: true })
  const t0 = Date.now()
  return new Promise((resolve) => {
    let buf = ''
    const child = spawn(process.execPath, [path.join(E2E_DIR, `${name}.cjs`)], {
      cwd: REPO,
      detached: process.platform !== 'win32',
      stdio: ['ignore', 'pipe', 'pipe'],
      env: { ...process.env, ...env, CCM_E2E_PORT: String(BASE_PORT + slot * 10), CCM_E2E_DBG: String(BASE_DBG + slot * 10), CCM_E2E_OUT: out, CCM_E2E_SHELL_EXE: opts.exe, ...(CLASSIC_ONLY.has(name) ? { CCM_E2E_UI: 'classic' } : {}) },
    })
    child.stdout.on('data', (d) => { buf += d; if (buf.length > 400000) buf = buf.slice(-200000) })
    child.stderr.on('data', (d) => { buf += d; if (buf.length > 400000) buf = buf.slice(-200000) })
    let timedOut = false
    const timer = setTimeout(() => {
      timedOut = true
      const kin = descendants(listProcs(), child.pid)
      for (const p of [...kin, child.pid]) { try { process.kill(p, 'SIGKILL') } catch {} }
    }, opts.timeout * 1000)
    child.on('close', (code) => {
      clearTimeout(timer)
      if (process.platform !== 'win32') { try { process.kill(-child.pid, 'SIGKILL') } catch {} }
      const swept = sweepLeaks(out, opts.keep, child.pid, t0 - 2000, path.dirname(opts.exe))
      if (swept) console.log(`[${stamp()}] ${name} run${n + 1}: swept ${swept} leaked pids`)
      rmQuiet(out)
      resolve({ ...analyze(buf, code, timedOut), s: ((Date.now() - t0) / 1000).toFixed(1), tail: buf.split('\n').slice(-40).join('\n') })
    })
  })
}

async function waitPortsFree(slot) {
  for (const p of [BASE_PORT + slot * 10, BASE_DBG + slot * 10]) {
    for (let i = 0; i < 60 && (await portBusy(p)); i++) {
      if (i === 0) console.log(`[${stamp()}] port ${p} still held, waiting`)
      await sleep(2000)
    }
  }
}

async function waitForLoad() {
  const cpus = os.cpus().length
  for (let i = 0; os.loadavg()[0] / cpus > 0.9 && i < 60; i++) {
    if (i === 0) console.log(`[${stamp()}] load > 90%, waiting`)
    await sleep(10000)
  }
}

function saveCsv(file, rows, names) {
  const ordered = names.map((n) => rows.get(n)).filter(Boolean)
  mkdirSync(path.dirname(file), { recursive: true })
  const tmp = `${file}.tmp`
  writeFileSync(tmp, toCsv(ordered))
  renameSync(tmp, file)
}

async function main() {
  const opts = parseArgs(process.argv.slice(2))
  const all = listScripts()
  const names = opts.only ? opts.only.map((n) => { if (!all.includes(n)) throw new Error(`unknown script ${n}`); return n }) : all
  const csv = opts.csv ? path.resolve(opts.csv) : defaultCsv()
  if (opts.dry) {
    console.log(`scripts: ${all.length} (apps/shell/e2e/*.cjs minus ${[...HELPERS].join(', ')}); spec says 131`)
    const groups = {}
    for (const n of all) { const c = classify(n); const g = groupOf(n); groups[g] = (groups[g] || 0) + 1; console.log(`${n}\tgroup=${g}\tapplies_embed=${c.applies}${c.reason ? `\t${c.reason}` : ''}`) }
    console.log(`\nno: ${all.filter((n) => classify(n).applies === 'no').length}, yes: ${all.filter((n) => classify(n).applies === 'yes').length}; groups: ${Object.entries(groups).map(([g, c]) => `${g}=${c}`).join(' ')}`)
    console.log(`jobs=${jobsFor(opts.jobs)} runs=${opts.runs} timeout=${opts.timeout}s exe=${opts.exe || defaultExe()} csv=${csv}\n\nsample csv:`)
    process.stdout.write(toCsv(sampleRows(all)))
    return
  }
  opts.exe = path.resolve(opts.exe || defaultExe() || '')
  if (!opts.exe || !existsSync(opts.exe)) throw new Error('--exe required and must exist')
  const ver = exeVersion(opts.exe)
  if (ver !== null && ver !== '4.1.0' && !opts.allowVersion) throw new Error(`app version ${ver}, expected 4.1.0 (--allow-version to override)`)
  const jobs = jobsFor(opts.jobs)
  const rows = new Map()
  if (opts.resume && existsSync(csv)) for (const r of parseCsv(readFileSync(csv, 'utf8'))) rows.set(r.script, r)
  const todo = names.filter((n) => !(opts.resume && isDone(rows.get(n))))
  const startProcs = ownProcs(opts.exe)
  const staleRoot = path.join(os.tmpdir(), 'ccm-e2e-baseline')
  if (existsSync(staleRoot)) for (const d of readdirSync(staleRoot)) { try { rmSync(path.join(staleRoot, d), { recursive: true, force: true }) } catch {} }
  const protectedPids = startProcs.own.map((p) => p.pid)
  const guardPids = startProcs.roots
  opts.keep = new Set(protectedPids)
  console.log(`[${stamp()}] platform=${platformName()} exe=${opts.exe} version=${ver ?? '?'} jobs=${jobs} todo=${todo.length}/${names.length} protected pids=${protectedPids.join(',') || '-'}`)
  for (let s = 0; s < jobs; s++) await waitPortsFree(s)
  for (let s = 0; s < jobs; s++) for (const p of [BASE_PORT + s * 10, BASE_DBG + s * 10]) if (await portBusy(p)) throw new Error(`port ${p} busy, stop`)
  let abort = null
  const guard = () => { const dead = guardPids.filter((p) => !alive(p)); if (dead.length) abort = `protected Orrery pid died: ${dead.join(',')}` }
  const logDir = path.join(REPO, '.jin/logs/e2e-baseline-out')
  mkdirSync(logDir, { recursive: true })
  const T0 = Date.now()
  const free = Array.from({ length: jobs }, (_, i) => i)
  const queue = [...todo]
  const worker = async () => {
    while (queue.length && !abort) {
      const name = queue.shift()
      const slot = free.shift()
      const row = rows.get(name) && !isDone(rows.get(name)) ? { ...rows.get(name), runs: ['', '', ''] } : { script: name, runs: ['', '', ''], note: '' }
      for (let n = 0; n < opts.runs && !abort; n++) {
        await waitForLoad()
        await waitPortsFree(slot)
        const r = await runOnce(name, slot, n, opts, {})
        guard()
        row.runs[n] = r.status
        if (r.note && !row.note) row.note = r.note
        writeFileSync(path.join(logDir, `${name}-run${n + 1}.log`), r.tail)
        console.log(`[${stamp()}] ${name} run${n + 1}: ${r.status} (${r.s}s)${r.note ? ` ${r.note}` : ''}`)
      }
      if (!abort) { rows.set(name, row); saveCsv(csv, rows, all) }
      free.push(slot)
    }
  }
  await Promise.all(Array.from({ length: jobs }, worker))
  await sleep(5000)
  const end = ownProcs(opts.exe)
  const mine = new Set([...protectedPids, ...guardPids.flatMap((r) => descendants(end.all, r))])
  const leaked = end.own.filter((p) => !mine.has(p.pid)).map((p) => p.pid)
  if (abort) console.log(`ABORT: ${abort}`)
  const tally = { pass: 0, fail: 0, flaky: 0 }
  for (const r of rows.values()) if (resultOf(r.runs)) tally[resultOf(r.runs)]++
  const applies = { yes: 0, no: 0 }
  for (const r of rows.values()) applies[classify(r.script).applies]++
  console.log(`[${stamp()}] done ${rows.size}/${all.length} scripts in ${((Date.now() - T0) / 60000).toFixed(1)} min: pass=${tally.pass} fail=${tally.fail} flaky=${tally.flaky}; applies_embed yes=${applies.yes} no=${applies.no}; leaked orrery pids=${leaked.join(',') || '-'}; csv=${csv}`)
  process.exit(abort ? 2 : 0)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((e) => { console.error(e.message); process.exit(1) })
}
