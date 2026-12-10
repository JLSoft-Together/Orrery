import { execFileSync } from 'node:child_process'

const PS = "Get-CimInstance Win32_Process | ForEach-Object { [pscustomobject]@{ pid = [int]$_.ProcessId; ppid = [int]$_.ParentProcessId; name = $_.Name; cmd = $_.CommandLine; exe = $_.ExecutablePath; created = $(if ($_.CreationDate) { ([DateTimeOffset]$_.CreationDate).ToUnixTimeMilliseconds() } else { 0 }) } } | ConvertTo-Json -Compress"

export function parseCim(text) {
  const t = String(text || '').trim()
  if (!t) return []
  const data = JSON.parse(t)
  return (Array.isArray(data) ? data : [data]).map((r) => ({ pid: Number(r.pid), ppid: Number(r.ppid), name: r.name || '', cmd: r.cmd || '', exe: r.exe || '', created: Number(r.created) || 0 }))
}

export function listWinProcs() {
  return parseCim(execFileSync('powershell', ['-NoProfile', '-NonInteractive', '-Command', PS], { encoding: 'utf8', maxBuffer: 64 << 20 }))
}

export const inDirWin = (exe, dir) => !!exe && !!dir && norm(exe).startsWith(`${norm(dir).replace(/\\+$/, '')}\\`)

export const isOrreryWin = (name) => /^orrery(-[a-z]+)?\.exe$/i.test(name)

const norm = (s) => s.toLowerCase().replaceAll('/', '\\')

function treeOf(procs, roots) {
  const kids = new Map()
  for (const p of procs) (kids.get(p.ppid) || kids.set(p.ppid, []).get(p.ppid)).push(p.pid)
  const out = new Set()
  const walk = (pid) => { for (const k of kids.get(pid) || []) if (!out.has(k)) { out.add(k); walk(k) } }
  for (const r of roots) walk(r)
  return out
}

export function winLeakPids(procs, { keep, rootPid, out, self, startMs, exeDir }) {
  const alive = new Set(procs.map((p) => p.pid))
  const outN = norm(out.split(/[\\/]/).filter(Boolean).slice(-2).join('\\'))
  const kept = new Set([...keep, ...treeOf(procs, keep)])
  const seeds = new Set()
  for (const p of procs) {
    if (kept.has(p.pid) || p.pid === self) continue
    if (p.cmd && norm(p.cmd).includes(outN)) seeds.add(p.pid)
    else if (isOrreryWin(p.name) && inDirWin(p.exe, exeDir) && p.created >= startMs && !alive.has(p.ppid)) seeds.add(p.pid)
  }
  const roots = [...seeds]
  if (rootPid && alive.has(rootPid)) roots.push(rootPid)
  const all = new Set([...seeds, ...treeOf(procs, roots)])
  if (rootPid && alive.has(rootPid)) all.add(rootPid)
  return [...all].filter((pid) => !kept.has(pid) && pid !== self)
}

export function killWin(pids, keep, failed = new Set()) {
  let n = 0
  for (const pid of pids) {
    if (keep.has(pid) || failed.has(pid)) continue
    try { execFileSync('taskkill', ['/PID', String(pid), '/T', '/F'], { stdio: 'ignore' }); n++ } catch { failed.add(pid) }
  }
  return n
}

const nap = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)

export function sweepWin(ctx) {
  let total = 0
  const failed = new Set()
  for (let i = 0; i < 12; i++) {
    const pids = winLeakPids(listWinProcs(), ctx).filter((p) => !failed.has(p))
    if (!pids.length) break
    total += killWin(pids, ctx.keep, failed)
    nap(500)
  }
  return total
}

export function winExeVersion(exe) {
  const out = execFileSync('powershell', ['-NoProfile', '-NonInteractive', '-Command', `(Get-Item -LiteralPath '${exe.replaceAll("'", "''")}').VersionInfo.ProductVersion`], { encoding: 'utf8' }).trim()
  return out.split('.').slice(0, 3).join('.') || null
}
