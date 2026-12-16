import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const CRATE = path.join(ROOT, 'apps/core/crates/core-syntax')
const SAMPLES = path.join(CRATE, 'tests/samples')
const FIXTURES = path.join(CRATE, 'tests/fixtures')

export const SHIKI_LANG = {
  bash: 'shellscript',
  make: 'makefile',
}

const TOKEN_SCOPE = {
  'token-keyword': 'keyword',
  'token-string': 'string',
  'token-string-expression': 'string',
  'token-constant': 'number',
  'token-comment': 'comment',
  'token-function': 'func',
  'token-link': 'type',
  'token-punctuation': 'punct',
}

export function colorScope(color) {
  const m = /^var\(--shiki-(.+)\)$/.exec(color ?? '')
  return m ? (TOKEN_SCOPE[m[1]] ?? null) : null
}

export function byteOffsets(src) {
  const table = new Uint32Array(src.length + 1)
  let b = 0
  for (let i = 0; i < src.length; i++) {
    table[i] = b
    const c = src.charCodeAt(i)
    if (c < 0x80) b += 1
    else if (c < 0x800) b += 2
    else if (c >= 0xd800 && c <= 0xdbff) {
      b += 4
      table[++i] = b
    } else b += 3
  }
  table[src.length] = b
  return table
}

export function spansFromTokens(src, lines) {
  const table = byteOffsets(src)
  const out = []
  let lineStart = 0
  const rawLines = src.split('\n')
  lines.forEach((line, li) => {
    let at = lineStart
    for (const t of line) {
      const scope = colorScope(t.color)
      const end = at + t.content.length
      if (scope) {
        const s = table[at]
        const e = table[end]
        const last = out[out.length - 1]
        if (last && last[1] === s && last[2] === scope) last[1] = e
        else out.push([s, e, scope])
      }
      at = end
    }
    lineStart += (rawLines[li] ?? '').length + 1
  })
  return out
}

export function sampleLangs() {
  return fs
    .readdirSync(SAMPLES)
    .filter((f) => f.endsWith('.txt'))
    .map((f) => f.slice(0, -4))
    .sort()
}

async function createHl() {
  const { createRequire } = await import('node:module')
  const req = createRequire(path.join(ROOT, 'package.json'))
  const core = await import(req.resolve('shiki/core'))
  const eng = await import(req.resolve('shiki/engine/javascript'))
  const hl = await core.createHighlighterCore({
    themes: [core.createCssVariablesTheme({ name: 'ccm', variablePrefix: '--shiki-', fontStyle: true })],
    langs: [],
    engine: eng.createJavaScriptRegexEngine({ forgiving: true }),
  })
  return { hl, req }
}

export async function buildFixtures(langs = sampleLangs()) {
  const { hl, req } = await createHl()
  const out = new Map()
  for (const lang of langs) {
    const shiki = SHIKI_LANG[lang] ?? lang
    const mod = await import(req.resolve(`shiki/langs/${shiki}.mjs`))
    await hl.loadLanguage(...mod.default)
    const src = fs.readFileSync(path.join(SAMPLES, `${lang}.txt`), 'utf8')
    const lines = hl.codeToTokensBase(src, { lang: shiki, theme: 'ccm' })
    const fixture = { lang, shiki, src, spans: spansFromTokens(src, lines) }
    out.set(lang, `${JSON.stringify(fixture)}\n`)
  }
  return out
}

export async function run(argv) {
  const check = argv.includes('--check')
  const fixtures = await buildFixtures()
  fs.mkdirSync(FIXTURES, { recursive: true })
  const bad = []
  for (const [lang, text] of fixtures) {
    const file = path.join(FIXTURES, `${lang}.json`)
    if (check) {
      if (!fs.existsSync(file) || fs.readFileSync(file, 'utf8') !== text) bad.push(lang)
    } else fs.writeFileSync(file, text)
  }
  if (check) {
    const known = new Set(fixtures.keys())
    for (const f of fs.readdirSync(FIXTURES)) {
      if (f.endsWith('.json') && !known.has(f.slice(0, -5))) bad.push(`${f} (no sample)`)
    }
    if (bad.length) {
      console.error(`syntax-golden: stale fixtures: ${bad.join(', ')}`)
      return 1
    }
    console.log(`syntax-golden: ok ${fixtures.size} fixtures`)
    return 0
  }
  console.log(`syntax-golden: wrote ${fixtures.size} fixtures`)
  return 0
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  run(process.argv.slice(2)).then((c) => process.exit(c))
}
