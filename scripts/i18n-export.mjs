import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { tsImport } from 'tsx/esm/api'
import { createI18n } from 'vue-i18n'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const BASE = path.join(ROOT, 'apps/core/crates/ui-base')
const I18N_DIR = path.join(BASE, 'i18n')
const GOLDEN = path.join(BASE, 'tests/golden/i18n-plural.json')
const WEB_I18N = path.join(ROOT, 'apps/web/src/i18n')
const PLURALS = [null, 0, 1, 2, 5]
const check = process.argv.includes('--check')

export function flatten(tree, prefix = '', out = {}) {
  for (const [k, v] of Object.entries(tree)) {
    if (typeof v === 'string') out[prefix + k] = v
    else flatten(v, `${prefix}${k}.`, out)
  }
  return out
}

export function unflatten(flat) {
  const root = {}
  for (const [key, value] of Object.entries(flat)) {
    const parts = key.split('.')
    let node = root
    for (const part of parts.slice(0, -1)) {
      if (node[part] === undefined) node[part] = {}
      else if (typeof node[part] !== 'object') throw new Error(`i18n key collision: ${key} under a string key`)
      node = node[part]
    }
    const leaf = parts[parts.length - 1]
    if (node[leaf] !== undefined) throw new Error(`i18n key collision: ${key}`)
    node[leaf] = value
  }
  return root
}

export function sortedJson(obj) {
  const sorted = {}
  for (const k of Object.keys(obj).sort()) sorted[k] = obj[k]
  return `${JSON.stringify(sorted, null, 1)}\n`
}

export function placeholderNames(message) {
  return [...new Set([...message.matchAll(/\{([A-Za-z_]\w*)\}/g)].map((m) => m[1]))]
}

export function goldenEntries(locale, flat, translate) {
  const out = []
  for (const key of Object.keys(flat).sort()) {
    const msg = flat[key]
    if (!/[{|]/.test(msg)) {
      const o = translate(locale, key, {}, null)
      if (o !== msg) out.push({ l: locale, k: key, a: {}, p: null, o })
      continue
    }
    const names = placeholderNames(msg)
    const plural = msg.includes('|')
    for (const p of plural ? PLURALS : [null]) {
      const args = {}
      for (const n of names) if (!(p !== null && (n === 'n' || n === 'count'))) args[n] = `v_${n}`
      out.push({ l: locale, k: key, a: args, p, o: translate(locale, key, { ...args }, p) })
    }
  }
  return out
}

async function main() {
  const load = async (f) => (await tsImport(pathToFileURL(path.join(WEB_I18N, f)).href, import.meta.url)).default
  const messages = { en: await load('en.ts'), vi: await load('vi.ts') }
  const flats = { en: flatten(messages.en), vi: flatten(messages.vi) }
  const i18n = createI18n({ legacy: false, locale: 'en', messages: { en: unflatten(flats.en), vi: unflatten(flats.vi) }, missingWarn: false, fallbackWarn: false, warnHtmlMessage: false })
  const translate = (locale, key, args, p) => i18n.global.t(key, args, p === null ? { locale } : { locale, plural: p })
  const files = new Map()
  for (const l of ['en', 'vi']) files.set(path.join(I18N_DIR, `${l}.json`), sortedJson(flats[l]))
  for (const l of ['en', 'vi']) {
    const extra = path.join(I18N_DIR, 'extra', `${l}.json`)
    if (!existsSync(extra)) files.set(extra, '{}\n')
  }
  const golden = [...goldenEntries('en', flats.en, translate), ...goldenEntries('vi', flats.vi, translate)]
  files.set(GOLDEN, `${JSON.stringify(golden)}\n`)
  let bad = 0
  for (const [file, text] of files) {
    if (check) {
      const cur = existsSync(file) ? readFileSync(file, 'utf8') : null
      if (cur !== text) {
        console.error(`i18n-export: out of date ${path.relative(ROOT, file)}`)
        bad++
      }
    } else {
      mkdirSync(path.dirname(file), { recursive: true })
      writeFileSync(file, text)
    }
  }
  const nEn = Object.keys(flats.en).length
  const nVi = Object.keys(flats.vi).length
  if (nEn !== nVi) {
    console.error(`i18n-export: key count differs en=${nEn} vi=${nVi}`)
    bad++
  }
  console.log(`i18n-export ${check ? 'check' : 'write'}: ${nEn} x 2 keys, ${golden.length} golden cases${bad ? `, ${bad} problem(s)` : ', ok'}`)
  if (bad) process.exit(1)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main()
