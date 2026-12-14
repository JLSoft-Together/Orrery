import { spawn } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'

const CHROME_CANDIDATES = [
  process.env.CHROME_PATH,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Chromium.app/Contents/MacOS/Chromium',
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  'C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe',
  'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
].filter(Boolean)

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

export function findChrome() {
  return CHROME_CANDIDATES.find((p) => fs.existsSync(p))
}

export class Cdp {
  constructor(ws) {
    this.ws = ws
    this.id = 0
    this.pending = new Map()
    ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(ev.data)
      const p = this.pending.get(msg.id)
      if (!p) return
      this.pending.delete(msg.id)
      if (msg.error) p.reject(new Error(`${msg.error.message}`))
      else p.resolve(msg.result)
    })
  }

  send(method, params = {}) {
    const id = ++this.id
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject })
      this.ws.send(JSON.stringify({ id, method, params }))
    })
  }

  async evaluate(expression) {
    const r = await this.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text)
    return r.result.value
  }

  close() {
    this.ws.close()
  }
}

async function getJson(url) {
  const res = await fetch(url)
  return res.json()
}

async function openPage(port) {
  let list = []
  for (let i = 0; i < 60; i++) {
    try {
      list = await getJson(`http://127.0.0.1:${port}/json/list`)
      if (list.some((t) => t.type === 'page')) break
    } catch {}
    await sleep(100)
  }
  const page = list.find((t) => t.type === 'page')
  if (!page) throw new Error('khong co page target CDP')
  const ws = new WebSocket(page.webSocketDebuggerUrl)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve)
    ws.addEventListener('error', () => reject(new Error('ket noi CDP that bai')))
  })
  return new Cdp(ws)
}

export async function withBrowser(fn, { port } = {}) {
  if (port) {
    const cdp = await openPage(port)
    try {
      return await fn(cdp)
    } finally {
      cdp.close()
    }
  }
  const chrome = findChrome()
  if (!chrome) throw new Error('khong tim thay Chrome: dat CHROME_PATH hoac dung --cdp-port=<port>')
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'tokens-verify-'))
  const proc = spawn(chrome, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${dir}`, '--no-first-run', '--no-default-browser-check', '--disable-gpu', '--disable-extensions', 'about:blank'], { stdio: 'ignore' })
  let cdp
  try {
    let activePort
    for (let i = 0; i < 100 && !activePort; i++) {
      const f = path.join(dir, 'DevToolsActivePort')
      if (fs.existsSync(f)) activePort = Number(fs.readFileSync(f, 'utf8').split('\n')[0])
      else await sleep(100)
    }
    if (!activePort) throw new Error('Chrome khong mo cong CDP')
    cdp = await openPage(activePort)
    return await fn(cdp)
  } finally {
    cdp?.close()
    proc.kill('SIGKILL')
    await sleep(200)
    fs.rmSync(dir, { recursive: true, force: true })
  }
}

export const PAGE_PROBE = `(() => {
  window.__probe = (ctx) => {
    const root = document.documentElement
    for (const a of [...root.attributes]) root.removeAttribute(a.name)
    for (const [k, v] of Object.entries(ctx.attrs)) root.setAttribute(k, v)
    root.className = ctx.classes.join(' ')
    const el = document.createElement('div')
    const exp = document.createElement('div')
    document.body.append(el, exp)
    const cs = getComputedStyle(root)
    const out = {}
    const PROP = { color: 'color', shadow: 'boxShadow', image: 'backgroundImage' }
    for (const { key, kind, expected } of ctx.keys) {
      if (kind === 'raw') {
        out[key] = [cs.getPropertyValue('--ccm-' + key).trim(), expected]
        continue
      }
      const prop = PROP[kind]
      el.style[prop] = ''
      el.style.color = 'rgb(1, 2, 3)'
      el.style[prop] = 'var(--ccm-' + key + ')'
      exp.style[prop] = ''
      exp.style.color = 'rgb(1, 2, 3)'
      if (kind !== 'color') exp.style[prop] = expected
      out[key] = [getComputedStyle(el)[prop], kind === 'color' ? expected : getComputedStyle(exp)[prop]]
    }
    el.remove()
    exp.remove()
    return out
  }
  return true
})()`
