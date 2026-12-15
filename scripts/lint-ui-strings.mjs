import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const KEYS_JSON = path.join(ROOT, 'apps/core/crates/ui-base/i18n/en.json')
const EXTRA_JSON = path.join(ROOT, 'apps/core/crates/ui-base/i18n/extra/en.json')
const ALLOW = path.join(ROOT, 'scripts/lint-ui-strings.allow')
const TARGETS = [
  { dir: 'apps/win/src', ext: '.rs', kind: 'rust' },
  { dir: 'apps/mac/Sources', ext: '.swift', kind: 'swift' },
]

const RUST_CALLS = ['label(', '.child(', 'Tooltip::new(', 'text(']
const SWIFT_CALLS = ['Text(', 'Button(', 'Label(', '.help(', '.accessibilityLabel(', 'Toggle(', '.navigationTitle(']
const KEY_USE = { rust: /\bt!\(\s*"([^"]+)"/g, swift: /\bL10n\.t\(\s*"([^"]+)"/g }

export function literalRegex(kind) {
  const calls = (kind === 'rust' ? RUST_CALLS : SWIFT_CALLS).map((c) => {
    const esc = c.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    return c.startsWith('.') ? esc : `(?<![A-Za-z0-9_])${esc}`
  })
  return new RegExp(`(?:${calls.join('|')})\\s*"((?:[^"\\\\]|\\\\.)*)"`, 'g')
}

export function findLiterals(source, kind, allow = new Set()) {
  const out = []
  const re = literalRegex(kind)
  const lines = source.split('\n')
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    if (line.trimStart().startsWith('//')) continue
    re.lastIndex = 0
    for (let m = re.exec(line); m; m = re.exec(line)) {
      const text = m[1]
      if (/\p{L}/u.test(text) && !allow.has(text)) out.push({ line: i + 1, text })
    }
  }
  return out
}

export function findKeys(source, kind) {
  return [...source.matchAll(KEY_USE[kind])].map((m) => m[1])
}

function walk(dir, ext, out = []) {
  if (!existsSync(dir)) return out
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name)
    if (e.isDirectory()) walk(p, ext, out)
    else if (e.name.endsWith(ext)) out.push(p)
  }
  return out
}

function loadAllow() {
  if (!existsSync(ALLOW)) return new Set()
  return new Set(readFileSync(ALLOW, 'utf8').split('\n').map((l) => l.trim()).filter((l) => l && !l.startsWith('#')))
}

function main() {
  const keys = new Set(Object.keys(JSON.parse(readFileSync(KEYS_JSON, 'utf8'))))
  if (existsSync(EXTRA_JSON)) for (const k of Object.keys(JSON.parse(readFileSync(EXTRA_JSON, 'utf8')))) keys.add(k)
  const allow = loadAllow()
  const problems = []
  let files = 0
  for (const { dir, ext, kind } of TARGETS) {
    for (const file of walk(path.join(ROOT, dir), ext)) {
      files++
      const src = readFileSync(file, 'utf8')
      const rel = path.relative(ROOT, file)
      for (const l of findLiterals(src, kind, allow)) problems.push(`${rel}:${l.line} literal "${l.text}"`)
      for (const k of findKeys(src, kind)) if (!keys.has(k)) problems.push(`${rel} unknown key "${k}"`)
    }
  }
  for (const p of problems) console.error(p)
  console.log(`lint-ui-strings: ${files} files, ${problems.length} problem(s)`)
  if (problems.length) process.exit(1)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
