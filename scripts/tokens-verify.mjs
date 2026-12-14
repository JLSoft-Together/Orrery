import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseColor } from './lib/css-color.mjs'
import { PAGE_PROBE, withBrowser } from './lib/cdp-probe.mjs'
import { KEYS, kindOf } from './lib/token-keys.mjs'
import { CSS_FILES, OUT_JSON, OUT_SCHEMA, ROOT, legacyDirectKeys, loadSources } from './tokens-export.mjs'

export function validate(value, schema, root, at = '$') {
  const errs = []
  const s = schema.$ref ? resolveRef(root, schema.$ref) : schema
  const type = Array.isArray(value) ? 'array' : value === null ? 'null' : typeof value
  if (s.const !== undefined && value !== s.const) errs.push(`${at}: can ${JSON.stringify(s.const)}`)
  if (s.enum && !s.enum.includes(value)) errs.push(`${at}: ngoai enum ${JSON.stringify(s.enum)}`)
  if (s.type && !(s.type === type || (s.type === 'number' && type === 'number'))) return [...errs, `${at}: can ${s.type}, co ${type}`]
  if (typeof value === 'string') {
    if (s.pattern && !new RegExp(s.pattern).test(value)) errs.push(`${at}: khong khop pattern (${value.slice(0, 40)})`)
    if (s.minLength !== undefined && value.length < s.minLength) errs.push(`${at}: rong`)
  }
  if (type === 'array') {
    if (s.minItems !== undefined && value.length < s.minItems) errs.push(`${at}: it hon ${s.minItems} muc`)
    if (s.maxItems !== undefined && value.length > s.maxItems) errs.push(`${at}: nhieu hon ${s.maxItems} muc`)
    if (s.items) value.forEach((v, i) => errs.push(...validate(v, s.items, root, `${at}[${i}]`)))
  }
  if (type === 'object') {
    const keys = Object.keys(value)
    for (const r of s.required ?? []) if (!(r in value)) errs.push(`${at}: thieu khoa ${r}`)
    if (s.minProperties !== undefined && keys.length < s.minProperties) errs.push(`${at}: it hon ${s.minProperties} khoa`)
    if (s.maxProperties !== undefined && keys.length > s.maxProperties) errs.push(`${at}: nhieu hon ${s.maxProperties} khoa`)
    for (const k of keys) {
      const sub = s.properties?.[k]
      if (sub) errs.push(...validate(value[k], sub, root, `${at}.${k}`))
      else if (s.additionalProperties === false) errs.push(`${at}: khoa la ${k}`)
      else if (s.additionalProperties && typeof s.additionalProperties === 'object') errs.push(...validate(value[k], s.additionalProperties, root, `${at}.${k}`))
    }
  }
  for (const rule of s.allOf ?? []) {
    if (!rule.if || validate(value, rule.if, root, at).length === 0) errs.push(...validate(value, rule.then ?? {}, root, at))
  }
  return errs
}

function resolveRef(root, ref) {
  return ref
    .replace(/^#\//, '')
    .split('/')
    .reduce((o, k) => o[k], root)
}

export function structureProblems(doc) {
  const errs = []
  for (const [id, t] of Object.entries(doc.themes)) {
    if (t.pair && !doc.themes[t.pair]) errs.push(`${id}.pair tro toi id khong co: ${t.pair}`)
    if (t.kind === 'generated') continue
    for (const s of ['light', 'dark']) if (t.schemes.includes(s) !== (s in t)) errs.push(`${id}: schemes va khoi ${s} khong khop`)
  }
  return errs
}

const tokenRe = /rgba?\([^)]*\)|color\(srgb [^)]*\)/g

export function sameValue(a, b, kind) {
  if (kind === 'color') {
    const x = parseColor(a)
    const y = parseColor(b)
    return !!x && !!y && [0, 1, 2].every((i) => Math.abs(x[i] - y[i]) <= 1) && Math.abs(x[3] - y[3]) * 255 <= 1
  }
  if (kind === 'raw') return a === b
  const ca = a.match(tokenRe) ?? []
  const cb = b.match(tokenRe) ?? []
  if (a.replace(tokenRe, '#') !== b.replace(tokenRe, '#') || ca.length !== cb.length) return false
  return ca.every((c, i) => sameValue(c, cb[i], 'color'))
}

function contexts(doc, rules) {
  const out = []
  for (const [id, t] of Object.entries(doc.themes)) {
    if (t.kind === 'generated') continue
    for (const s of t.schemes) {
      const dark = s === 'dark'
      if (t.kind === 'palette') out.push({ id, s, attrs: { 'data-ui': 'next', 'data-glass': 'reduced', 'data-next-theme': id }, classes: dark ? ['dark'] : [], keys: KEYS })
      else out.push({ id, s, attrs: id === 'light' || id === 'dark' ? {} : { 'data-theme': id }, classes: dark ? ['dark'] : [], keys: legacyDirectKeys(rules, id, dark) })
    }
  }
  return out
}

async function cdpCompare(doc, opts) {
  const { texts, rules } = loadSources()
  const ctxs = contexts(doc, rules)
  const mismatches = []
  let compared = 0
  await withBrowser(async (cdp) => {
    await cdp.evaluate(`(() => { for (const t of ${JSON.stringify(texts)}) { const s = document.createElement('style'); s.textContent = t; document.head.append(s) } return true })()`)
    await cdp.evaluate(PAGE_PROBE)
    for (const c of ctxs) {
      const scheme = doc.themes[c.id][c.s]
      const keys = c.keys.map((key) => ({ key, kind: kindOf(key), expected: scheme[key] }))
      const got = await cdp.evaluate(`window.__probe(${JSON.stringify({ attrs: c.attrs, classes: c.classes, keys })})`)
      for (const { key, kind } of keys) {
        compared++
        const [browser, expected] = got[key]
        if (!sameValue(browser, expected, kind)) mismatches.push(`${c.id}.${c.s}.${key}: json=${scheme[key]} browser=${browser}`)
      }
    }
  }, { port: opts.port })
  return { compared, mismatches, themes: ctxs.length }
}

async function main(argv) {
  const t0 = performance.now()
  const doc = JSON.parse(fs.readFileSync(OUT_JSON, 'utf8'))
  const schema = JSON.parse(fs.readFileSync(OUT_SCHEMA, 'utf8'))
  const errs = [...validate(doc, schema, schema), ...structureProblems(doc)]
  if (errs.length) {
    console.error(errs.slice(0, 40).join('\n'))
    console.error(`schema: ${errs.length} loi`)
    return 1
  }
  console.log(`schema ok: ${path.relative(ROOT, OUT_JSON)} khop ${path.relative(ROOT, OUT_SCHEMA)} (${Object.keys(doc.themes).length} id)`)
  if (!argv.some((a) => a.startsWith('--cdp'))) return 0
  const portArg = argv.find((a) => a.startsWith('--cdp-port='))
  const r = await cdpCompare(doc, { port: portArg ? Number(portArg.slice(11)) : undefined })
  if (r.mismatches.length) {
    console.error(r.mismatches.slice(0, 60).join('\n'))
    console.error(`cdp: ${r.mismatches.length}/${r.compared} token lech (${r.themes} theme x scheme)`)
    return 1
  }
  console.log(`cdp ok: ${r.compared} token, ${r.themes} theme x scheme, khop getComputedStyle +-1/255, ${Math.round(performance.now() - t0)}ms (css: ${CSS_FILES.length} file)`)
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exit(await main(process.argv.slice(2)))
}
