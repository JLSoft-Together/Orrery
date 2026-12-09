export const COLUMNS = [
  't_s',
  'iso',
  'app_private_mb',
  'app_ws_mb',
  'children_private_mb',
  'host_core_mb',
  'webview_private_mb',
  'core_private_mb',
  'cpu_app_pct',
  'cpu_children_pct',
  'cpu_core_pct',
  'threads',
  'handles',
  'fds',
  'gpu_mb',
  'frames_p95_ms',
  'frames_n',
  'window_state',
]

export const WEBVIEW_RE = /msedgewebview2|webview2|WebKit\.WebContent|WebKit\.Networking|WebKit\.GPU|WebContent/i
export const CORE_RE = /orrery-core/i

const round = (n, d = 1) => {
  if (!Number.isFinite(n)) return ''
  const k = 10 ** d
  return Math.round(n * k) / k
}

export const baseName = (p) => {
  const s = String(p).trim()
  const i = Math.max(s.lastIndexOf('/'), s.lastIndexOf('\\'))
  return i >= 0 ? s.slice(i + 1) : s
}

export function parseCpuTime(s) {
  const t = String(s).trim()
  if (!t) return NaN
  const parts = t.split(':')
  let sec = 0
  for (const p of parts) {
    const v = Number(p)
    if (!Number.isFinite(v)) return NaN
    sec = sec * 60 + v
  }
  return sec
}

export function parsePsTable(text) {
  const out = []
  for (const line of String(text).split('\n')) {
    const m = line.match(/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+(.+?)\s*$/)
    if (!m) continue
    const cpuSec = parseCpuTime(m[4])
    if (!Number.isFinite(cpuSec)) continue
    out.push({
      pid: Number(m[1]),
      ppid: Number(m[2]),
      name: baseName(m[5]),
      rssMb: Number(m[3]) / 1024,
      privateMb: Number(m[3]) / 1024,
      cpuSec,
      threads: null,
      fds: null,
    })
  }
  return out
}

export function parsePsThreads(text) {
  const out = new Map()
  let cur = null
  for (const line of String(text).split('\n')) {
    if (!line.trim() || /^USER\s/.test(line)) continue
    const m = line.match(/^\S+\s+(\d+)\s/)
    if (m && !/^\s/.test(line)) cur = Number(m[1])
    if (cur !== null) out.set(cur, (out.get(cur) ?? 0) + 1)
  }
  return out
}

export function parseLsofCount(text) {
  const out = new Map()
  for (const line of String(text).split('\n')) {
    const m = line.match(/^\S+\s+(\d+)\s/)
    if (m) out.set(Number(m[1]), (out.get(Number(m[1])) ?? 0) + 1)
  }
  return out
}

export function parseFootprint(text) {
  const out = new Map()
  for (const line of String(text).split('\n')) {
    const m = line.match(/\[(\d+)\]:.*?Footprint:\s*([\d.,]+)\s*(B|KB|MB|GB)\b/)
    if (!m) continue
    const v = Number(m[2].replace(/,/g, ''))
    const mult = { B: 1 / 1048576, KB: 1 / 1024, MB: 1, GB: 1024 }[m[3]]
    out.set(Number(m[1]), v * mult)
  }
  return out
}

export function parseWinCsv(text) {
  const out = []
  for (const line of String(text).split(/\r?\n/)) {
    const p = line.trim().split(',')
    if (p.length < 8 || !/^\d+$/.test(p[0])) continue
    const n = p.slice(3).map(Number)
    if (n.some((v) => !Number.isFinite(v))) continue
    out.push({
      pid: Number(p[0]),
      ppid: Number(p[1]),
      name: p[2],
      privateMb: n[0] / 1048576,
      rssMb: n[1] / 1048576,
      cpuSec: n[2] / 1e7,
      threads: n[3],
      handles: n[4],
    })
  }
  return out
}

export function descendants(procs, rootPid) {
  const kids = new Map()
  for (const p of procs) {
    if (!kids.has(p.ppid)) kids.set(p.ppid, [])
    kids.get(p.ppid).push(p)
  }
  const seen = new Set([rootPid])
  const stack = [rootPid]
  while (stack.length) {
    for (const c of kids.get(stack.pop()) ?? []) {
      if (!seen.has(c.pid)) {
        seen.add(c.pid)
        stack.push(c.pid)
      }
    }
  }
  return seen
}

export function findRoot(procs, nameRe) {
  const re = nameRe instanceof RegExp ? nameRe : new RegExp(nameRe)
  const matched = procs.filter((p) => re.test(p.name) && !CORE_RE.test(p.name) && !WEBVIEW_RE.test(p.name))
  const ids = new Set(matched.map((p) => p.pid))
  const roots = matched.filter((p) => !ids.has(p.ppid))
  return roots.length ? roots.sort((a, b) => a.pid - b.pid)[0].pid : null
}

export function classify(procs, rootPid, webviewScope = 'tree') {
  const tree = descendants(procs, rootPid)
  const roles = { app: [], children: [], webview: [], core: [] }
  for (const p of procs) {
    if (p.pid === rootPid) roles.app.push(p)
    else if (tree.has(p.pid) && CORE_RE.test(p.name)) roles.core.push(p)
    else if (WEBVIEW_RE.test(p.name) && (tree.has(p.pid) || webviewScope === 'global')) roles.webview.push(p)
    else if (tree.has(p.pid)) roles.children.push(p)
  }
  return roles
}

const sum = (arr, f) => arr.reduce((a, p) => a + (f(p) || 0), 0)

export class Sampler {
  constructor() {
    this.prev = null
  }

  tick(roles, tSec, now = new Date(), extra = {}) {
    const all = [...roles.app, ...roles.children, ...roles.webview, ...roles.core]
    const cur = new Map(all.map((p) => [p.pid, p.cpuSec]))
    const dt = this.prev ? tSec - this.prev.t : 0
    const cpu = (list) => {
      if (!this.prev || dt <= 0) return ''
      const d = sum(list, (p) => (this.prev.cpu.has(p.pid) ? Math.max(0, p.cpuSec - this.prev.cpu.get(p.pid)) : 0))
      return round((d / dt) * 100, 1)
    }
    const hasHandles = all.some((p) => p.handles != null)
    const hasFds = all.some((p) => p.fds != null)
    const row = {
      t_s: round(tSec, 1),
      iso: now.toISOString(),
      app_private_mb: round(sum(roles.app, (p) => p.privateMb)),
      app_ws_mb: round(sum(roles.app, (p) => p.rssMb)),
      children_private_mb: round(sum(roles.children, (p) => p.privateMb)),
      host_core_mb: '',
      webview_private_mb: round(sum(roles.webview, (p) => p.privateMb)),
      core_private_mb: round(sum(roles.core, (p) => p.privateMb)),
      cpu_app_pct: cpu(roles.app),
      cpu_children_pct: cpu(roles.children),
      cpu_core_pct: cpu(roles.core),
      threads: all.some((p) => p.threads != null) ? sum(all, (p) => p.threads) : '',
      handles: hasHandles ? sum(all, (p) => p.handles) : '',
      fds: hasFds ? sum(all, (p) => p.fds) : '',
      gpu_mb: '',
      frames_p95_ms: '',
      frames_n: '',
      window_state: '',
      ...extra,
    }
    this.prev = { t: tSec, cpu: cur }
    return row
  }
}

export const csvHeader = () => COLUMNS.join(',')
export const csvRow = (row) => COLUMNS.map((c) => (row[c] === undefined || row[c] === null ? '' : String(row[c]))).join(',')

export function parseCsv(text) {
  const lines = String(text).split(/\r?\n/).filter((l) => l.trim())
  if (!lines.length) return []
  const head = lines[0].split(',')
  return lines.slice(1).map((l) => {
    const p = l.split(',')
    const o = {}
    head.forEach((h, i) => {
      const v = p[i] ?? ''
      o[h] = v === '' ? null : /^-?\d+(\.\d+)?$/.test(v) ? Number(v) : v
    })
    return o
  })
}
