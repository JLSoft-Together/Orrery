import { spawn, spawnSync } from 'node:child_process'
import { closeSync, mkdirSync, openSync, readFileSync } from 'node:fs'
import net from 'node:net'
import os from 'node:os'
import path from 'node:path'
import { createRequire } from 'node:module'

export function freePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer()
    srv.once('error', reject)
    srv.listen(0, '127.0.0.1', () => {
      const { port } = srv.address()
      srv.close(() => resolve(port))
    })
  })
}

export function viteBin(repo) {
  const req = createRequire(path.join(repo, 'apps/web/package.json'))
  return path.join(path.dirname(req.resolve('vite/package.json')), 'bin/vite.js')
}

export function killTree(pid) {
  if (!pid) return
  if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(pid), '/T', '/F'], { stdio: 'ignore', windowsHide: true })
  else {
    try {
      process.kill(-pid, 'SIGTERM')
    } catch {
      try {
        process.kill(pid, 'SIGTERM')
      } catch {
        return
      }
    }
  }
}

export async function waitHttp(url, isDead, timeoutMs = 60000) {
  const end = Date.now() + timeoutMs
  while (Date.now() < end) {
    if (isDead()) throw new Error('Vite dừng trước khi sẵn sàng')
    try {
      const res = await fetch(url)
      if (res.ok) return
    } catch {
      await new Promise((r) => setTimeout(r, 250))
    }
    await new Promise((r) => setTimeout(r, 150))
  }
  throw new Error(`Vite không sẵn sàng sau ${timeoutMs / 1000}s`)
}

export async function startVite(repo, { keep = false } = {}) {
  const port = await freePort()
  const logDir = path.join(os.tmpdir(), 'ccm-ui-shots')
  mkdirSync(logDir, { recursive: true })
  const logFile = path.join(logDir, `vite-${port}.log`)
  const fd = openSync(logFile, 'w')
  const child = spawn(process.execPath, [viteBin(repo), '--port', String(port), '--strictPort', '--host', '127.0.0.1'], {
    cwd: path.join(repo, 'apps/web'),
    env: { ...process.env, NO_COLOR: '1', FORCE_COLOR: '0' },
    stdio: ['ignore', fd, fd],
    detached: keep,
    windowsHide: true,
  })
  closeSync(fd)
  const state = { dead: false, code: null }
  child.on('exit', (code) => {
    state.dead = true
    state.code = code
  })
  if (keep) child.unref()
  const url = `http://127.0.0.1:${port}`
  try {
    await waitHttp(`${url}/scene.html`, () => state.dead)
  } catch (e) {
    killTree(child.pid)
    let tail = ''
    try {
      tail = readFileSync(logFile, 'utf8').split('\n').filter(Boolean).slice(-3).join(' | ')
    } catch {
      tail = ''
    }
    throw new Error(`${e.message}${tail ? ` (${tail})` : ''}`)
  }
  return { url, state, logFile, stop: () => killTree(child.pid) }
}
