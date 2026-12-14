import { spawn } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
export const ROOT = path.resolve(HERE, '..')
export const PARTS = ['fast', 'night', 'manual']
export const OSES = ['win', 'mac']
const GATE_RE = /^G([0-9]|1[0-2])$/

export function hostOs() {
  return process.platform === 'win32' ? 'win' : process.platform === 'darwin' ? 'mac' : 'linux'
}

export function parseArgs(argv) {
  const out = { gate: null, part: 'fast', os: hostOs(), dry: false, root: ROOT, gatesFile: null, date: null, force: false }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a === '--dry') out.dry = true
    else if (a === '--force') out.force = true
    else if (a === '--part') out.part = argv[++i]
    else if (a === '--os') out.os = argv[++i]
    else if (a === '--root') out.root = path.resolve(argv[++i])
    else if (a === '--gates') out.gatesFile = path.resolve(argv[++i])
    else if (a === '--date') out.date = argv[++i]
    else if (a.startsWith('-')) throw new Error(`unknown flag ${a}`)
    else if (!out.gate) out.gate = a
    else throw new Error(`unexpected argument ${a}`)
  }
  if (!out.gate || !GATE_RE.test(out.gate)) throw new Error(`gate must match G0..G12, got ${out.gate}`)
  if (!PARTS.includes(out.part)) throw new Error(`--part must be one of ${PARTS.join(', ')}`)
  if (!OSES.includes(out.os) && out.os !== 'linux') throw new Error(`--os must be win or mac`)
  return out
}

export function loadGates(file) {
  const data = JSON.parse(fs.readFileSync(file, 'utf8'))
  if (!data || typeof data !== 'object' || !data.gates) throw new Error('gates.json: missing "gates"')
  for (const [name, g] of Object.entries(data.gates)) {
    if (!GATE_RE.test(name)) throw new Error(`gates.json: bad gate id ${name}`)
    for (const k of ['owner', 'machine', 'out']) if (typeof g[k] !== 'string') throw new Error(`gates.json: ${name}.${k} missing`)
    if (!g.parts || typeof g.parts !== 'object') throw new Error(`gates.json: ${name}.parts missing`)
    for (const part of PARTS) {
      if (!Array.isArray(g.parts[part])) throw new Error(`gates.json: ${name}.parts.${part} must be an array`)
      for (const s of g.parts[part]) {
        if (typeof s.id !== 'string') throw new Error(`gates.json: ${name}.${part} step without id`)
        if (!s.cmd && !s.files && !s.checklist) throw new Error(`gates.json: ${name}.${part}.${s.id} needs cmd, files or checklist`)
      }
    }
  }
  return data
}

export function selectSteps(gates, gate, part, osName) {
  const g = gates.gates[gate]
  if (!g) throw new Error(`gate ${gate} not in gates.json`)
  return g.parts[part].map((s) => ({ ...s, skipOs: Array.isArray(s.os) && !s.os.includes(osName) }))
}

export function splitCmd(cmd) {
  const out = []
  let cur = ''
  let quote = null
  let has = false
  for (const ch of cmd) {
    if (quote) {
      if (ch === quote) quote = null
      else cur += ch
    } else if (ch === '"' || ch === "'") {
      quote = ch
      has = true
    } else if (/\s/.test(ch)) {
      if (cur || has) out.push(cur)
      cur = ''
      has = false
    } else cur += ch
  }
  if (quote) throw new Error(`unbalanced quote in: ${cmd}`)
  if (cur || has) out.push(cur)
  return out
}

function expand(p, osName) {
  return p.replaceAll('<os>', osName)
}

function isInside(root, target) {
  const rel = path.relative(root, target)
  return rel === '' || (!rel.startsWith('..') && !path.isAbsolute(rel))
}

export function globOne(root, pattern) {
  const parts = pattern.split('/')
  let bases = [root]
  for (const part of parts) {
    const next = []
    for (const b of bases) {
      if (!part.includes('*')) {
        const p = path.join(b, part)
        if (fs.existsSync(p)) next.push(p)
        continue
      }
      let names = []
      try { names = fs.readdirSync(b) } catch { continue }
      const re = new RegExp('^' + part.split('*').map((x) => x.replace(/[.+?^${}()|[\]\\]/g, '\\$&')).join('.*') + '$')
      for (const n of names) if (re.test(n)) next.push(path.join(b, n))
    }
    bases = next
  }
  return bases
}

export function resolveCwd(root, cwd) {
  const full = path.resolve(root, cwd || '.')
  if (!isInside(root, full)) throw new Error(`cwd escapes repo: ${cwd}`)
  return full
}

export function missingReason(step, root, osName) {
  if (step.files) {
    const lacking = step.files.filter((f) => globOne(root, expand(f, osName)).length === 0)
    return lacking.length ? `missing files: ${lacking.map((f) => expand(f, osName)).join(', ')}` : null
  }
  if (!step.cmd) return null
  const argv = splitCmd(step.cmd)
  if (argv[0] === 'node') {
    const script = argv.slice(1).find((a) => !a.startsWith('-'))
    if (script && /\.(mjs|cjs|js)$/.test(script)) {
      const base = step.cwd ? resolveCwd(root, step.cwd) : root
      if (!fs.existsSync(path.resolve(base, script))) return `script not found: ${script}`
    }
  }
  if (step.cwd && !fs.existsSync(resolveCwd(root, step.cwd))) return `cwd not found: ${step.cwd}`
  return null
}

export function countTests(text) {
  let n = 0
  for (const m of text.matchAll(/test result: \w+\. (\d+) passed/g)) n += Number(m[1])
  for (const m of text.matchAll(/^# pass (\d+)/gm)) n += Number(m[1])
  for (const m of text.matchAll(/Tests\s+(?:\d+ failed \| )?(\d+) passed/g)) n += Number(m[1])
  return n
}

export function runCmd(step, root, runner = defaultRunner) {
  const argv = splitCmd(step.cmd)
  const cwd = resolveCwd(root, step.cwd)
  return runner(argv, cwd)
}

function defaultRunner(argv, cwd) {
  return new Promise((resolve) => {
    const t0 = Date.now()
    let buf = ''
    let child
    try {
      const bin = process.platform === 'win32' && /^(npm|npx)$/.test(argv[0]) ? `${argv[0]}.cmd` : argv[0]
      child = spawn(bin, argv.slice(1), { cwd, stdio: ['ignore', 'pipe', 'pipe'], shell: process.platform === 'win32' && bin.endsWith('.cmd') })
    } catch (e) {
      resolve({ code: 127, output: String(e), ms: 0, spawnError: true })
      return
    }
    const keep = (d) => { buf += d.toString(); if (buf.length > 400000) buf = buf.slice(-200000) }
    child.stdout.on('data', keep)
    child.stderr.on('data', keep)
    child.on('error', (e) => resolve({ code: 127, output: buf + String(e), ms: Date.now() - t0, spawnError: e.code === 'ENOENT' }))
    child.on('close', (code, sig) => resolve({ code: code ?? (sig ? 128 : 1), output: buf, ms: Date.now() - t0 }))
  })
}

export function loadProblem(force = false) {
  if (force || process.env.JIN_FORCE === '1') return null
  const cpus = os.cpus().length || 1
  const load = os.loadavg()[0] / cpus
  const mem = 1 - os.freemem() / os.totalmem()
  if (process.platform !== 'win32' && load > 0.9) return `CPU load ${(load * 100).toFixed(0)}% > 90%`
  if (process.platform === 'win32' && mem > 0.97) return `RAM ${(mem * 100).toFixed(0)}% > 90%`
  return null
}

export async function executeSteps(steps, opts) {
  const { root, osName, runner, dry } = opts
  const results = []
  for (const s of steps) {
    const base = { id: s.id, cmd: s.cmd || (s.files ? `files: ${s.files.join(' ')}` : `checklist: ${s.checklist}`), threshold: s.threshold || '', cwd: s.cwd || '' }
    if (s.skipOs) { results.push({ ...base, status: 'SKIP', note: `os ${s.os.join('/')} only`, code: null, tests: 0, ms: 0 }); continue }
    if (s.checklist) { results.push({ ...base, status: 'MANUAL', note: s.checklist, code: null, tests: 0, ms: 0 }); continue }
    const miss = missingReason(s, root, osName)
    if (miss) { results.push({ ...base, status: 'MISSING', note: miss, code: null, tests: 0, ms: 0 }); continue }
    if (dry) { results.push({ ...base, status: 'DRY', note: '', code: null, tests: 0, ms: 0 }); continue }
    if (s.files) { results.push({ ...base, status: 'OK', note: 'files present', code: 0, tests: 0, ms: 0 }); continue }
    const r = await runCmd(s, root, runner)
    if (r.spawnError) { results.push({ ...base, status: 'MISSING', note: 'command not found', code: r.code, tests: 0, ms: r.ms }); continue }
    const pass = s.expectFail ? r.code !== 0 : r.code === 0
    results.push({ ...base, status: pass ? 'OK' : 'FAIL', note: pass ? '' : tail(r.output), code: r.code, tests: countTests(r.output), ms: r.ms })
  }
  return results
}

function tail(text) {
  return text.trim().split('\n').slice(-6).join('\n').slice(0, 600)
}

export function verdict(results, part) {
  if (results.some((r) => r.status === 'FAIL')) return 'FAIL'
  if (results.some((r) => r.status === 'MISSING')) return 'INCOMPLETE'
  if (part === 'manual' && results.some((r) => r.status === 'MANUAL')) return 'PENDING'
  return 'OK'
}

export function yyyymmdd(d = new Date()) {
  return `${d.getFullYear()}${String(d.getMonth() + 1).padStart(2, '0')}${String(d.getDate()).padStart(2, '0')}`
}

export function resultPaths(root, gate, osName, date) {
  const dir = path.join(root, 'docs', 'qa', 'native', 'gates')
  const stem = path.join(dir, `${gate}-${osName}-${date}`)
  return { dir, md: `${stem}.md`, json: `${stem}.json`, csv: `${stem}.csv` }
}

const csvCell = (v) => `"${String(v ?? '').replaceAll('"', '""').replaceAll('\n', ' ')}"`

export function renderCsv(results) {
  const rows = ['part,id,status,cmd,exit_code,tests,ms,note']
  for (const r of results) rows.push([r.part, r.id, r.status, r.cmd, r.code ?? '', r.tests, r.ms, r.note].map(csvCell).join(','))
  return rows.join('\n') + '\n'
}

export function signedLines(text) {
  return text.split('\n').filter((l) => /^OK \S+ \d{4}-?\d{2}-?\d{2}\s*$/.test(l.trim())).map((l) => l.trim())
}

export function g0Table(root, gate, osName) {
  const spikes = gate.spikes || []
  const rows = ['| Spike | Dat | Phuong an | Ai duyet | Report |', '|---|---|---|---|---|']
  for (const s of spikes) {
    const found = globOne(root, s.glob)[0]
    const link = found ? path.relative(root, found) : '(chua co)'
    rows.push(`| ${s.id} | ${found ? 'xem report' : 'chua'} | | | ${link} |`)
  }
  return rows.join('\n')
}

export function renderMd({ gate, part, osName, date, results, gateDef, verdictText, root, prevSigned }) {
  const lines = [`# ${gate} ${osName} ${date}`, '', `Verdict (${part}): **${verdictText}**`, `Owner: ${gateDef.owner}`, `Machine: ${gateDef.machine}`, '']
  if (gate === 'G0') lines.push('## Bang 7 spike', '', g0Table(root, gateDef, osName), '')
  lines.push(`## ${part}`, '', '| Buoc | Status | Exit | Tests | ms | Nguong |', '|---|---|---|---|---|---|')
  for (const r of results) lines.push(`| ${r.id} | ${r.status} | ${r.code ?? ''} | ${r.tests} | ${r.ms} | ${r.threshold} |`)
  const bad = results.filter((r) => r.note && r.status !== 'OK')
  if (bad.length) {
    lines.push('', '### Ghi chu', '')
    for (const r of bad) lines.push(`- ${r.id} (${r.status}): ${r.note.replaceAll('\n', ' ')}`)
  }
  if (part === 'manual') {
    lines.push('', '## Ky duyet', '', 'Chu nhan ky bang dong `OK <ten> <ngay>` duoi day:', '')
    for (const l of prevSigned || []) lines.push(l)
    lines.push('')
  }
  return lines.join('\n')
}

export function writeResults(ctx) {
  const p = resultPaths(ctx.root, ctx.gate, ctx.osName, ctx.date)
  fs.mkdirSync(p.dir, { recursive: true })
  const prevSigned = fs.existsSync(p.md) ? signedLines(fs.readFileSync(p.md, 'utf8')) : []
  let prev = { parts: {} }
  if (fs.existsSync(p.json)) {
    try { prev = JSON.parse(fs.readFileSync(p.json, 'utf8')) } catch { prev = { parts: {} } }
  }
  const parts = { ...(prev.parts || {}), [ctx.part]: { verdict: ctx.verdictText, results: ctx.results } }
  const signed = ctx.part === 'manual' && prevSigned.length > 0
  if (signed && ctx.verdictText === 'PENDING') parts.manual.verdict = 'OK'
  const all = Object.entries(parts).flatMap(([part, v]) => v.results.map((r) => ({ ...r, part })))
  fs.writeFileSync(p.json, JSON.stringify({ gate: ctx.gate, os: ctx.osName, date: ctx.date, parts }, null, 2) + '\n')
  fs.writeFileSync(p.csv, renderCsv(all))
  const mdParts = Object.keys(parts).map((part) => renderMd({ ...ctx, part, results: parts[part].results, verdictText: parts[part].verdict, prevSigned })).join('\n\n')
  fs.writeFileSync(p.md, mdParts + '\n')
  return p
}

export async function main(argv, io = { log: console.log, err: console.error }, runner) {
  let a
  try { a = parseArgs(argv) } catch (e) { io.err(`gate: ${e.message}`); return 64 }
  const gatesFile = a.gatesFile || path.join(a.root, 'docs', 'qa', 'native', 'gates.json')
  let gates
  try { gates = loadGates(gatesFile) } catch (e) { io.err(`gate: ${e.message}`); return 64 }
  const gateDef = gates.gates[a.gate]
  if (!gateDef) { io.err(`gate: ${a.gate} not in gates.json`); return 64 }
  const steps = selectSteps(gates, a.gate, a.part, a.os)
  const date = a.date || yyyymmdd()
  io.log(`${a.gate} part=${a.part} os=${a.os} steps=${steps.length}${a.dry ? ' (dry)' : ''}`)
  if (!a.dry) {
    const problem = loadProblem(a.force)
    if (problem) { io.err(`gate: machine busy (${problem}), retry later or pass --force`); return 75 }
  }
  const results = await executeSteps(steps, { root: a.root, osName: a.os, runner, dry: a.dry })
  for (const r of results) io.log(`  [${r.status}] ${r.id}: ${r.cmd}${r.note ? ` (${r.note.split('\n')[0]})` : ''}`)
  const v = a.dry ? 'DRY' : verdict(results, a.part)
  if (!a.dry) {
    const p = writeResults({ root: a.root, gate: a.gate, part: a.part, osName: a.os, date, results, gateDef, verdictText: v })
    io.log(`wrote ${path.relative(a.root, p.md)}`)
  }
  io.log(v === 'OK' || v === 'DRY' ? 'OK' : v === 'FAIL' ? 'FAIL' : v)
  return v === 'FAIL' ? 1 : v === 'OK' || v === 'DRY' ? 0 : 2
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).then((c) => process.exit(c))
}
