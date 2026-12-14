import { evalColorMix, parseColor, splitTop, toHex, toRgbFn } from './css-color.mjs'

export function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '')
}

export function readBlock(text, start) {
  let depth = 0
  let quote = ''
  for (let i = start; i < text.length; i++) {
    const ch = text[i]
    if (quote) {
      if (ch === quote && text[i - 1] !== '\\') quote = ''
    } else if (ch === '"' || ch === "'") quote = ch
    else if (ch === '{') depth++
    else if (ch === '}') {
      depth--
      if (depth === 0) return i
    }
  }
  return text.length - 1
}

export function parseDecls(body) {
  const decls = []
  let depth = 0
  let quote = ''
  let cur = ''
  const flush = () => {
    const chunk = cur.trim()
    cur = ''
    if (!chunk || chunk.includes('{') || !chunk.startsWith('--')) return
    const idx = chunk.indexOf(':')
    if (idx < 0) return
    let value = chunk.slice(idx + 1).trim()
    const important = /\s*!important$/i.test(value)
    if (important) value = value.replace(/\s*!important$/i, '')
    decls.push({ prop: chunk.slice(0, idx).trim(), value: value.replace(/\s+/g, ' '), important })
  }
  for (const ch of body) {
    if (quote) {
      if (ch === quote) quote = ''
    } else if (ch === '"' || ch === "'") quote = ch
    else if (ch === '(' || ch === '{') depth++
    else if (ch === ')' || ch === '}') depth--
    if (ch === ';' && depth === 0 && !quote) flush()
    else cur += ch
  }
  flush()
  return decls
}

export function parseSimple(sel) {
  const out = { classes: [], attrs: [], nots: [], root: false, type: null, spec: 0 }
  const s = sel.trim()
  let pos = 0
  while (pos < s.length) {
    const rest = s.slice(pos)
    let m
    if (rest.startsWith(':root')) {
      out.root = true
      out.spec += 10
      pos += 5
    } else if (rest.startsWith(':not(')) {
      const close = findClose(s, pos + 4)
      if (close < 0) return null
      const inner = parseSimple(s.slice(pos + 5, close))
      if (!inner || inner.nots.length) return null
      out.nots.push(inner)
      out.spec += inner.spec
      pos = close + 1
    } else if ((m = /^\.[\w-]+/.exec(rest))) {
      out.classes.push(m[0].slice(1))
      out.spec += 10
      pos += m[0].length
    } else if (rest[0] === '[') {
      const end = rest.indexOf(']')
      if (end < 0) return null
      const am = /^\[\s*([\w-]+)\s*(?:=\s*(?:"([^"]*)"|'([^']*)'|([^\]\s]*))\s*)?\]$/.exec(rest.slice(0, end + 1))
      if (!am) return null
      out.attrs.push({ name: am[1], value: am[2] ?? am[3] ?? am[4] })
      out.spec += 10
      pos += end + 1
    } else if ((m = /^[a-z][\w-]*/.exec(rest))) {
      out.type = m[0]
      out.spec += 1
      pos += m[0].length
    } else return null
  }
  return out
}

function parseSelectorList(prelude) {
  const out = []
  for (const part of splitTop(prelude, ',')) {
    if (/[\s>+~*]/.test(part.replace(/\[[^\]]*\]/g, '').replace(/:not\([^)]*\)/g, ''))) continue
    if (/:(is|where|has|hover|focus|active|before|after|first|last|nth)/.test(part.replace(/:not\([^)]*\)/g, ''))) continue
    const simple = parseSimple(part)
    if (simple) out.push(simple)
  }
  return out
}

export function parseCss(css, layered = false, file = '') {
  const text = stripComments(css)
  const rules = []
  let i = 0
  while (i < text.length) {
    const open = text.indexOf('{', i)
    const semi = text.indexOf(';', i)
    if (open < 0) break
    if (semi >= 0 && semi < open && text.slice(i, semi).trim().startsWith('@')) {
      i = semi + 1
      continue
    }
    const prelude = text.slice(i, open).trim()
    const end = readBlock(text, open)
    const body = text.slice(open + 1, end)
    i = end + 1
    if (prelude.startsWith('@')) {
      if (/^@layer\b/.test(prelude)) rules.push(...parseCss(body, true, file))
      continue
    }
    const selectors = parseSelectorList(prelude)
    if (!selectors.length) continue
    const decls = parseDecls(body)
    if (decls.length) rules.push({ selectors, decls, layered, file })
  }
  return rules
}

export function matches(sel, ctx) {
  if (sel.type && sel.type !== 'html') return false
  for (const c of sel.classes) if (!ctx.classes.includes(c)) return false
  for (const a of sel.attrs) {
    const v = ctx.attrs[a.name]
    if (v === undefined || (a.value !== undefined && v !== a.value)) return false
  }
  return sel.nots.every((n) => !matches(n, ctx))
}

export function cascade(rules, ctx) {
  const best = new Map()
  let order = 0
  for (const rule of rules) {
    order++
    let spec = -1
    for (const s of rule.selectors) if (matches(s, ctx)) spec = Math.max(spec, s.spec)
    if (spec < 0) continue
    for (const d of rule.decls) {
      const rank = [d.important ? 1 : 0, rule.layered ? 0 : 1, spec, order]
      const cur = best.get(d.prop)
      if (!cur || compareRank(rank, cur.rank) >= 0) best.set(d.prop, { value: d.value, rank })
    }
  }
  const out = new Map()
  for (const [k, v] of best) out.set(k, v.value)
  return out
}

function compareRank(a, b) {
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return a[i] - b[i]
  return 0
}

function findClose(str, open) {
  let depth = 0
  for (let i = open; i < str.length; i++) {
    if (str[i] === '(') depth++
    else if (str[i] === ')') {
      depth--
      if (depth === 0) return i
    }
  }
  return -1
}

export function substituteVars(value, lookup, stack = []) {
  let out = ''
  let i = 0
  while (i < value.length) {
    const at = value.indexOf('var(', i)
    if (at < 0 || (at > 0 && /[\w-]/.test(value[at - 1]))) {
      if (at < 0) {
        out += value.slice(i)
        break
      }
      out += value.slice(i, at + 4)
      i = at + 4
      continue
    }
    const close = findClose(value, at + 3)
    if (close < 0) return undefined
    out += value.slice(i, at)
    const inner = value.slice(at + 4, close)
    const comma = splitTop(inner, ',')
    const name = comma[0].trim()
    const fallback = comma.length > 1 ? inner.slice(inner.indexOf(',') + 1).trim() : undefined
    let got = stack.includes(name) ? undefined : lookup(name, stack)
    if (got === undefined && fallback !== undefined) got = substituteVars(fallback, lookup, stack)
    if (got === undefined) return undefined
    out += got
    i = close + 1
  }
  return out
}

export function evalColorMixes(value) {
  let cur = value
  for (let guard = 0; guard < 50; guard++) {
    const matchesAll = [...cur.matchAll(/color-mix\(/g)]
    if (!matchesAll.length) return cur
    let replaced = false
    for (const m of matchesAll.reverse()) {
      const open = m.index + 9
      const close = findClose(cur, open)
      if (close < 0) return undefined
      const args = cur.slice(open + 1, close)
      if (/color-mix\(/.test(args)) continue
      const c = evalColorMix(args)
      if (!c) return undefined
      const whole = cur.slice(m.index, close + 1) === cur.trim()
      cur = cur.slice(0, m.index) + (whole ? toHex(c) : toRgbFn(c)) + cur.slice(close + 1)
      replaced = true
    }
    if (!replaced) return undefined
  }
  return undefined
}

export function normalizeValue(value) {
  const v = value.trim()
  const c = parseColor(v)
  if (c) return toHex(c)
  return v
}

export function makeResolver(vars, overrides = new Map()) {
  const cache = new Map()
  const lookup = (name, stack = []) => {
    if (overrides.has(name)) return overrides.get(name)
    if (cache.has(name)) return cache.get(name)
    const raw = vars.get(name)
    if (raw === undefined) return undefined
    const sub = substituteVars(raw, lookup, [...stack, name])
    const mixed = sub === undefined ? undefined : evalColorMixes(sub)
    const result = mixed === undefined ? undefined : normalizeValue(mixed)
    cache.set(name, result)
    return result
  }
  return lookup
}
