import { execFile } from 'node:child_process'
import { appendFileSync, mkdirSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { promisify } from 'node:util'
import { Sampler, classify, csvHeader, csvRow, findRoot, parseFootprint, parseLsofCount, parsePsTable, parsePsThreads, parseWinCsv } from './core.mjs'

const run = promisify(execFile)

const WIN_SCRIPT =
  "Get-CimInstance Win32_Process | ForEach-Object { '{0},{1},{2},{3},{4},{5},{6},{7}' -f $_.ProcessId,$_.ParentProcessId,($_.Name -replace ',',''),$_.PrivatePageCount,$_.WorkingSetSize,([int64]$_.UserModeTime+[int64]$_.KernelModeTime),$_.ThreadCount,$_.HandleCount }"

export const osName = () => (process.platform === 'win32' ? 'win' : process.platform === 'darwin' ? 'mac' : 'linux')

async function tryRun(cmd, args, timeout = 15000) {
  try {
    const { stdout } = await run(cmd, args, { timeout, maxBuffer: 64 * 1024 * 1024 })
    return stdout
  } catch (e) {
    return e && typeof e.stdout === 'string' ? e.stdout : ''
  }
}

export async function listProcs() {
  if (process.platform === 'win32') {
    const out = await tryRun('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', WIN_SCRIPT], 30000)
    return parseWinCsv(out)
  }
  return parsePsTable(await tryRun('ps', ['-axo', 'pid=,ppid=,rss=,cputime=,comm=']))
}

async function enrichMac(roles) {
  const all = Object.values(roles).flat()
  if (!all.length) return
  const ids = all.map((p) => p.pid)
  const fp = parseFootprint(await tryRun('footprint', ids.flatMap((i) => ['-p', String(i)]), 30000))
  const th = parsePsThreads(await tryRun('ps', ['-M', '-p', ids.join(',')]))
  const fds = parseLsofCount(await tryRun('lsof', ['-n', '-P', '-p', ids.join(',')], 30000))
  for (const p of all) {
    if (fp.has(p.pid)) p.privateMb = fp.get(p.pid)
    if (th.has(p.pid)) p.threads = th.get(p.pid)
    if (fds.has(p.pid)) p.fds = fds.get(p.pid)
  }
}

export async function collect({ rootPid, nameRe, webviewScope }) {
  const procs = await listProcs()
  const root = rootPid ?? findRoot(procs, nameRe)
  if (root == null || !procs.some((p) => p.pid === root)) return null
  const roles = classify(procs, root, webviewScope ?? 'tree')
  if (process.platform === 'darwin') await enrichMac(roles)
  return { rootPid: root, roles }
}

export function createSampler(opts) {
  const s = new Sampler()
  const t0 = process.hrtime.bigint()
  let root = opts.rootPid ?? null
  return {
    get rootPid() {
      return root
    },
    async sample(extra = {}) {
      const c = await collect({ ...opts, rootPid: root })
      if (!c) return null
      root = c.rootPid
      const tSec = Number(process.hrtime.bigint() - t0) / 1e9
      return s.tick(c.roles, tSec, new Date(), extra)
    },
  }
}

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

export function parseArgs(argv) {
  const out = {}
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (!a.startsWith('--')) continue
    const [k, v] = a.slice(2).split('=')
    out[k] = v !== undefined ? v : argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[++i] : 'true'
  }
  return out
}

export function lowPriority() {
  try {
    os.setPriority(0, process.platform === 'win32' ? os.constants.priority.PRIORITY_BELOW_NORMAL : 10)
  } catch {}
}

export function openCsv(file) {
  mkdirSync(path.dirname(path.resolve(file)), { recursive: true })
  writeFileSync(file, `${csvHeader()}\n`)
  return (row) => appendFileSync(file, `${csvRow(row)}\n`)
}

async function main() {
  const a = parseArgs(process.argv.slice(2))
  if (!a.out || (!a.pid && !a.name)) {
    console.error('usage: sampler.mjs (--pid <n> | --name <regex>) --out <file.csv> [--interval 10] [--duration <s>] [--webview-scope tree|global]')
    process.exit(2)
  }
  lowPriority()
  const interval = Number(a.interval ?? 10)
  const duration = Number(a.duration ?? 0)
  const write = openCsv(a.out)
  const sampler = createSampler({ rootPid: a.pid ? Number(a.pid) : null, nameRe: a.name, webviewScope: a['webview-scope'] })
  const start = Date.now()
  let n = 0
  let stop = false
  process.on('SIGINT', () => (stop = true))
  process.on('SIGTERM', () => (stop = true))
  while (!stop) {
    const tick = Date.now()
    const row = await sampler.sample()
    if (!row) {
      console.error('target process gone')
      break
    }
    write(row)
    n++
    if (duration && (Date.now() - start) / 1000 >= duration) break
    await sleep(Math.max(0, interval * 1000 - (Date.now() - tick)))
  }
  console.log(`ok ${n} rows -> ${a.out}`)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main()
