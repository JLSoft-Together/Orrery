import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { createRequire } from 'node:module'
import { fileURLToPath } from 'node:url'
import { HELP, THEME_IDS, parseArgs, selectScenes } from './ui-shots/args.mjs'
import { compareImages, hasPixelDiff } from './ui-shots/compare.mjs'
import { imageName, isFailure, renderIndex, summaryLines } from './ui-shots/report.mjs'
import { startVite } from './ui-shots/server.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const FROZEN = Date.parse('2026-12-07T10:00:00Z')
const NOISE = /\[vite\]|favicon|DevTools/i
const SETTLE = async () => {
  let stable = 0
  for (let i = 0; i < 40 && stable < 3; i++) {
    await document.fonts.ready
    await new Promise((r) => setTimeout(r, 80))
    stable = [...document.fonts].every((f) => f.status !== 'loading') ? stable + 1 : 0
  }
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))
}
const NO_ANIM = '*,*::before,*::after{animation:none!important;transition:none!important;caret-color:transparent!important}'

const git = (...a) => {
  try {
    return execFileSync('git', a, { cwd: REPO, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).split('\n').map((s) => s.trim()).filter(Boolean)
  } catch {
    return []
  }
}

function changedFiles(base) {
  const diff = base ? git('diff', '--name-only', `${base}...HEAD`) : []
  return [...new Set([...diff, ...git('diff', '--name-only', 'HEAD'), ...git('ls-files', '--others', '--exclude-standard')])]
}

async function launchBrowser() {
  const { chromium } = createRequire(import.meta.url)('playwright')
  const tries = [{ label: 'chromium', opts: {} }, { label: 'chrome', opts: { channel: 'chrome' } }, { label: 'msedge', opts: { channel: 'msedge' } }]
  const errors = []
  for (const t of tries) {
    try {
      return { browser: await chromium.launch(t.opts), label: t.label }
    } catch (e) {
      errors.push(`${t.label}: ${String(e.message).split('\n')[0]}`)
    }
  }
  throw new Error(`không mở được trình duyệt (${errors.join('; ')})`)
}

async function openScene(browser, url, id, theme, width, hooks = {}) {
  const context = await browser.newContext({ viewport: { width, height: 800 }, deviceScaleFactor: 1, reducedMotion: 'reduce', colorScheme: theme === 'light' ? 'light' : 'dark' })
  await context.addInitScript((css) => {
    const add = () => {
      const el = document.createElement('style')
      el.textContent = css
      document.documentElement.appendChild(el)
    }
    if (document.documentElement) add()
    else new MutationObserver((_, o) => document.documentElement && (add(), o.disconnect())).observe(document, { childList: true })
  }, NO_ANIM)
  const page = await context.newPage()
  await page.clock.setFixedTime(FROZEN)
  const logs = []
  page.on('console', (m) => {
    if (m.type() === 'error' && !NOISE.test(m.text())) logs.push(m.text().split('\n')[0].slice(0, 200))
  })
  page.on('pageerror', (e) => logs.push(`pageerror: ${String(e.message).split('\n')[0].slice(0, 200)}`))
  await page.goto(`${url}/scene.html?scene=${encodeURIComponent(id)}&theme=${THEME_IDS[theme] ?? theme}`, { waitUntil: 'load', timeout: 30000 })
  await page.waitForFunction(() => window.__sceneReady === true, null, { timeout: hooks.timeout ?? 30000 })
  const err = await page.evaluate(() => window.__sceneError ?? null)
  return { context, page, logs, err }
}

async function listScenes(browser, url) {
  const { context, page, err } = await openScene(browser, url, '__list', 'dark', 1280)
  try {
    if (err) throw new Error(err)
    return await page.evaluate(() => window.__sceneList)
  } finally {
    await context.close()
  }
}

async function shoot(browser, url, job, dirs, opts) {
  const r = { scene: job.scene, theme: job.theme, width: job.width, status: 'same', overflow: false, console: [], error: null, diffFile: null }
  let ctx = null
  try {
    ctx = await openScene(browser, url, job.scene, job.theme, job.width)
    if (ctx.err) throw new Error(ctx.err)
    await ctx.page.waitForLoadState('networkidle', { timeout: 10000 }).catch(() => undefined)
    await ctx.page.evaluate(SETTLE)
    r.overflow = await ctx.page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)
    const png = await ctx.page.screenshot({ fullPage: true, animations: 'disabled', caret: 'hide' })
    r.console = ctx.logs
    const name = imageName(r)
    writeFileSync(path.join(dirs.shots, `${name}.png`), png)
    const basePath = path.join(dirs.baseline, `${name}.png`)
    const base = existsSync(basePath) ? readFileSync(basePath) : null
    const cmp = compareImages(png, base)
    r.status = cmp.status
    if (cmp.diff) {
      r.diffFile = `${name}--diff.png`
      writeFileSync(path.join(dirs.shots, r.diffFile), cmp.diff)
    }
    if (opts.updateBaseline) {
      mkdirSync(dirs.baseline, { recursive: true })
      writeFileSync(basePath, png)
    }
  } catch (e) {
    r.error = String(e.message ?? e).split('\n')[0].slice(0, 200)
  } finally {
    await ctx?.context.close().catch(() => undefined)
  }
  return r
}

async function pool(items, n, fn) {
  const out = new Array(items.length)
  let next = 0
  await Promise.all(Array.from({ length: Math.min(n, items.length) }, async () => {
    while (next < items.length) {
      const i = next++
      out[i] = await fn(items[i])
    }
  }))
  return out
}

async function main() {
  let opts
  try {
    opts = parseArgs(process.argv.slice(2))
  } catch (e) {
    console.error(`${e.message}\n${HELP}`)
    return 2
  }
  if (opts.help) {
    console.log(HELP)
    return 0
  }
  const outDir = path.join(REPO, 'docs/qa', opts.tag)
  const dirs = { shots: path.join(outDir, 'shots'), baseline: path.join(REPO, 'docs/qa/baseline') }
  let server = null
  let browser = null
  const stop = () => {
    if (server && !opts.keepServer) server.stop()
  }
  process.on('SIGINT', () => {
    stop()
    process.exit(130)
  })
  try {
    server = opts.url ? { url: opts.url, state: { dead: false }, stop: () => undefined } : await startVite(REPO, { keep: opts.keepServer })
    const launched = await launchBrowser()
    browser = launched.browser
    const all = await listScenes(browser, server.url)
    const scenes = selectScenes(all, { scene: opts.scene, changed: opts.changed, changedFiles: opts.changed ? changedFiles(opts.base) : [] })
    if (!scenes.length) {
      console.log('không có scene nào khớp')
      return 0
    }
    const picked = new Set(scenes.map((s) => s.id))
    if (existsSync(dirs.shots)) for (const f of readdirSync(dirs.shots)) if (f.endsWith('.png') && picked.has(f.split('--')[0])) rmSync(path.join(dirs.shots, f))
    mkdirSync(dirs.shots, { recursive: true })
    const jobs = scenes.flatMap((s) => opts.themes.flatMap((theme) => opts.widths.map((width) => ({ scene: s.id, theme, width }))))
    const results = await pool(jobs, opts.jobs, async (job) => (server.state.dead ? { ...job, status: 'same', overflow: false, console: [], error: 'Vite đã dừng giữa chừng', diffFile: null } : shoot(browser, server.url, job, dirs, opts)))
    const date = new Date().toISOString().slice(0, 16).replace('T', ' ')
    const indexPath = path.join(outDir, 'index.html')
    writeFileSync(indexPath, renderIndex({ tag: opts.tag, results, browser: launched.label, date }))
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 })
    const page = await ctx.newPage()
    await page.goto(`file:///${indexPath.replace(/\\/g, '/')}`, { waitUntil: 'load' })
    await page.screenshot({ path: path.join(outDir, 'contact.png'), fullPage: true })
    await ctx.close()
    for (const line of summaryLines(results, path.relative(REPO, indexPath).replace(/\\/g, '/'))) console.log(line)
    if (!hasPixelDiff()) console.log('lưu ý: thiếu pngjs, chỉ so sha256')
    return results.some(isFailure) ? 1 : 0
  } catch (e) {
    console.error(`ui-shots lỗi: ${e.message}`)
    return 1
  } finally {
    await browser?.close().catch(() => undefined)
    stop()
    if (opts.keepServer && server?.url && !opts.url) console.log(`Vite giữ chạy: ${server.url}`)
  }
}

main().then((code) => process.exit(code))
