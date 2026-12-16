import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const ALLOW = path.join(ROOT, 'scripts/lint-feedback.allow')
const WINDOW = 6

const TARGETS = [
  { dir: 'apps/win/src/features', ext: '.rs', kind: 'rust' },
  { dir: 'apps/mac/Sources', ext: '.swift', kind: 'swift', dirPrefix: 'Feature' },
]

const SPINNER = {
  rust: /\b(?:Spinner::|spinner\s*\(|Loader::|LoadingOverlay|BlockingSpinner|blocking_spinner|loading_overlay)/,
  swift: /\b(?:ProgressView\s*\(|ProgressView\b|LoadingOverlay|BlockingSpinner|ActivityIndicator)/,
}

const FULLSCREEN = {
  rust: /\.(?:size_full|inset_0|occlude)\s*\(|\.w_full\s*\(\)\s*\.h_full\s*\(|\.h_full\s*\(\)\s*\.w_full\s*\(/,
  swift: /maxHeight:\s*\.infinity|\.ignoresSafeArea|\.fullScreenCover|\.interactiveDismissDisabled|Color\.(?:black|white)\.opacity|\.allowsHitTesting\(\s*true\s*\)/,
}

const TIMER = {
  rust: /\.timer\s*\(|thread::sleep\s*\(|tokio::time::(?:sleep|interval)|\bsleep\s*\(\s*Duration|Instant::now\s*\(\)\s*\+|\bset_timeout\b|\bsetTimeout\b/,
  swift: /Task\.sleep\b|Timer\.(?:scheduledTimer|publish)\b|\bTimer\s*\(\s*timeInterval|DispatchQueue[\w.()]*\.asyncAfter|\.asyncAfter\s*\(|DispatchSource\.makeTimerSource|Task\.sleep\s*\(nanoseconds|\bsetTimeout\b/,
}

export const RULES = ['fullscreen-spinner', 'own-timer']

function isComment(line, kind) {
  return line.trimStart().startsWith('//')
}

export function scanSource(source, kind) {
  const lines = source.split('\n')
  const out = []
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    if (isComment(line, kind)) continue
    if (SPINNER[kind].test(line)) {
      const lo = Math.max(0, i - WINDOW)
      const hi = Math.min(lines.length - 1, i + WINDOW)
      for (let j = lo; j <= hi; j++) {
        if (!isComment(lines[j], kind) && FULLSCREEN[kind].test(lines[j])) {
          out.push({ line: i + 1, rule: 'fullscreen-spinner', text: line.trim() })
          break
        }
      }
    }
    if (TIMER[kind].test(line)) out.push({ line: i + 1, rule: 'own-timer', text: line.trim() })
  }
  return out
}

export function isTestFile(rel) {
  return /(?:^|\/)(?:tests?\.rs|[\w]*_tests?\.rs|tests?|[\w]*Tests?\.swift)$/.test(rel) || /\/Tests?\//.test(rel)
}

export function parseAllow(text) {
  const set = new Set()
  for (const raw of text.split('\n')) {
    const l = raw.trim()
    if (!l || l.startsWith('#')) continue
    const [file, rule] = l.split(/\s+/)
    set.add(`${file}\t${rule ?? '*'}`)
  }
  return set
}

export function isAllowed(allow, rel, rule) {
  return allow.has(`${rel}\t${rule}`) || allow.has(`${rel}\t*`)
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

function roots(t) {
  const base = path.join(ROOT, t.dir)
  if (!t.dirPrefix) return [base]
  if (!existsSync(base)) return []
  return readdirSync(base, { withFileTypes: true })
    .filter((e) => e.isDirectory() && e.name.startsWith(t.dirPrefix))
    .map((e) => path.join(base, e.name))
}

function main() {
  const allow = existsSync(ALLOW) ? parseAllow(readFileSync(ALLOW, 'utf8')) : new Set()
  const problems = []
  let files = 0
  for (const t of TARGETS) {
    for (const root of roots(t)) {
      for (const file of walk(root, t.ext)) {
        const rel = path.relative(ROOT, file).split(path.sep).join('/')
        if (isTestFile(rel)) continue
        files++
        for (const v of scanSource(readFileSync(file, 'utf8'), t.kind)) {
          if (!isAllowed(allow, rel, v.rule)) problems.push(`${rel}:${v.line} ${v.rule} ${v.text}`)
        }
      }
    }
  }
  for (const p of problems) console.error(p)
  const by = {}
  for (const p of problems) {
    const rule = p.split(' ')[1]
    by[rule] = (by[rule] ?? 0) + 1
  }
  console.log(`lint-feedback: ${files} files, ${problems.length} violation(s) ${JSON.stringify(by)}`)
  if (problems.length) process.exit(1)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
