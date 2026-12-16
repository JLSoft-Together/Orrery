import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { scanAbsExe } from './instance-matrix.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
export const ROOT = path.resolve(HERE, '..')
export const BRIDGE_NAMES = ['orrery-bridge', 'orrery-bridge.exe']

export function defaultDataDir(env, platform, home) {
  if (env.CCM_DATA_DIR) return env.CCM_DATA_DIR
  if (platform === 'win32') return path.win32.join(env.LOCALAPPDATA || path.win32.join(home, 'AppData', 'Local'), 'ccm')
  return path.join(home, 'Library', 'Application Support', 'ccm')
}

export function targets({ home, dataDir, platform, env = {} }) {
  const claude = env.CLAUDE_CONFIG_DIR || path.join(home, '.claude')
  const list = [
    { id: 'claude-settings', file: path.join(claude, 'settings.json'), kind: 'claude-settings', rule: 'data-bin', who: 'core-desk bridge::install (statusLine, hooks)' },
    { id: 'claude-json', file: path.join(home, '.claude.json'), kind: 'mcp-json', rule: 'data-bin', who: 'claude mcp add-json orrery (url + env, no exe)' },
    { id: 'codex-config', file: path.join(env.CODEX_HOME || path.join(home, '.codex'), 'config.toml'), kind: 'codex-toml', rule: 'data-bin', who: 'Orrery passes -c flags per launch, never writes' },
    { id: 'codewhale-mcp', file: path.join(env.CODEWHALE_HOME || path.join(home, '.codewhale'), 'mcp.json'), kind: 'mcp-json', rule: 'data-bin', who: 'core-desk deepseek::sync (merges user servers)' },
  ]
  if (platform === 'darwin') list.push({ id: 'launch-agent', file: path.join(home, 'Library', 'LaunchAgents', 'Orrery.plist'), kind: 'plist', rule: 'exists', who: 'host-core::autostart' })
  if (platform === 'win32') list.push({ id: 'run-key', file: 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\\Orrery', kind: 'registry', rule: 'exists', who: 'host-core::autostart, installer hooks' })
  return list.map((t) => ({ ...t, dataDir }))
}

export function firstExe(command) {
  const t = String(command).trim()
  if (!t) return null
  if (t.startsWith('"')) {
    const end = t.indexOf('"', 1)
    return end > 0 ? t.slice(1, end) : null
  }
  return t.split(/\s+/)[0]
}

function walkCommands(node, out) {
  if (Array.isArray(node)) node.forEach((n) => walkCommands(n, out))
  else if (node && typeof node === 'object') {
    for (const [k, v] of Object.entries(node)) {
      if (k === 'command' && typeof v === 'string') out.push(v)
      else walkCommands(v, out)
    }
  }
}

export function extract(kind, text) {
  if (kind === 'claude-settings') {
    const out = []
    walkCommands(JSON.parse(text), out)
    return out.filter((c) => BRIDGE_NAMES.some((n) => c.includes(n))).map(firstExe).filter(Boolean)
  }
  if (kind === 'mcp-json') {
    const j = JSON.parse(text)
    const servers = j.mcpServers ?? {}
    const orrery = Object.entries(servers).filter(([name]) => name === 'orrery')
    const out = []
    for (const [, s] of orrery) if (typeof s?.command === 'string') out.push(firstExe(s.command))
    return out.filter(Boolean)
  }
  if (kind === 'codex-toml') {
    const out = []
    let inOrrery = false
    for (const line of text.split('\n')) {
      const sec = /^\s*\[([^\]]+)\]\s*$/.exec(line)
      if (sec) inOrrery = sec[1].trim() === 'mcp_servers.orrery'
      else if (inOrrery) {
        const m = /^\s*command\s*=\s*"((?:[^"\\]|\\.)*)"/.exec(line)
        if (m) out.push(m[1].replace(/\\\\/g, '\\'))
      }
    }
    return out
  }
  if (kind === 'plist') {
    const m = /<key>ProgramArguments<\/key>\s*<array>\s*<string>([^<]*)<\/string>/.exec(text)
    return m ? [m[1].replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&')] : []
  }
  if (kind === 'registry') {
    const m = /REG_SZ\s+(.*)$/m.exec(text)
    return m ? [firstExe(m[1])].filter(Boolean) : []
  }
  return []
}

export function norm(p, platform) {
  const n = platform === 'win32' ? path.win32.normalize(p).toLowerCase() : path.normalize(p)
  return n
}

export function judge(exe, target, platform, exists = (p) => fs.existsSync(p)) {
  if (!exists(exe)) return { path: exe, ok: false, reason: 'missing' }
  if (target.rule === 'data-bin') {
    const p = platform === 'win32' ? path.win32 : path
    const bin = norm(p.join(target.dataDir, 'bin'), platform)
    const dir = norm(p.dirname(exe), platform)
    if (dir !== bin) return { path: exe, ok: false, reason: `outside ${p.join(target.dataDir, 'bin')}` }
  }
  return { path: exe, ok: true, reason: 'ok' }
}

export function readTarget(t, platform, run = (cmd, args) => spawnSync(cmd, args, { encoding: 'utf8' })) {
  if (t.kind === 'registry') {
    const r = run('reg', ['query', 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run', '/v', 'Orrery'])
    return r.status === 0 ? r.stdout : null
  }
  return fs.existsSync(t.file) ? fs.readFileSync(t.file, 'utf8') : null
}

export function check(list, platform, io = {}) {
  const rows = []
  for (const t of list) {
    const text = (io.read ?? ((x) => readTarget(x, platform)))(t)
    if (text === null) {
      rows.push({ ...t, present: false, paths: [] })
      continue
    }
    let exes
    try {
      exes = extract(t.kind, text)
    } catch (e) {
      rows.push({ ...t, present: true, paths: [{ path: '', ok: false, reason: `unreadable: ${e.message}` }] })
      continue
    }
    rows.push({ ...t, present: true, paths: exes.map((e) => judge(e, t, platform, io.exists)) })
  }
  return rows
}

export function parseArgs(argv, env = process.env) {
  const o = { dry: false, scan: false, json: false, home: os.homedir(), dataDir: null, platform: process.platform, root: ROOT }
  for (const a of argv) {
    if (a === '--dry') o.dry = true
    else if (a === '--scan') o.scan = true
    else if (a === '--json') o.json = true
    else if (a.startsWith('--home=')) o.home = path.resolve(a.slice(7))
    else if (a.startsWith('--data-dir=')) o.dataDir = path.resolve(a.slice(11))
    else if (a.startsWith('--os=')) o.platform = { win: 'win32', mac: 'darwin' }[a.slice(5)] ?? a.slice(5)
    else if (a.startsWith('--root=')) o.root = path.resolve(a.slice(7))
    else throw new Error(`unknown flag ${a}`)
  }
  if (!['win32', 'darwin', 'linux'].includes(o.platform)) throw new Error('--os must be win or mac')
  o.dataDir ??= defaultDataDir(env, o.platform, o.home)
  return o
}

export function main(argv, io = { log: console.log, err: console.error }, env = process.env) {
  const o = parseArgs(argv, env)
  if (o.scan) {
    const hits = scanAbsExe(o.root)
    io.log(hits.length ? `no_abs_exe_path_in_external_config FAIL:\n${hits.join('\n')}` : 'no_abs_exe_path_in_external_config ok')
    return hits.length ? 1 : 0
  }
  const list = targets({ home: o.home, dataDir: o.dataDir, platform: o.platform, env })
  if (o.dry) {
    const rows = list.map((t) => ({ id: t.id, file: t.file, rule: t.rule, who: t.who, present: t.kind === 'registry' ? null : fs.existsSync(t.file) }))
    if (o.json) io.log(JSON.stringify({ dataDir: o.dataDir, platform: o.platform, rows }, null, 2))
    else {
      io.log(`external paths: data dir ${o.dataDir} (${o.platform}), ${rows.length} targets, dry`)
      for (const r of rows) io.log(`${r.id} ${r.present === null ? 'registry' : r.present ? 'present' : 'absent'} rule=${r.rule} ${r.file} (${r.who})`)
    }
    return 0
  }
  const rows = check(list, o.platform)
  const bad = rows.flatMap((r) => r.paths.filter((p) => !p.ok).map((p) => ({ id: r.id, ...p })))
  if (o.json) io.log(JSON.stringify({ dataDir: o.dataDir, rows, bad }, null, 2))
  else {
    for (const r of rows) io.log(`${r.id} ${r.present ? `${r.paths.length} path(s)` : 'absent'} ${r.paths.map((p) => `${p.ok ? 'ok' : `FAIL ${p.reason}`}:${p.path}`).join(' ')}`.trim())
    io.log(bad.length ? `external-paths FAIL ${bad.length}` : 'external-paths ok')
  }
  return bad.length ? 1 : 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    process.exit(main(process.argv.slice(2)))
  } catch (e) {
    console.error(String(e.message ?? e))
    process.exit(2)
  }
}
