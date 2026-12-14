import { spawn } from 'node:child_process'
import { createRequire } from 'node:module'
import http from 'node:http'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { createSampler, lowPriority, openCsv, osName, parseArgs, sleep, listProcs } from './sampler.mjs'
import { findRoot } from './core.mjs'
import { writeReport } from './report.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..')

const FRAME_PROBE =
  '(()=>new Promise(r=>{const t=[];let l=performance.now();let n=0;const f=(now)=>{t.push(now-l);l=now;if(++n<120)requestAnimationFrame(f);else{t.sort((a,b)=>a-b);r(JSON.stringify({n:t.length,p95:t[Math.min(t.length-1,Math.ceil(t.length*0.95)-1)]}))}};requestAnimationFrame(f);setTimeout(()=>r(JSON.stringify({n:0,p95:null})),8000)}))()'

const getJson = (url) =>
  new Promise((res, rej) => {
    http
      .get(url, (r) => {
        let b = ''
        r.on('data', (d) => (b += d))
        r.on('end', () => {
          try {
            res(JSON.parse(b))
          } catch (e) {
            rej(e)
          }
        })
      })
      .on('error', rej)
  })

export async function cdpFrames(port) {
  const WS = createRequire(path.join(REPO, 'package.json'))('ws')
  const pages = (await getJson(`http://127.0.0.1:${port}/json`)).filter((p) => p.type === 'page' && p.webSocketDebuggerUrl)
  if (!pages.length) return null
  return new Promise((resolve) => {
    const ws = new WS(pages[0].webSocketDebuggerUrl)
    const done = (v) => {
      try {
        ws.close()
      } catch {}
      resolve(v)
    }
    const timer = setTimeout(() => done(null), 15000)
    ws.on('open', () => ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: FRAME_PROBE, awaitPromise: true, returnByValue: true } })))
    ws.on('message', (m) => {
      const msg = JSON.parse(String(m))
      if (msg.id !== 1) return
      clearTimeout(timer)
      try {
        done(JSON.parse(msg.result.result.value))
      } catch {
        done(null)
      }
    })
    ws.on('error', () => done(null))
  })
}

async function main() {
  const a = parseArgs(process.argv.slice(2))
  const target = a.target ?? 'tauri'
  const os_ = osName()
  const duration = a.duration ? Number(a.duration) : Number(a.hours ?? 1) * 3600
  const interval = Number(a.interval ?? 10)
  const wakeEvery = Number(a['wake-every'] ?? 1800)
  const label = a.label ?? (target === 'tauri' ? 'baseline-4.1' : `soak-${target}`)
  const out = a.out ?? path.join(REPO, 'docs/perf/native', `${label}-${os_}.csv`)
  const csv = out.endsWith('.csv') ? out : `${out}.csv`
  const nameRe = a.name ?? (os_ === 'win' ? '^Orrery(-shell)?\\.exe$' : '^(Orrery|orrery-shell)$')
  lowPriority()

  let child = null
  let rootPid = a.pid ? Number(a.pid) : null
  if (rootPid == null && findRoot(await listProcs(), nameRe) == null) {
    if (!a.exe) {
      console.error('no running target matches --name and no --exe given')
      process.exit(2)
    }
    child = spawn(a.exe, a['app-args'] ? String(a['app-args']).split(' ') : [], { stdio: 'ignore', detached: false })
    rootPid = child.pid
    await sleep(3000)
  }
  let fixture = null
  if (a.fixture) {
    fixture = spawn(process.execPath, [path.join(REPO, 'scripts/demo-fixture.mjs'), `--sessions=${a.sessions ?? 6}`, `--subagents=${a.subagents ?? 3}`, `--duration=${Math.ceil(duration)}`], { stdio: 'ignore' })
  }

  const write = openCsv(csv)
  const sampler = createSampler({ rootPid, nameRe, webviewScope: a['webview-scope'] })
  const start = Date.now()
  let nextWake = wakeEvery
  let n = 0
  let stop = false
  process.on('SIGINT', () => (stop = true))
  process.on('SIGTERM', () => (stop = true))
  while (!stop) {
    const tick = Date.now()
    const elapsed = (tick - start) / 1000
    let extra = a['window-state'] ? { window_state: a['window-state'] } : {}
    if (a['cdp-port'] && elapsed >= nextWake) {
      nextWake += wakeEvery
      const f = await cdpFrames(Number(a['cdp-port'])).catch(() => null)
      extra = { window_state: 'shown', frames_p95_ms: f?.p95 != null ? Math.round(f.p95 * 10) / 10 : '', frames_n: f?.n ?? '' }
    }
    const row = await sampler.sample(extra)
    if (!row) {
      console.error('target process gone')
      process.exitCode = 3
      break
    }
    write(row)
    n++
    if (elapsed >= duration) break
    await sleep(Math.max(0, interval * 1000 - (Date.now() - tick)))
  }
  if (fixture) fixture.kill()
  if (child) child.kill()
  const result = writeReport(csv, { label, warmupS: a.warmup === undefined ? undefined : Number(a.warmup) })
  console.log(`ok ${n} rows -> ${csv} (${result.pass ? 'pass' : 'fail'}, host_idle_mb ${result.summary?.host_idle_mb ?? 'n/a'})`)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main()
