import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const NEW_CRATES = [
  'host-core', 'ui-api', 'layer-rules', 'ui-base', 'core-prefs', 'core-instance', 'core-vm',
  'term-proto', 'term-core', 'core-syntax', 'ffi-swift', 'e2e-proto', 'e2e-host', 'perf-probe', 'core-adb'
]
export const OLD_CRATES = [
  'core-bin', 'core-bridge', 'core-desk', 'core-disk', 'core-http', 'core-monitor', 'core-procs',
  'core-pty', 'core-remote-proto', 'core-remote-wasm', 'core-serve', 'core-sources', 'core-store',
  'core-toast', 'core-transcript'
]
export const LIMITS = { file: 400, model: 300, test: 600 }
const SKIP_DIRS = new Set(['target', '.build', 'node_modules', 'DerivedData', '.git', 'build'])
const EXTS = new Set(['.rs', '.swift'])

export function isTestFile(rel) {
  const p = rel.split(path.sep).join('/')
  const base = path.posix.basename(p)
  return base === 'tests.rs' || /_tests\.rs$/.test(base) || /(^|\/)(tests|Tests)\//.test(p)
}

export function isModelLike(rel) {
  const base = path.basename(rel).replace(/\.[^.]+$/, '')
  return /store|model|reducer/i.test(base) || /(^|[^a-z])vm([^a-z]|$)/i.test(base)
}

export function countLines(text) {
  if (text === '') return 0
  const n = text.split('\n').length
  return text.endsWith('\n') ? n - 1 : n
}

export function findComments(text, lang) {
  const out = []
  const n = text.length
  let i = 0
  let line = 1
  const isRs = lang === 'rs'
  const bump = (s) => {
    for (let k = 0; k < s.length; k++) if (s[k] === '\n') line++
  }
  while (i < n) {
    const c = text[i]
    const d = text[i + 1]
    if (c === '/' && d === '/') {
      const end = text.indexOf('\n', i)
      const stop = end === -1 ? n : end
      const body = text.slice(i, stop)
      if (!(lang === 'swift' && /^\/\/\s*swift-tools-version/.test(body))) out.push({ line, text: body.trim().slice(0, 60) })
      i = stop
      continue
    }
    if (c === '/' && d === '*') {
      const startLine = line
      let depth = 1
      let j = i + 2
      while (j < n && depth > 0) {
        if (text[j] === '/' && text[j + 1] === '*') { depth++; j += 2 }
        else if (text[j] === '*' && text[j + 1] === '/') { depth--; j += 2 }
        else j++
      }
      out.push({ line: startLine, text: text.slice(i, Math.min(j, i + 60)).split('\n')[0].trim() })
      bump(text.slice(i, j))
      i = j
      continue
    }
    if (isRs && (c === 'r' || (c === 'b' && d === 'r')) && /[^A-Za-z0-9_]/.test(text[i - 1] ?? ' ')) {
      let j = i + (c === 'b' ? 2 : 1)
      let hashes = 0
      while (text[j] === '#') { hashes++; j++ }
      if (text[j] === '"') {
        const close = '"' + '#'.repeat(hashes)
        const end = text.indexOf(close, j + 1)
        const stop = end === -1 ? n : end + close.length
        bump(text.slice(i, stop))
        i = stop
        continue
      }
    }
    if (c === '"') {
      if (!isRs && text.startsWith('"""', i)) {
        const end = text.indexOf('"""', i + 3)
        const stop = end === -1 ? n : end + 3
        bump(text.slice(i, stop))
        i = stop
        continue
      }
      let j = i + 1
      while (j < n && text[j] !== '"') {
        if (text[j] === '\\') j++
        if (text[j] === '\n') line++
        j++
      }
      i = j + 1
      continue
    }
    if (isRs && c === "'") {
      const m = /^'(\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^\\'])'/.exec(text.slice(i, i + 14))
      if (m) { i += m[0].length; continue }
    }
    if (c === '\n') line++
    i++
  }
  return out
}

export function checkFile(rel, text, limits = LIMITS) {
  const v = []
  const lang = rel.endsWith('.swift') ? 'swift' : 'rs'
  const lines = countLines(text)
  const test = isTestFile(rel)
  const model = !test && isModelLike(rel)
  const max = test ? limits.test : limits.file
  if (lines > max) v.push({ file: rel, rule: test ? 'test-lines' : 'file-lines', lines, limit: max })
  else if (model && lines > limits.model) v.push({ file: rel, rule: 'model-lines', lines, limit: limits.model })
  const cs = findComments(text, lang)
  if (cs.length) v.push({ file: rel, rule: 'comment', count: cs.length, first: cs[0].line, sample: cs[0].text })
  return v
}

function walk(dir, out) {
  let ents
  try { ents = fs.readdirSync(dir, { withFileTypes: true }) } catch { return }
  for (const e of ents) {
    if (e.isDirectory()) {
      if (!SKIP_DIRS.has(e.name)) walk(path.join(dir, e.name), out)
    } else if (EXTS.has(path.extname(e.name))) out.push(path.join(dir, e.name))
  }
}

export function collectRoots(root, { all = false, spikes = false } = {}) {
  const roots = []
  const crates = path.join(root, 'apps/core/crates')
  const names = all ? [...NEW_CRATES, ...OLD_CRATES] : NEW_CRATES
  for (const c of names) if (fs.existsSync(path.join(crates, c))) roots.push(path.join(crates, c))
  for (const r of ['apps/win/src', 'apps/mac/Sources']) if (fs.existsSync(path.join(root, r))) roots.push(path.join(root, r))
  if (spikes && fs.existsSync(path.join(root, 'spikes/native'))) roots.push(path.join(root, 'spikes/native'))
  return roots
}

export const GENERATED_FILES = new Set(['apps/core/crates/ui-base/src/theme/generated.rs'])

export function isGenerated(rel, text) {
  if (GENERATED_FILES.has(rel.split(path.sep).join('/'))) return true
  return /^\/\/ This file was autogenerated by some hot garbage in the `uniffi` crate/.test(text)
}

export function scan(root, opts = {}) {
  const files = []
  for (const r of collectRoots(root, opts)) walk(r, files)
  const violations = []
  for (const f of files.sort()) {
    const rel = path.relative(root, f)
    const text = fs.readFileSync(f, 'utf8')
    if (isGenerated(rel, text)) continue
    violations.push(...checkFile(rel, text))
  }
  return { scanned: files.length, violations }
}

export function parseArgs(argv) {
  const o = { all: false, spikes: false, json: false, warnOnly: false }
  for (const a of argv) {
    if (a === '--all') o.all = true
    else if (a === '--spikes') o.spikes = true
    else if (a === '--json') o.json = true
    else if (a === '--warn-only') o.warnOnly = true
    else if (a.startsWith('--root=')) o.root = a.slice(7)
    else o.bad = a
  }
  return o
}

export function formatText(r) {
  const lines = r.violations.map((v) => {
    if (v.rule === 'comment') return `${v.file}:${v.first}: comment x${v.count} (${v.sample})`
    return `${v.file}: ${v.rule} ${v.lines} > ${v.limit}`
  })
  lines.push(`scanned ${r.scanned} files, ${r.violations.length} violations`)
  return lines.join('\n')
}

function main() {
  const o = parseArgs(process.argv.slice(2))
  if (o.bad) {
    console.error('dùng: node scripts/native-arch-check.mjs [--all] [--spikes] [--json] [--warn-only]')
    process.exit(2)
  }
  const root = o.root ? path.resolve(o.root) : path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
  const r = scan(root, o)
  console.log(o.json ? JSON.stringify(r, null, 2) : formatText(r))
  process.exit(r.violations.length && !o.warnOnly ? 1 : 0)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) main()
