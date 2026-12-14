import { spawn } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { E2EError } from './client.mjs'

export function readE2eJson(dataDir) {
  const f = join(dataDir, 'e2e.json')
  if (!existsSync(f)) return null
  try {
    const j = JSON.parse(readFileSync(f, 'utf8'))
    return Number.isInteger(j.port) && j.port > 0 ? j : null
  } catch {
    return null
  }
}

export async function waitForE2eJson(dataDir, { timeoutMs = 30000, intervalMs = 100, isDead = () => false } = {}) {
  const t0 = Date.now()
  while (Date.now() - t0 < timeoutMs) {
    const j = readE2eJson(dataDir)
    if (j) return j
    if (isDead()) throw new E2EError('launch_failed', 'app exited before writing e2e.json')
    await new Promise((r) => setTimeout(r, intervalMs))
  }
  throw new E2EError('timeout', `e2e.json not written in ${timeoutMs}ms`, { timeoutMs })
}

export async function launchApp({ exe, args = [], sandbox, timeoutMs = 30000, spawnFn = spawn }) {
  if (!exe) throw new E2EError('launch_failed', 'no --exe given and no --stub')
  const child = spawnFn(exe, args, { env: { ...process.env, ...sandbox.env }, stdio: 'ignore', detached: false })
  let dead = false
  child.on('exit', () => {
    dead = true
  })
  child.on('error', () => {
    dead = true
  })
  try {
    const info = await waitForE2eJson(sandbox.dataDir, { timeoutMs, isDead: () => dead })
    return {
      port: info.port,
      pid: info.pid ?? child.pid,
      async stop() {
        if (dead) return
        child.kill('SIGTERM')
        const t0 = Date.now()
        while (!dead && Date.now() - t0 < 3000) await new Promise((r) => setTimeout(r, 50))
        if (!dead) child.kill('SIGKILL')
      },
    }
  } catch (e) {
    child.kill('SIGKILL')
    throw e
  }
}
