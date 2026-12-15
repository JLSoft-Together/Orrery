import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
export const ROOT = path.resolve(HERE, '..')

export const BUILDS = {
  '4.0.11': { legacy: true, channel: 'stable' },
  '4.1.0': { legacy: true, channel: 'stable' },
  '4.2.N': { legacy: false, channel: 'stable' },
  Preview: { legacy: false, channel: 'preview' },
  '5.0': { legacy: false, channel: 'stable' },
}
export const KINDS = ['icon', 'deep-link', 'autostart-hidden']
export const GATES = {
  G3: ['4.0.11', '4.1.0', '4.2.N', 'Preview'],
  G4: ['4.0.11', '4.1.0', '4.2.N', 'Preview'],
  G5: ['4.0.11', '4.1.0', '4.2.N', 'Preview', '5.0'],
}
export const LATER_GATE = ['4.0.11', '4.1.0', '4.2.N', '5.0']
export const GATE_RE = /^G([0-9]|1[0-2])$/
export const DEEP_LINK = 'agent-monitor://'
export const HIDDEN_ARG = '--hidden'

export function buildsFor(gate) {
  if (!GATE_RE.test(gate)) throw new Error(`gate must match G0..G12, got ${gate}`)
  const n = Number(gate.slice(1))
  if (GATES[gate]) return GATES[gate]
  if (n < 3) throw new Error(`${gate}: ma trận instance bắt đầu ở G3`)
  return n < 6 ? GATES.G5 : LATER_GATE
}

export function secondOutcome(holder, opener, kind) {
  const h = BUILDS[holder]
  const o = BUILDS[opener]
  if (o.legacy) {
    return h.legacy ? 'forwarded-to-running' : 'blocked-by-legacy-mutex'
  }
  if (h.legacy) return 'legacy-running-notice'
  if (kind === 'deep-link') return 'link-to-running'
  if (kind === 'autostart-hidden') return 'exit-silent'
  return h.channel === o.channel ? 'show-running' : 'ask-quit-or-declined'
}

export function expectFor(first, second, kind, order) {
  const outcomes = order === 'simultaneous'
    ? [...new Set([secondOutcome(first, second, kind), secondOutcome(second, first, kind)])].sort()
    : [secondOutcome(first, second, kind)]
  return { holders: 1, rebind4317: false, outcomes }
}

export function buildMatrix(gate, os) {
  const builds = buildsFor(gate)
  const rows = []
  let n = 0
  const push = (r) => rows.push({ id: `IM-${String(++n).padStart(3, '0')}`, ...r })
  for (const first of builds) for (const second of builds) {
    for (const kind of KINDS) push({ type: 'open', order: 'sequential', first, second, kind, expect: expectFor(first, second, kind, 'sequential') })
  }
  builds.forEach((a, i) => builds.slice(i).forEach((b) => {
    for (const kind of KINDS) push({ type: 'open', order: 'simultaneous', first: a, second: b, kind, expect: expectFor(a, b, kind, 'simultaneous') })
  }))
  if (builds.includes('Preview')) {
    for (const next of builds.filter((b) => b === '4.2.N' || b === '5.0')) {
      push({ type: 'crash-preview-then-open', first: 'Preview', second: next, kind: 'icon', expect: { holders: 1, rebind4317: false, orphanTerminals: 0, instanceJsonAfterCoreSpawn: true, panes: 'restored-with-resume' } })
    }
  }
  if (os === 'win') {
    for (const first of builds.filter((b) => !BUILDS[b].legacy)) {
      for (const second of builds.filter((b) => !BUILDS[b].legacy)) {
        push({ type: 'open-within-2s', first, second, kind: 'icon', expect: { holders: 1, rebind4317: false, webview2Created: true, hang: false, localStorageKept: true } })
      }
    }
  }
  return rows
}

export const EXTERNAL_CONFIG_HINT = /\.codex\b|\.codewhale\b|codex_home|codewhale_home/
export const EXE_SOURCE = /current_exe\s*\(/
export const WRITES = /fs::write\(|File::create|OpenOptions|\.write_all\(|atomic_write|write_text/

export function prodText(text) {
  const i = text.indexOf('#[cfg(test)]')
  return i < 0 ? text : text.slice(0, i)
}

export function isTestPath(rel) {
  return /(^|\/)(tests?|fixtures)\//.test(rel) || /(^|\/)tests\.rs$/.test(rel) || /_tests?\.rs$/.test(rel)
}

export function walkRust(dir, out = [], root = dir) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    if (['target', 'node_modules', '.build', '.git'].includes(e.name)) continue
    const p = path.join(dir, e.name)
    if (e.isDirectory()) walkRust(p, out, root)
    else if (e.name.endsWith('.rs')) out.push(path.relative(root, p).split(path.sep).join('/'))
  }
  return out
}

export function scanAbsExe(root, dirs = ['apps/core/crates', 'apps/shell/src', 'apps/win/src']) {
  const hits = []
  for (const d of dirs) {
    const abs = path.join(root, d)
    if (!fs.existsSync(abs)) continue
    for (const rel of walkRust(abs)) {
      const full = `${d}/${rel}`
      if (isTestPath(full)) continue
      const text = prodText(fs.readFileSync(path.join(root, full), 'utf8'))
      if (EXE_SOURCE.test(text) && EXTERNAL_CONFIG_HINT.test(text) && WRITES.test(text)) hits.push(full)
    }
  }
  return hits.sort()
}

export function parseArgs(argv) {
  const o = { gate: 'G3', os: process.platform === 'win32' ? 'win' : 'mac', dry: false, scan: false, json: false, root: ROOT }
  for (const a of argv) {
    if (a === '--dry') o.dry = true
    else if (a === '--scan') o.scan = true
    else if (a === '--json') o.json = true
    else if (a.startsWith('--gate=')) o.gate = a.slice(7)
    else if (a.startsWith('--os=')) o.os = a.slice(5)
    else if (a.startsWith('--root=')) o.root = path.resolve(a.slice(7))
    else throw new Error(`unknown flag ${a}`)
  }
  if (!['win', 'mac'].includes(o.os)) throw new Error('--os must be win or mac')
  return o
}

export function summarize(rows, gate) {
  const by = {}
  for (const r of rows) by[r.type] = (by[r.type] ?? 0) + 1
  return { gate, builds: buildsFor(gate), kinds: KINDS, rows: rows.length, byType: by }
}

export function main(argv, io = { log: console.log, err: console.error }) {
  const o = parseArgs(argv)
  if (o.scan) {
    const hits = scanAbsExe(o.root)
    io.log(hits.length ? `no_abs_exe_path_in_external_config FAIL:\n${hits.join('\n')}` : 'no_abs_exe_path_in_external_config ok')
    return hits.length ? 1 : 0
  }
  const rows = buildMatrix(o.gate, o.os)
  if (o.json) io.log(JSON.stringify({ summary: summarize(rows, o.gate), rows }, null, 2))
  else {
    const s = summarize(rows, o.gate)
    io.log(`${o.gate} ${o.os}: ${s.builds.join(', ')} x thứ tự (sequential, simultaneous) x kiểu mở (${KINDS.join(', ')}) = ${s.rows} hàng ${JSON.stringify(s.byType)}`)
    for (const r of rows) io.log(`${r.id} ${r.type} ${r.first} -> ${r.second}${r.order ? ` ${r.order}` : ''} ${r.kind} => ${JSON.stringify(r.expect)}`)
  }
  if (o.dry) return 0
  io.err('treo: chạy thật cần bản cài từng phiên bản trên VM (Windows 10 không WebView2, macOS 14, macOS 15); dùng --dry để xem ma trận')
  return 3
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(main(process.argv.slice(2)))
