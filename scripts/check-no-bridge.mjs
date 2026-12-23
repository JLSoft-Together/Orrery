#!/usr/bin/env node
import { closeSync, lstatSync, openSync, readSync, readdirSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const MARKERS = [
  '.orrery-e2e-sandbox',
  'orrery-win e2e: not a sandbox',
  'e2e sandbox: ',
  'ORRERY_E2E_AGENT_BIN',
  'crates/e2e-host/src',
  'crates/e2e-proto/src',
]
export const SKIP_CHANNELS = ['qa']
const CHUNK = 8 * 1024 * 1024

export function scanFile(file, markers = MARKERS) {
  const bufs = markers.map((m) => Buffer.from(m, 'utf8'))
  const keep = Math.max(...bufs.map((b) => b.length)) - 1
  const found = new Set()
  const fd = openSync(file, 'r')
  try {
    const buf = Buffer.alloc(CHUNK + keep)
    let carry = 0
    for (;;) {
      const n = readSync(fd, buf, carry, CHUNK, null)
      if (n === 0) break
      const view = buf.subarray(0, carry + n)
      bufs.forEach((b, i) => {
        if (!found.has(markers[i]) && view.indexOf(b) !== -1) found.add(markers[i])
      })
      carry = Math.min(keep, view.length)
      view.copy(buf, 0, view.length - carry)
    }
  } finally {
    closeSync(fd)
  }
  return [...found]
}

export function walk(target) {
  const st = lstatSync(target)
  if (st.isSymbolicLink()) return []
  if (st.isFile()) return [target]
  if (!st.isDirectory()) return []
  return readdirSync(target).sort().flatMap((n) => walk(path.join(target, n)))
}

export function scan(target, markers = MARKERS) {
  const hits = []
  let files = 0
  for (const f of walk(target)) {
    files++
    const found = scanFile(f, markers)
    if (found.length) hits.push({ file: f, markers: found })
  }
  return { files, hits }
}

export function parseArgs(argv, env = process.env) {
  const out = { target: null, channel: env.ORRERY_CHANNEL || '', bad: [] }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a === '--channel') out.channel = argv[++i] ?? ''
    else if (a.startsWith('--channel=')) out.channel = a.slice(10)
    else if (a.startsWith('--')) out.bad.push(a)
    else if (!out.target) out.target = a
    else out.bad.push(a)
  }
  return out
}

export function run(argv, env = process.env, log = console.log, err = console.error) {
  const a = parseArgs(argv, env)
  if (a.bad.length || !a.target) {
    err(`usage: check-no-bridge.mjs <binary-or-app-path> [--channel preview|stable|qa]${a.bad.length ? `; unknown: ${a.bad.join(' ')}` : ''}`)
    return 2
  }
  if (SKIP_CHANNELS.includes(a.channel)) {
    log(`check-no-bridge: SKIP channel=${a.channel} (QA build keeps the e2e bridge by design)`)
    return 0
  }
  let r
  try {
    r = scan(a.target)
  } catch (e) {
    err(`check-no-bridge: cannot read ${a.target}: ${e.message}`)
    return 2
  }
  if (!r.files) {
    err(`check-no-bridge: no files under ${a.target}`)
    return 2
  }
  if (r.hits.length) {
    for (const h of r.hits) err(`${h.file}: ${h.markers.map((m) => JSON.stringify(m)).join(', ')}`)
    log(`check-no-bridge: FAIL ${r.hits.length}/${r.files} file(s) contain e2e bridge markers`)
    return 1
  }
  log(`check-no-bridge: PASS ${r.files} file(s) scanned, no e2e bridge markers`)
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(run(process.argv.slice(2)))
