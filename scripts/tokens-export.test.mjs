import assert from 'node:assert/strict'
import fs from 'node:fs'
import test from 'node:test'
import { evalColorMix, mixSrgb, parseColor, toHex } from './lib/css-color.mjs'
import { cascade, evalColorMixes, makeResolver, parseCss } from './lib/css-engine.mjs'
import { KEYS } from './lib/token-keys.mjs'
import { buildSchema } from './lib/token-schema.mjs'
import { OUT_JSON, buildThemes, problems, render } from './tokens-export.mjs'
import { sameValue, structureProblems, validate } from './tokens-verify.mjs'

const resolve = (css, ctx, name) => makeResolver(cascade(parseCss(css), ctx))(name)
const root = (attrs = {}, classes = []) => ({ attrs, classes })

test('color-mix srgb: ink 6% voi transparent giu mau, alpha 0.06', () => {
  const c = evalColorMix('in srgb, #1b2a33 6%, transparent')
  assert.deepEqual(c.slice(0, 3).map(Math.round), [27, 42, 51])
  assert.ok(Math.abs(c[3] - 0.06) < 1e-9)
  assert.equal(toHex(c), '#1b2a330f')
})

test('color-mix srgb: 2 mau dac 50/50 va % thieu', () => {
  assert.equal(toHex(evalColorMix('in srgb, #000000, #ffffff')), '#808080')
  assert.equal(toHex(evalColorMix('in srgb, #000000 25%, #ffffff')), '#bfbfbf')
  assert.equal(toHex(evalColorMix('in srgb, #ff0000 100%, #0000ff 0%')), '#ff0000')
})

test('color-mix premultiplied: mau trong suot khong keo kenh', () => {
  const c = mixSrgb([255, 0, 0, 1], 50, [0, 0, 255, 0.5], 50)
  assert.ok(Math.abs(c[3] - 0.75) < 1e-9)
  assert.deepEqual(c.slice(0, 3).map(Math.round), [170, 0, 85])
})

test('color-mix tong % < 100 nhan alpha, long nhau, trong chuoi shadow', () => {
  const c = evalColorMix('in srgb, #ffffff 30%, #ffffff 30%')
  assert.ok(Math.abs(c[3] - 0.6) < 1e-9)
  assert.equal(evalColorMixes('color-mix(in srgb, color-mix(in srgb, #000000 50%, #ffffff) 50%, transparent)'), '#80808080')
  assert.equal(evalColorMixes('0 6px 16px -6px color-mix(in srgb, #2a7f9e 55%, transparent), inset 0 1px 0 rgb(255 255 255 / 0.22)'), '0 6px 16px -6px rgb(42 127 158 / 0.55), inset 0 1px 0 rgb(255 255 255 / 0.22)')
  assert.equal(evalColorMix('in oklch, red, blue'), null)
})

test('parseColor: hex 3/4/6/8, rgb cach space va phay, alpha %', () => {
  assert.deepEqual(parseColor('#fa0'), [255, 170, 0, 1])
  assert.equal(parseColor('#0000')[3], 0)
  assert.deepEqual(parseColor('rgb(1, 2, 3)'), [1, 2, 3, 1])
  assert.deepEqual(parseColor('rgb(1 2 3 / 50%)'), [1, 2, 3, 0.5])
  assert.equal(parseColor('url(x)'), null)
})

const CSS = `
:root { --a: #102030; --b: var(--a); --c: var(--missing, var(--b)); --d: var(--none); --e: var(--f); --f: var(--e); --soft: color-mix(in srgb, var(--b) 10%, transparent) }
.dark { --a: #ffffff }
:root[data-theme='x'] { --a: #00ff00 }
:root[data-theme='x']:not(.dark) { --a: #ff0000 }
@layer components { :root[data-theme='x'] { --a: #0000ff } }
:root[data-theme='y'] { --a: #111111 !important }
:root[data-theme='y'].dark { --a: #222222 }
:root[data-ui='next'] .child { --a: #999999 }
@media (min-width: 1px) { :root { --a: #abcdef } }
`

test('var long nhau, fallback long nhau, var thieu va vong tron tra undefined', () => {
  const r = (name, ctx = root()) => resolve(CSS, ctx, name)
  assert.equal(r('--b'), '#102030')
  assert.equal(r('--c'), '#102030')
  assert.equal(r('--d'), undefined)
  assert.equal(r('--e'), undefined)
  assert.equal(r('--soft'), '#1020301a')
})

test('cascade: specificity, :not, .dark, layer thua, !important, rule hau duoc bo qua', () => {
  const r = (ctx) => resolve(CSS, ctx, '--a')
  assert.equal(r(root({}, ['dark'])), '#ffffff')
  assert.equal(r(root({ 'data-theme': 'x' })), '#ff0000')
  assert.equal(r(root({ 'data-theme': 'x' }, ['dark'])), '#00ff00')
  assert.equal(r(root({ 'data-theme': 'y' }, ['dark'])), '#111111')
  assert.equal(r(root({ 'data-ui': 'next' })), '#102030')
})

test('theme cu: xcode-light dan xuat tu themes.css, console ghi de line', async () => {
  const doc = await buildThemes()
  const xl = doc.themes['xcode-light'].light
  assert.equal(xl.canvas, '#ececec')
  assert.equal(xl.line, '#1f1f241f')
  assert.equal(xl['line-strong'], '#1f1f2438')
  assert.equal(xl.side, xl.material)
  assert.equal(xl['bg-image'], 'none')
  assert.equal(xl['bg-a'], '#00000000')
  assert.equal(xl.hover, '#1f1f240f')
  const con = doc.themes.console.dark
  assert.equal(con.line, '#262a31')
  assert.equal(con['tab-on-bar'], 'inset 0 2px 0')
  assert.equal(con['chip-fill'], '0.75')
  assert.equal(doc.themes['xcode-dark'].dark['accent-soft'].length, 9)
})

test('theme cu: accent-hi sang hon accent, grid mix voi canvas', async () => {
  const doc = await buildThemes()
  for (const id of ['xcode-light', 'github-dark', 'monokai']) {
    const sc = doc.themes[id][doc.themes[id].schemes[0]]
    const a = parseColor(sc.accent)
    const h = parseColor(sc['accent-hi'])
    assert.ok(h[0] + h[1] + h[2] > a[0] + a[1] + a[2], id)
  }
  const sc = doc.themes.dracula.dark
  const [r, g, b] = parseColor(sc.canvas)
  const ink = parseColor(sc.ink)
  const grid = parseColor(sc.grid)
  assert.ok(Math.abs(grid[0] - (r * 0.93 + ink[0] * 0.07)) <= 1)
  assert.ok(Math.abs(grid[1] - (g * 0.93 + ink[1] * 0.07)) <= 1 && b >= 0)
})

test('palette: 9 tap x scheme, mist khong co khoi van day du, mono bg-image none, galaxy co sky', async () => {
  const doc = await buildThemes()
  const palettes = Object.entries(doc.themes).filter(([, t]) => t.kind === 'palette')
  assert.equal(palettes.reduce((n, [, t]) => n + t.schemes.length, 0), 9)
  assert.equal(doc.themes.mist.light.canvas, '#eef3f6')
  assert.equal(doc.themes.mist.light.surface, doc.themes.mist.light.material)
  assert.equal(doc.themes.mono.light['bg-image'], 'none')
  assert.match(doc.themes.mist.light['bg-image'], /^radial-gradient\(55% 45% at 6% 0%, #c9ece2, transparent 72%\)/)
  assert.ok(doc.themes.galaxy.sky.tiles.length >= 3)
  assert.equal(doc.themes.galaxy.stars, true)
  assert.equal(doc.themes.orrery.light.accent, '#bd5128')
})

test('22 id + 4 alias, 100% khoa co gia tri, frame day du', async () => {
  const doc = await buildThemes()
  assert.equal(Object.keys(doc.themes).length, 22)
  assert.deepEqual(Object.keys(doc.aliases).sort(), ['aurora', 'console-next', 'dawn', 'nebula'])
  assert.deepEqual(problems(doc), [])
  assert.equal(doc.themes.random.kind, 'generated')
  assert.equal(doc.frame.radius.card, 18)
  assert.equal(doc.frame.type['2xs'].size, 11)
  assert.equal(doc.frame.motion.stagger, 28)
  assert.deepEqual(doc.frame.ease.enter, [0.22, 1, 0.36, 1])
  for (const [id, t] of Object.entries(doc.themes)) {
    if (t.kind === 'generated') continue
    for (const s of t.schemes) assert.equal(Object.keys(t[s]).length, KEYS.length, `${id}.${s}`)
  }
})

test('problems bat khoa thieu va mau hong; validate bat loi schema', async () => {
  const doc = await buildThemes()
  const bad = structuredClone(doc)
  delete bad.themes.mist.light.ink
  bad.themes.mist.dark.accent = 'blue'
  assert.equal(problems(bad).length, 2)
  const schema = buildSchema()
  assert.deepEqual(validate(doc, schema, schema), [])
  assert.deepEqual(structureProblems(doc), [])
  assert.ok(validate(bad, schema, schema).length >= 2)
  const noLight = structuredClone(doc)
  delete noLight.themes.mist.light
  assert.equal(structureProblems(noLight).length, 1)
})

test('themes.json va schema tren dia khop nguon CSS (--check)', async () => {
  const doc = await buildThemes()
  assert.equal(fs.readFileSync(OUT_JSON, 'utf8'), render(doc))
  const again = await buildThemes()
  assert.equal(render(again), render(doc))
})

test('sameValue: mau +-1/255, shadow so tung mau, raw so chuoi', () => {
  assert.ok(sameValue('rgb(10, 20, 30)', 'color(srgb 0.0392 0.0784 0.1176 / 1)', 'color'))
  assert.ok(sameValue('rgb(10, 20, 31)', '#0a141e', 'color'))
  assert.ok(!sameValue('rgb(10, 20, 33)', '#0a141e', 'color'))
  assert.ok(!sameValue('rgba(10, 20, 30, 0.5)', '#0a141e', 'color'))
  assert.ok(sameValue('rgba(0, 0, 0, 0.2) 0px 8px 24px 0px', 'color(srgb 0 0 0 / 0.2) 0px 8px 24px 0px', 'shadow'))
  assert.ok(!sameValue('rgba(0, 0, 0, 0.2) 0px 8px 24px 0px', 'rgba(0, 0, 0, 0.2) 0px 9px 24px 0px', 'shadow'))
  assert.ok(sameValue('0.75', '0.75', 'raw') && !sameValue('1', '0.75', 'raw'))
})

test('hieu nang: buildThemes < 2s', async () => {
  const t0 = performance.now()
  await buildThemes()
  assert.ok(performance.now() - t0 < 2000)
})

test('shape: 15 theme cu co shape tu CSS classic, palette next khong co', async () => {
  const doc = await buildThemes()
  const legacy = Object.entries(doc.themes).filter(([, t]) => t.kind === 'legacy')
  assert.equal(legacy.length, 15)
  for (const [id, t] of legacy) assert.ok(t.shape, id)
  for (const [id, t] of Object.entries(doc.themes)) if (t.kind !== 'legacy') assert.equal(t.shape, undefined, id)
  const dracula = doc.themes.dracula.shape
  assert.deepEqual(dracula.radius, { window: 12, card: 12, control: 8, inner: 6 })
  assert.deepEqual(dracula.space, { gap_shell: 8, pane_ring_w: 2 })
  assert.deepEqual(dracula.label, { font: 'sans', case: 'none', tracking_milli_em: 0 })
  const consoleShape = doc.themes.console.shape
  assert.deepEqual(consoleShape.radius, { window: 6, card: 6, control: 4, inner: 3 })
  assert.deepEqual(consoleShape.space, { gap_shell: 6, pane_ring_w: 1 })
  assert.deepEqual(consoleShape.label, { font: 'mono', case: 'uppercase', tracking_milli_em: 80 })
  assert.deepEqual(consoleShape.density, { row: doc.frame.size.row, tab: doc.frame.size.tab, pane_head: doc.frame.size.pane_head })
})

test('shape: schema bat buoc shape cho legacy', async () => {
  const doc = await buildThemes()
  const schema = buildSchema()
  assert.deepEqual(validate(doc, schema, schema), [])
  const bad = structuredClone(doc)
  delete bad.themes.console.shape
  assert.ok(validate(bad, schema, schema).length >= 1)
  const worse = structuredClone(doc)
  worse.themes.console.shape.label.font = 'serif'
  assert.ok(validate(worse, schema, schema).length >= 1)
})

test('chrome: 3 elevation + 3 tint cho moi theme, tint sinh tu ink / accent', async () => {
  const doc = JSON.parse(fs.readFileSync(OUT_JSON, 'utf8'))
  let sets = 0
  for (const [id, t] of Object.entries(doc.themes)) {
    if (t.kind === 'generated') continue
    for (const s of t.schemes) {
      const c = t.chrome[s]
      assert.deepEqual(Object.keys(c.elevation), ['hairline', 'raised', 'floating'], id)
      assert.deepEqual(Object.keys(c.tint), ['hover', 'selected', 'accent'], id)
      const ink = parseColor(t[s].ink)
      const hover = parseColor(c.tint.hover)
      assert.deepEqual(hover.slice(0, 3).map(Math.round), ink.slice(0, 3).map(Math.round), id)
      assert.equal(toHex(parseColor(c.tint.selected)).slice(0, 7), t[s].accent.slice(0, 7), id)
      sets++
    }
  }
  assert.equal(sets, 24)
  assert.equal(doc.frame.elevation.floating_spread, -8)
  assert.equal(doc.frame.pane.seam_w, 1)
})
