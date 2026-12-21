import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const REPO = path.resolve(ROOT, '../..')
const ARB_DIR = path.join(REPO, 'apps/mobile/lib/l10n')
const RES_DIR = path.join(ROOT, 'app/src/main/res')
const OUT_NAME = 'strings_arb.xml'
const LOCALES = { en: 'values', vi: 'values-vi' }
const QUANTITY = { '=0': 'zero', zero: 'zero', '=1': 'one', one: 'one', '=2': 'two', two: 'two', few: 'few', many: 'many', other: 'other' }

export function snakeName(key) {
  return key
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1_$2')
    .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
    .toLowerCase()
}

export function placeholderOrder(key, enText, meta) {
  const declared = Object.keys(meta?.placeholders ?? {})
  const seen = [...enText.matchAll(/\{(\w+)\}/g)].map((m) => m[1])
  const plural = parsePlural(enText)
  if (plural && !declared.includes(plural.variable) && !seen.includes(plural.variable)) seen.unshift(plural.variable)
  const order = [...declared]
  for (const name of seen) if (!order.includes(name)) order.push(name)
  return order
}

function closingBrace(text, open) {
  let depth = 0
  for (let i = open; i < text.length; i++) {
    if (text[i] === '{') depth++
    else if (text[i] === '}') {
      depth--
      if (depth === 0) return i
    }
  }
  throw new Error(`unbalanced braces in ${JSON.stringify(text)}`)
}

export function parsePlural(text) {
  const match = /\{(\w+),\s*plural\s*,/.exec(text)
  if (!match) return null
  const start = match.index
  const end = closingBrace(text, start)
  const body = text.slice(start + match[0].length, end)
  const cases = {}
  let i = 0
  while (i < body.length) {
    const head = /^\s*(=\d+|zero|one|two|few|many|other)\s*\{/.exec(body.slice(i))
    if (!head) {
      if (body.slice(i).trim() === '') break
      throw new Error(`bad plural case in ${JSON.stringify(text)}`)
    }
    const open = i + head[0].length - 1
    const close = closingBrace(body, open)
    cases[head[1]] = body.slice(open + 1, close)
    i = close + 1
  }
  if (!('other' in cases)) throw new Error(`plural without other in ${JSON.stringify(text)}`)
  return { variable: match[1], prefix: text.slice(0, start), suffix: text.slice(end + 1), cases }
}

export function escapeXml(text, formatted) {
  let out = text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/\\/g, '\\\\')
    .replace(/'/g, "\\'")
    .replace(/"/g, '\\"')
    .replace(/\n/g, '\\n')
  if (formatted) out = out.replace(/%/g, '%%')
  return out
}

function guardStart(text) {
  return /^[@?]/.test(text) ? `\\${text}` : text
}

export function formatText(text, order, types) {
  const formatted = order.length > 0
  const parts = text.split(/(\{\w+\})/)
  const body = parts
    .map((part) => {
      const m = /^\{(\w+)\}$/.exec(part)
      if (m && order.includes(m[1])) {
        const index = order.indexOf(m[1]) + 1
        return `%${index}$${types[m[1]] === 'int' ? 'd' : 's'}`
      }
      return escapeXml(part, formatted)
    })
    .join('')
  return guardStart(body)
}

function placeholderTypes(meta, plural) {
  const types = {}
  for (const [name, spec] of Object.entries(meta?.placeholders ?? {})) types[name] = spec?.type === 'int' || spec?.type === 'num' ? 'int' : 'String'
  if (plural) types[plural.variable] = 'int'
  return types
}

export function convertEntry(key, enText, localText, meta) {
  const name = snakeName(key)
  const enPlural = parsePlural(enText)
  const localPlural = parsePlural(localText)
  const order = placeholderOrder(key, enText, meta)
  const types = placeholderTypes(meta, enPlural)
  if (!enPlural && !localPlural) {
    return [{ kind: 'string', name, value: formatText(localText, order, types), formatted: order.length > 0 }]
  }
  const plural = localPlural ?? { variable: enPlural.variable, prefix: '', suffix: '', cases: { other: localText } }
  const items = {}
  for (const [rawCase, body] of Object.entries(plural.cases)) {
    const quantity = QUANTITY[rawCase]
    if (!quantity || quantity === 'zero') continue
    items[quantity] = formatText(plural.prefix + body + plural.suffix, order, types)
  }
  const out = [{ kind: 'plurals', name, items }]
  const zeroSource = enPlural && ('=0' in enPlural.cases || 'zero' in enPlural.cases)
  if (zeroSource) {
    const zeroBody = plural.cases['=0'] ?? plural.cases.zero ?? plural.cases.other
    out.push({ kind: 'string', name: `${name}_zero`, value: formatText(plural.prefix + zeroBody + plural.suffix, order, types), formatted: true })
  }
  return out
}

export function renderXml(entries) {
  const lines = ['<?xml version="1.0" encoding="utf-8"?>', '<resources>']
  for (const e of entries) {
    if (e.kind === 'string') {
      const attr = !e.formatted && e.value.includes('%') ? ' formatted="false"' : ''
      lines.push(`    <string name="${e.name}"${attr}>${e.value}</string>`)
    } else {
      lines.push(`    <plurals name="${e.name}">`)
      for (const q of ['zero', 'one', 'two', 'few', 'many', 'other']) {
        if (e.items[q] !== undefined) lines.push(`        <item quantity="${q}">${e.items[q]}</item>`)
      }
      lines.push('    </plurals>')
    }
  }
  lines.push('</resources>', '')
  return lines.join('\n')
}

export function readArb(file) {
  return JSON.parse(readFileSync(file, 'utf8').replace(/^\uFEFF/, ''))
}

export function convert(en, vi) {
  const keys = Object.keys(en).filter((k) => !k.startsWith('@'))
  const missing = keys.filter((k) => !(k in vi))
  const extra = Object.keys(vi).filter((k) => !k.startsWith('@') && !(k in en))
  if (missing.length || extra.length) throw new Error(`arb key mismatch: missing in vi ${missing.join(',')}; only in vi ${extra.join(',')}`)
  const names = new Map()
  for (const key of keys) {
    const name = snakeName(key)
    if (names.has(name)) throw new Error(`name clash ${key} and ${names.get(name)} -> ${name}`)
    names.set(name, key)
  }
  const out = { en: [], vi: [] }
  for (const key of keys) {
    out.en.push(...convertEntry(key, en[key], en[key], en[`@${key}`]))
    out.vi.push(...convertEntry(key, en[key], vi[key], en[`@${key}`]))
  }
  return out
}

function existingNames(dir, skip) {
  const names = new Set()
  if (!existsSync(dir)) return names
  for (const file of readdirSync(dir)) {
    if (!file.endsWith('.xml') || file === skip) continue
    for (const m of readFileSync(path.join(dir, file), 'utf8').matchAll(/<(?:string|plurals)\s+name="([^"]+)"/g)) names.add(m[1])
  }
  return names
}

function main() {
  const en = readArb(path.join(ARB_DIR, 'app_en.arb'))
  const vi = readArb(path.join(ARB_DIR, 'app_vi.arb'))
  const out = convert(en, vi)
  for (const [locale, folder] of Object.entries(LOCALES)) {
    const dir = path.join(RES_DIR, folder)
    const taken = existingNames(dir, OUT_NAME)
    const clash = out[locale].filter((e) => taken.has(e.name)).map((e) => e.name)
    if (clash.length) throw new Error(`${folder}: generated names already defined elsewhere: ${clash.join(', ')}`)
    mkdirSync(dir, { recursive: true })
    writeFileSync(path.join(dir, OUT_NAME), renderXml(out[locale]))
  }
  const strings = out.en.filter((e) => e.kind === 'string').length
  const plurals = out.en.filter((e) => e.kind === 'plurals').length
  console.log(`ok ${strings} strings, ${plurals} plurals per locale`)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main()
