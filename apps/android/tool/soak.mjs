import { execFileSync } from 'node:child_process'
import { appendFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

export function parsePss(text) {
  const kb = /TOTAL PSS:\s*(\d+)/.exec(text)
  if (kb) return Number(kb[1])
  const row = /^\s*TOTAL\s+(\d+)/m.exec(text)
  return row ? Number(row[1]) : null
}

export function parseArgs(argv) {
  const out = { serial: process.env.ANDROID_SERIAL ?? '', pkg: 'dev.ccm.orrery.remote.benchmark', minutes: 15, interval: 60, out: '', swipe: false }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a === '--serial') out.serial = argv[++i]
    else if (a === '--package') out.pkg = argv[++i]
    else if (a === '--minutes') out.minutes = Number(argv[++i])
    else if (a === '--interval') out.interval = Number(argv[++i])
    else if (a === '--out') out.out = argv[++i]
    else if (a === '--swipe') out.swipe = true
    else throw new Error(`unknown argument ${a}`)
  }
  if (!out.serial) throw new Error('--serial or ANDROID_SERIAL required')
  if (!(out.minutes > 0) || !(out.interval > 0)) throw new Error('--minutes and --interval must be positive')
  return out
}

export function summarize(samples) {
  if (samples.length === 0) return null
  const values = samples.map((s) => s.pssKb)
  const first = samples[0]
  const last = samples[samples.length - 1]
  const spanMin = (last.atMs - first.atMs) / 60000
  const sorted = [...values].sort((a, b) => a - b)
  return {
    samples: samples.length,
    firstMb: first.pssKb / 1024,
    lastMb: last.pssKb / 1024,
    minMb: sorted[0] / 1024,
    maxMb: sorted[sorted.length - 1] / 1024,
    medianMb: sorted[Math.floor(sorted.length / 2)] / 1024,
    slopeKbPerMin: spanMin > 0 ? (last.pssKb - first.pssKb) / spanMin : 0,
  }
}

function adb(serial, args) {
  return execFileSync('adb', ['-s', serial, ...args], { encoding: 'utf8', env: { ...process.env, MSYS_NO_PATHCONV: '1' } })
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms))
}

async function main() {
  const args = parseArgs(process.argv.slice(2))
  const total = Math.floor((args.minutes * 60) / args.interval) + 1
  const samples = []
  const log = (line) => {
    console.log(line)
    if (args.out) appendFileSync(args.out, `${line}\n`)
  }
  if (args.out) writeFileSync(args.out, '')
  log(`soak serial=${args.serial} package=${args.pkg} minutes=${args.minutes} interval=${args.interval}s samples=${total}`)
  const startedAt = Date.now()
  for (let i = 0; i < total; i++) {
    const text = adb(args.serial, ['shell', 'dumpsys', 'meminfo', args.pkg])
    const pssKb = parsePss(text)
    if (pssKb === null) {
      log(`t=${Math.round((Date.now() - startedAt) / 1000)}s pss=missing (process not running?)`)
    } else {
      const atMs = Date.now()
      samples.push({ atMs, pssKb })
      log(`t=${Math.round((atMs - startedAt) / 1000)}s pss=${(pssKb / 1024).toFixed(1)}MB`)
    }
    if (args.swipe) adb(args.serial, ['shell', 'input', 'swipe', '540', '1500', '540', '900', '300'])
    if (i < total - 1) await sleep(args.interval * 1000)
  }
  const sum = summarize(samples)
  log(sum ? `summary ${JSON.stringify(sum)}` : 'summary none')
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  main().catch((e) => {
    console.error(e.message)
    process.exit(1)
  })
}
