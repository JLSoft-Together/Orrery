import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const GEN = path.join(REPO, 'packages/shared/src/gen')
const check = process.argv.includes('--check')
const threads = process.env.JIN_MAX_THREADS || '4'

function collect(dir) {
  const out = new Map()
  if (!existsSync(dir)) return out
  for (const f of readdirSync(dir)) if (f.endsWith('.ts')) out.set(f, readFileSync(path.join(dir, f), 'utf8'))
  return out
}

function generate(dir) {
  rmSync(dir, { recursive: true, force: true })
  mkdirSync(dir, { recursive: true })
  try {
    execFileSync('cargo', ['test', '-j', threads, '-p', 'ui-api', '--lib', 'export_bindings'], {
      cwd: path.join(REPO, 'apps/core'),
      env: { ...process.env, TS_RS_EXPORT_DIR: dir },
      stdio: ['ignore', 'pipe', 'pipe'],
    })
  } catch (e) {
    console.error(String(e.stderr || e.message))
    process.exit(1)
  }
  const names = readdirSync(dir).filter((f) => f.endsWith('.ts') && f !== 'index.ts').map((f) => f.slice(0, -3)).sort()
  writeFileSync(path.join(dir, 'index.ts'), names.map((n) => `export type { ${n} } from './${n}'\n`).join(''))
  return names.length
}

if (check) {
  const tmp = mkdtempSync(path.join(os.tmpdir(), 'ts-gen-'))
  try {
    const dir = path.join(tmp, 'gen')
    generate(dir)
    const fresh = collect(dir)
    const have = collect(GEN)
    const bad = [...new Set([...fresh.keys(), ...have.keys()])].filter((f) => fresh.get(f) !== have.get(f)).sort()
    if (bad.length) {
      console.error(`gen lệch Rust (${bad.length}): ${bad.join(', ')}\nchạy: node scripts/ts-gen.mjs`)
      process.exit(1)
    }
    console.log(`ts-gen ok: ${fresh.size} file khớp`)
  } finally {
    rmSync(tmp, { recursive: true, force: true })
  }
} else {
  const n = generate(GEN)
  console.log(`ts-gen: ${n} type -> ${path.relative(REPO, GEN)}`)
}
