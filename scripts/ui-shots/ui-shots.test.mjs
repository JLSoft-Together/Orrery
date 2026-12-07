import assert from 'node:assert/strict'
import test from 'node:test'
import { THEME_IDS, parseArgs, selectScenes } from './args.mjs'
import { compareImages } from './compare.mjs'
import { renderIndex, statusOf, summaryLines } from './report.mjs'

const scenes = [
  { id: 'accounts-page', covers: ['features/accounts'] },
  { id: 'quota-bar', covers: ['features/next/components/NextQuotaBar', 'features/quota'] },
]

test('parseArgs defaults', () => {
  const o = parseArgs([])
  assert.deepEqual(o.themes, ['dark', 'light'])
  assert.deepEqual(o.widths, [1280, 375])
  assert.equal(o.jobs, 2)
  assert.equal(o.tag, 'adhoc')
  assert.equal(o.scene, null)
})

test('parseArgs values, equals form and jobs clamp', () => {
  const o = parseArgs(['--scene', 'a,b', '--tag=v116', '--widths', '800,375', '--themes=light', '--jobs', '9', '--update-baseline', '--keep-server', '--url', 'http://x:1/'])
  assert.deepEqual(o.scene, ['a', 'b'])
  assert.equal(o.tag, 'v116')
  assert.deepEqual(o.widths, [800, 375])
  assert.deepEqual(o.themes, ['light'])
  assert.equal(o.jobs, 4)
  assert.equal(o.updateBaseline, true)
  assert.equal(o.keepServer, true)
  assert.equal(o.url, 'http://x:1')
})

test('parseArgs rejects bad input', () => {
  assert.throws(() => parseArgs(['--nope']), /cờ lạ/)
  assert.throws(() => parseArgs(['--themes', 'neon']), /theme/)
  assert.throws(() => parseArgs(['--widths', 'abc']), /width/)
  assert.throws(() => parseArgs(['--tag', '../x']), /tag/)
  assert.throws(() => parseArgs(['--scene']), /thiếu/)
  assert.throws(() => parseArgs(['stray']), /đối số/)
  assert.ok(THEME_IDS.dark && THEME_IDS.light)
})

test('selectScenes by id, unknown id and changed files', () => {
  assert.deepEqual(selectScenes(scenes, { scene: ['quota-bar'] }).map((s) => s.id), ['quota-bar'])
  assert.throws(() => selectScenes(scenes, { scene: ['zzz'] }), /không tồn tại/)
  assert.equal(selectScenes(scenes, {}).length, 2)
  const hit = selectScenes(scenes, { changed: true, changedFiles: ['apps\\web\\src\\features\\quota\\forecast.ts'] })
  assert.deepEqual(hit.map((s) => s.id), ['quota-bar'])
  assert.equal(selectScenes(scenes, { changed: true, changedFiles: ['apps/web/src/features/accounts/stores/accounts.ts'] }).length, 1)
  assert.equal(selectScenes(scenes, { changed: true, changedFiles: ['README.md'] }).length, 0)
  assert.equal(selectScenes(scenes, { changed: true, changedFiles: ['apps/web/src/dev/scenes/helpers.ts'] }).length, 2)
})

test('compareImages new, same and sha fallback', () => {
  const a = Buffer.from('aaaa')
  assert.equal(compareImages(a, null).status, 'new')
  assert.equal(compareImages(a, Buffer.from('aaaa')).status, 'same')
})

test('compareImages detects a pixel change and size change', async () => {
  const { PNG } = await import('pngjs')
  const make = (w, h, rgb) => {
    const p = new PNG({ width: w, height: h })
    for (let i = 0; i < p.data.length; i += 4) p.data.set([rgb[0], rgb[1], rgb[2], 255], i)
    return p
  }
  const base = PNG.sync.write(make(4, 4, [10, 10, 10]))
  const tweak = make(4, 4, [10, 10, 10])
  tweak.data.set([200, 10, 10, 255], 0)
  const changed = compareImages(PNG.sync.write(tweak), base)
  assert.equal(changed.status, 'changed')
  assert.equal(changed.diffPixels, 1)
  assert.ok(changed.diff.length > 0)
  const sized = compareImages(PNG.sync.write(make(5, 4, [10, 10, 10])), base)
  assert.equal(sized.status, 'changed')
  assert.equal(sized.diffPixels, -1)
  const within = make(4, 4, [12, 10, 10])
  assert.equal(compareImages(PNG.sync.write(within), base).status, 'same')
})

const row = (o) => ({ scene: 's', theme: 'dark', width: 1280, status: 'same', overflow: false, console: [], error: null, diffFile: null, ...o })

test('statusOf priority', () => {
  assert.equal(statusOf(row({})), 'OK')
  assert.equal(statusOf(row({ status: 'new' })), 'NEW')
  assert.equal(statusOf(row({ status: 'changed' })), 'CHANGED')
  assert.equal(statusOf(row({ status: 'changed', overflow: true })), 'OVERFLOW')
  assert.equal(statusOf(row({ overflow: true, console: ['x'] })), 'CONSOLE')
  assert.equal(statusOf(row({ error: 'boom', console: ['x'] })), 'ERROR')
})

test('summaryLines stays within 20 lines and ends with index', () => {
  const many = Array.from({ length: 40 }, (_, i) => row({ scene: `s${i}`, console: i < 6 ? ['err'] : [] }))
  const lines = summaryLines(many, 'docs/qa/x/index.html')
  assert.ok(lines.length <= 20)
  assert.match(lines.at(-1), /index: docs\/qa\/x\/index.html/)
  assert.match(lines.at(-2), /^tổng 40/)
})

test('renderIndex marks changed, overflow, console and escapes html', () => {
  const html = renderIndex({
    tag: 't',
    browser: 'chrome',
    date: 'd',
    results: [row({ status: 'changed', diffFile: 's--dark--1280--diff.png' }), row({ theme: 'light', overflow: true }), row({ width: 375, console: ['<b>x</b>'] }), row({ width: 800, error: 'boom' })],
  })
  assert.match(html, /figure class="changed"/)
  assert.match(html, /figure class="overflow"/)
  assert.match(html, /figure class="console"/)
  assert.match(html, /figure class="error"/)
  assert.match(html, /src="shots\/s--dark--1280\.png"/)
  assert.match(html, /shots\/s--dark--1280--diff\.png/)
  assert.ok(!html.includes('<b>x</b>'))
  assert.ok(!/—|·/.test(html))
})
