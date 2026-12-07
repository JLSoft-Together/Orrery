import path from 'node:path'
import { createRequire } from 'node:module'
import { fileURLToPath } from 'node:url'
import { startVite } from '../ui-shots/server.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..')
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')))
const runs = Number(args.runs ?? 5)
const scene = args.scene ?? 'workspace-12'
const theme = args.theme ?? 'orrery-dark'
const SETTLE_MS = 1200 + 240
const KEYS = ['ScriptDuration', 'TaskDuration', 'LayoutDuration', 'RecalcStyleDuration', 'JSHeapUsedSize', 'Nodes']

const { chromium } = createRequire(import.meta.url)('playwright')
const server = args.url ? { url: args.url, stop: () => undefined } : await startVite(REPO)
const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b)
  return s[Math.floor(s.length / 2)]
}
try {
  const browser = await chromium.launch({ channel: 'chrome' })
  const samples = []
  for (let i = 0; i <= runs; i++) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 })
    const page = await context.newPage()
    const cdp = await context.newCDPSession(page)
    await cdp.send('Performance.enable')
    const t0 = Date.now()
    await page.goto(`${server.url}/scene.html?scene=${scene}&theme=${theme}`, { waitUntil: 'load', timeout: 60000 })
    await page.waitForFunction(() => window.__sceneReady === true, null, { timeout: 60000 })
    const readyMs = Date.now() - t0 - SETTLE_MS
    const error = await page.evaluate(() => window.__sceneError ?? null)
    if (error) throw new Error(error)
    await cdp.send('HeapProfiler.collectGarbage')
    const metrics = Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.filter((m) => KEYS.includes(m.name)).map((m) => [m.name, m.value]))
    const components = await page.evaluate(() => {
      const count = (v) => {
        if (!v || typeof v !== 'object') return 0
        let n = 0
        if (v.component) n += 1 + count(v.component.subTree)
        if (Array.isArray(v.children)) for (const c of v.children) n += count(c)
        if (v.suspense) n += count(v.suspense.activeBranch)
        return n
      }
      return count(document.getElementById('app')?._vnode)
    })
    if (i > 0)
      samples.push({
        readyMs,
        scriptMs: metrics.ScriptDuration * 1000,
        taskMs: metrics.TaskDuration * 1000,
        layoutMs: (metrics.LayoutDuration + metrics.RecalcStyleDuration) * 1000,
        heapMb: metrics.JSHeapUsedSize / 1048576,
        nodes: metrics.Nodes,
        components,
      })
    await context.close()
  }
  const out = { scene, runs }
  for (const k of Object.keys(samples[0])) out[k] = +median(samples.map((s) => s[k])).toFixed(1)
  console.log(JSON.stringify(out))
  await browser.close()
} finally {
  server.stop()
}
