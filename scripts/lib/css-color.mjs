const NAMED = { white: [255, 255, 255, 1], black: [0, 0, 0, 1], transparent: [0, 0, 0, 0] }

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v))

function num(token, scale) {
  const t = token.trim()
  if (t.endsWith('%')) return (parseFloat(t) / 100) * scale
  return parseFloat(t)
}

function splitTop(str, sep) {
  const out = []
  let depth = 0
  let cur = ''
  for (const ch of str) {
    if (ch === '(') depth++
    else if (ch === ')') depth--
    if (ch === sep && depth === 0) {
      out.push(cur)
      cur = ''
    } else cur += ch
  }
  if (cur.trim() !== '' || out.length) out.push(cur)
  return out.map((s) => s.trim())
}

export { splitTop }

export function parseColor(input) {
  const s = String(input).trim().toLowerCase()
  if (NAMED[s]) return [...NAMED[s]]
  let m = /^#([0-9a-f]{3,8})$/.exec(s)
  if (m) {
    let h = m[1]
    if (h.length === 3 || h.length === 4) h = [...h].map((c) => c + c).join('')
    if (h.length !== 6 && h.length !== 8) return null
    const n = (i) => parseInt(h.slice(i, i + 2), 16)
    return [n(0), n(2), n(4), h.length === 8 ? n(6) / 255 : 1]
  }
  m = /^rgba?\((.*)\)$/.exec(s)
  if (m) {
    const body = m[1].replace('/', ' ').replace(/,/g, ' ').trim().split(/\s+/)
    if (body.length < 3 || body.length > 4) return null
    const rgb = body.slice(0, 3).map((t) => clamp(num(t, 255), 0, 255))
    const a = body.length === 4 ? clamp(num(body[3], 1), 0, 1) : 1
    if ([...rgb, a].some(Number.isNaN)) return null
    return [...rgb, a]
  }
  m = /^color\(srgb (.*)\)$/.exec(s)
  if (m) {
    const body = m[1].replace('/', ' ').trim().split(/\s+/)
    const rgb = body.slice(0, 3).map((t) => clamp(parseFloat(t) * 255, 0, 255))
    const a = body.length === 4 ? clamp(num(body[3], 1), 0, 1) : 1
    if ([...rgb, a].some(Number.isNaN)) return null
    return [...rgb, a]
  }
  return null
}

export function mixSrgb(c1, p1, c2, p2) {
  let w1 = p1
  let w2 = p2
  if (w1 === undefined && w2 === undefined) {
    w1 = 50
    w2 = 50
  } else if (w1 === undefined) w1 = 100 - w2
  else if (w2 === undefined) w2 = 100 - w1
  const sum = w1 + w2
  if (sum <= 0) return [0, 0, 0, 0]
  const k1 = w1 / sum
  const k2 = w2 / sum
  const a = (c1[3] * k1 + c2[3] * k2) * Math.min(1, sum / 100)
  const pa = c1[3] * k1 + c2[3] * k2
  if (pa === 0) return [0, 0, 0, 0]
  const ch = (i) => (c1[i] * c1[3] * k1 + c2[i] * c2[3] * k2) / pa
  return [ch(0), ch(1), ch(2), a]
}

export function evalColorMix(args) {
  const parts = splitTop(args, ',')
  if (parts.length !== 3 || !/^in\s+srgb$/i.test(parts[0])) return null
  const side = (p) => {
    const m = /^(.*?)(?:\s+(-?[\d.]+)%)?$/.exec(p.trim())
    const color = parseColor(m[1].trim())
    return color ? { color, pct: m[2] === undefined ? undefined : parseFloat(m[2]) } : null
  }
  const a = side(parts[1])
  const b = side(parts[2])
  if (!a || !b) return null
  return mixSrgb(a.color, a.pct, b.color, b.pct)
}

const hex2 = (v) => clamp(Math.round(v), 0, 255).toString(16).padStart(2, '0')

export function toHex(c) {
  const a = Math.round(clamp(c[3], 0, 1) * 255)
  return `#${hex2(c[0])}${hex2(c[1])}${hex2(c[2])}${a >= 255 ? '' : hex2(a)}`
}

export function toRgbFn(c) {
  const a = Math.round(clamp(c[3], 0, 1) * 1000) / 1000
  const r = (v) => Math.round(clamp(v, 0, 255) * 100) / 100
  return `rgb(${r(c[0])} ${r(c[1])} ${r(c[2])} / ${a})`
}

const lin = (v) => {
  const x = v / 255
  return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4
}
const gam = (x) => 255 * (x <= 0.0031308 ? 12.92 * x : 1.055 * Math.max(x, 0) ** (1 / 2.4) - 0.055)

export function rgbToOklch(c) {
  const r = lin(c[0])
  const g = lin(c[1])
  const b = lin(c[2])
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
  return { L, C: Math.hypot(A, B), h: Math.atan2(B, A) }
}

export function oklchToRgb({ L, C, h }) {
  const A = C * Math.cos(h)
  const B = C * Math.sin(h)
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3
  return [
    gam(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    gam(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    gam(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
  ]
}

export function inGamut(rgb) {
  return rgb.every((v) => v >= -0.5 && v <= 255.5)
}

export function lighten(c, factor) {
  const { L, C, h } = rgbToOklch(c)
  const L2 = clamp(L * (1 + factor), 0, 1)
  let chroma = C
  let rgb = oklchToRgb({ L: L2, C: chroma, h })
  for (let i = 0; i < 40 && !inGamut(rgb); i++) {
    chroma *= 0.95
    rgb = oklchToRgb({ L: L2, C: chroma, h })
  }
  return [...rgb.map((v) => clamp(v, 0, 255)), c[3]]
}

export function channelsClose(a, b, tol = 1) {
  return Math.abs(a[0] - b[0]) <= tol && Math.abs(a[1] - b[1]) <= tol && Math.abs(a[2] - b[2]) <= tol && Math.abs(a[3] - b[3]) * 255 <= tol
}
