import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const WEB = path.join(ROOT, 'apps', 'web', 'src')
const RUST = [path.join(ROOT, 'apps', 'core', 'crates'), path.join(ROOT, 'apps', 'shell', 'src')]
const FIXTURE = path.join(ROOT, 'apps', 'core', 'crates', 'core-prefs', 'tests', 'fixtures', 'keys.txt')
const KEY = /['"`](ccm\.[A-Za-z0-9_.:-]*)/g
const PRELOAD = path.join(ROOT, 'apps', 'shell', 'shim', 'preload.ts')
const MIRRORS = [
  { key: 'ccm.locale', channel: 'ccm:locale', rust: 'host-core appearance (shell-appearance.json locale)', from: 'core/stores/settings.ts' },
  { key: 'ccm.theme', channel: 'ccm:appearance', rust: 'host-core appearance (look, background)', from: 'core/stores/settings.ts readLook' },
  { key: 'ccm.nextTheme', channel: 'ccm:appearance', rust: 'host-core appearance (look, background)', from: 'features/next/stores/uiGen.ts readLook' },
  { key: 'ccm.next.custom', channel: 'ccm:appearance', rust: 'host-core appearance (look, background)', from: 'features/next/stores/uiGen.ts readLook' },
  { key: 'ccm.prompts', channel: 'ccm:prompts-get', rust: 'core-desk prompts.json (after ccm.prompts.coreMigrated)', from: 'features/prompts/lib/legacyPrompts.ts' },
]

function walk(dir, keep, out = []) {
  for (const name of readdirSync(dir)) {
    if (name === 'node_modules' || name === 'target' || name === 'tests' || name === 'fixtures') continue
    const full = path.join(dir, name)
    if (statSync(full).isDirectory()) walk(full, keep, out)
    else if (keep(full)) out.push(full)
  }
  return out
}

function keysIn(text) {
  return [...text.matchAll(KEY)].map((m) => m[1])
}

export function webKeys() {
  const files = walk(WEB, (f) => /\.(ts|vue)$/.test(f) && !/\.(test|spec)\.ts$/.test(f))
  const keys = new Set()
  for (const f of files) for (const k of keysIn(readFileSync(f, 'utf8'))) if (k !== 'ccm.') keys.add(k)
  return [...keys].sort()
}

export function rustKeys() {
  const files = RUST.flatMap((d) => walk(d, (f) => f.endsWith('.rs') && !/(^|[\\/_])tests?\.rs$/.test(f) && !f.includes(`${path.sep}core-prefs${path.sep}`)))
  const found = new Map()
  for (const f of files) {
    const text = readFileSync(f, 'utf8').split('#[cfg(test)]')[0]
    for (const k of keysIn(text)) {
      if (k === 'ccm.') continue
      if (!found.has(k)) found.set(k, new Set())
      found.get(k).add(path.relative(ROOT, f).replaceAll('\\', '/'))
    }
  }
  return found
}

export function fixtureKeys(web) {
  return web.flatMap((k) => (/[.:]$/.test(k) ? [`${k}a1`, `${k}b2`] : [k]))
}

const covers = (pattern, key) => (/[.:]$/.test(pattern) ? key.startsWith(pattern) : key === pattern)

function main() {
  const web = webKeys()
  const rust = rustKeys()
  const shared = web.filter((k) => [...rust.keys()].some((r) => covers(r, k) || covers(k, r)))
  const fixture = fixtureKeys(web)
  if (process.argv.includes('--write-fixture')) {
    writeFileSync(FIXTURE, `${fixture.join('\n')}\n`)
    console.log(`wrote ${path.relative(ROOT, FIXTURE)} (${fixture.length} keys)`)
    return
  }
  if (process.argv.includes('--check')) {
    const current = readFileSync(FIXTURE, 'utf8').split('\n').filter(Boolean)
    const missing = fixture.filter((k) => !current.includes(k))
    if (missing.length) {
      console.error(`fixture is missing ${missing.length} web keys: ${missing.join(', ')}; run node scripts/prefs-keys.mjs --write-fixture`)
      process.exit(1)
    }
    console.log(`fixture ok (${current.length} keys, web ${web.length})`)
    return
  }
  const preload = readFileSync(PRELOAD, 'utf8')
  const broken = MIRRORS.filter((m) => !web.includes(m.key) || !preload.includes(`'${m.channel}'`))
  if (broken.length) {
    console.error(`mirror table is stale: ${broken.map((m) => `${m.key} / ${m.channel}`).join(', ')}`)
    process.exit(1)
  }
  console.log(`web keys: ${web.length}`)
  console.log(`kept by a Rust store too (native reads Rust, prefs keeps the web copy): ${MIRRORS.length}`)
  for (const m of MIRRORS) console.log(`  ${m.key}\t${m.channel}\t${m.rust}\t${m.from}`)
  console.log(`also named in Rust (non-test): ${shared.length}`)
  for (const k of shared) {
    const where = [...rust.entries()].filter(([r]) => covers(r, k) || covers(k, r)).flatMap(([, f]) => [...f])
    console.log(`  ${k}\t${[...new Set(where)].join(', ')}`)
  }
}

main()
