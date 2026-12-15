import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { checkFile, formatText } from './native-arch-check.mjs'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const mac = path.join(root, 'apps/mac')
const files = []
const GENERATED = new Set(['Sources/OrreryFFI'])

function walk(dir) {
  let ents
  try { ents = fs.readdirSync(dir, { withFileTypes: true }) } catch { return }
  for (const e of ents) {
    const p = path.join(dir, e.name)
    if (e.isDirectory() && GENERATED.has(path.relative(mac, p).split(path.sep).join('/'))) continue
    if (e.isDirectory()) walk(p)
    else if (e.name.endsWith('.swift')) files.push(p)
  }
}

for (const d of ['App', 'Sources', 'Tests']) walk(path.join(mac, d))
const violations = []
const RAW_STYLE = [/RGBA\(/, /\.font\(/, /\bColor\(/, /Color\.(red|blue|green|black|white|gray|orange|yellow)\b/, /\.padding\((\.\w+, )?[0-9]/, /spacing: [1-9]/, /\.frame\((width|height|minWidth|maxWidth|minHeight|maxHeight): [1-9]/]
const featureDir = /^apps\/mac\/Sources\/(Feature\w+|Router)\//

function rawStyle(rel, text) {
  if (!featureDir.test(rel.split(path.sep).join('/'))) return []
  const out = []
  text.split('\n').forEach((line, i) => {
    const hit = RAW_STYLE.find((re) => re.test(line))
    if (hit) out.push({ file: rel, rule: 'comment', count: 1, first: i + 1, sample: `raw-style ${hit.source}` })
  })
  return out
}

for (const f of files.sort()) {
  const rel = path.relative(root, f)
  const text = fs.readFileSync(f, 'utf8')
  violations.push(...checkFile(rel, text), ...rawStyle(rel, text))
}
console.log(formatText({ scanned: files.length, violations }))
process.exit(violations.length ? 1 : 0)
