import path from 'node:path'
import { createRequire } from 'node:module'
import { fileURLToPath } from 'node:url'
import { startVite } from '../ui-shots/server.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..')
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')))
const secs = Number(args.secs ?? 60)
const fx = args.fx ?? 'default'
const scene = args.scene ?? 'galaxy-idle'
const KEYS = ['TaskDuration', 'LayoutCount', 'RecalcStyleCount', 'ScriptDuration', 'LayoutDuration', 'RecalcStyleDuration']

const { chromium } = createRequire(import.meta.url)('playwright')
const server = args.url ? { url: args.url, stop: () => undefined } : await startVite(REPO)
try {
  const browser = await chromium.launch({ channel: 'chrome' })
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 })
  if (fx !== 'default') await context.addInitScript((v) => localStorage.setItem('ccm.starsFx', v), fx)
  const page = await context.newPage()
  await page.goto(`${server.url}/scene.html?scene=${scene}&theme=galaxy`, { waitUntil: 'load', timeout: 60000 })
  await page.waitForFunction(() => window.__sceneReady === true, null, { timeout: 60000 })
  await page.evaluate(() => {
    window.__frames = 0
    const tick = () => {
      window.__frames++
      requestAnimationFrame(tick)
    }
    requestAnimationFrame(tick)
  })
  await page.waitForTimeout(1500)
  const cdp = await context.newCDPSession(page)
  await cdp.send('Performance.enable')
  const read = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.filter((m) => KEYS.includes(m.name)).map((m) => [m.name, m.value]))
  const f0 = await page.evaluate(() => window.__frames)
  const m0 = await read()
  await page.waitForTimeout(secs * 1000)
  const m1 = await read()
  const f1 = await page.evaluate(() => window.__frames)
  const info = await page.evaluate(() => ({
    fx: document.documentElement.getAttribute('data-stars-fx'),
    animations: document.getAnimations().length,
    running: document.getAnimations().filter((a) => a.playState === 'running').length,
  }))
  const out = { scene, fx, secs, ...info, frames: f1 - f0, fps: +((f1 - f0) / secs).toFixed(1) }
  for (const k of KEYS) out[k] = +(m1[k] - m0[k]).toFixed(4)
  out.taskMsPerSec = +((out.TaskDuration * 1000) / secs).toFixed(2)
  console.log(JSON.stringify(out))
  await browser.close()
} finally {
  server.stop()
}
