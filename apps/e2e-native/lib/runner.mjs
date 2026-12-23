import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { startFakeTelegram } from '../fixtures/telegram.mjs'
import { createApp } from './app.mjs'
import { expect } from './assert.mjs'
import { Client } from './client.mjs'
import { launchApp } from './launch.mjs'
import { keepFailShots } from './report.mjs'
import { createSandbox } from './sandbox.mjs'
import { startStub } from './stub.mjs'

const withTimeout = (p, ms, label) => {
  let t
  const timeout = new Promise((_, rej) => {
    t = setTimeout(() => rej(Object.assign(new Error(`${label} exceeded budget ${ms}ms`), { code: 'budget' })), ms)
  })
  return Promise.race([p, timeout]).finally(() => clearTimeout(t))
}

async function attemptOnce(scenario, opts) {
  const sandbox = createSandbox({ allowOsInput: opts.osInput, allowAgentInput: scenario.agentInput })
  let stub = null
  let proc = null
  let client = null
  let telegram = null
  const t0 = Date.now()
  try {
    if (scenario.telegram) {
      telegram = await startFakeTelegram()
      Object.assign(sandbox.env, telegram.env())
    }
    let port
    if (opts.stub) {
      stub = await startStub({ token: sandbox.token, dataDir: sandbox.dataDir, outDir: sandbox.outDir, platform: opts.platform, temp: tmpdir(), unsupported: opts.stubUnsupported })
      port = stub.port
    } else {
      proc = await launchApp({ exe: opts.exe, sandbox })
      port = proc.port
    }
    client = await Client.connect({ port, token: sandbox.token, allowOsInput: opts.osInput })
    const app = createApp(client, { outDir: sandbox.outDir })
    app.info = await client.hello()
    if (scenario.seed) await app.seed(scenario.seed)
    const skip = (reason) => {
      throw Object.assign(new Error(reason), { code: 'skip' })
    }
    await withTimeout(scenario.run({ app, expect, skip, platform: opts.platform, telegram }), scenario.budgetMs, scenario.id)
    await app.quit().catch(() => {})
    return { status: 'pass', ms: Date.now() - t0 }
  } catch (e) {
    let shots = []
    if (opts.shotsOnFail && client && !client.closed && e.code !== 'skip') {
      await client.call('screenshot', { target: 'window', name: `fail-${scenario.id}` }).catch(() => {})
    }
    if (opts.shotsOnFail && e.code !== 'skip') shots = keepFailShots(sandbox.outDir, opts.reportDir, scenario.id)
    if (e.code === 'skip' || e.code === 'unsupported') return { status: 'skip', ms: Date.now() - t0, reason: e.code === 'skip' ? e.message : `unsupported: ${e.cmd ? `${e.cmd}: ` : ''}${e.message}` }
    return { status: 'fail', ms: Date.now() - t0, reason: `${e.code ? `${e.code}: ` : ''}${e.message}`.slice(0, 300), shots }
  } finally {
    client?.close()
    if (stub) await stub.close()
    if (proc) await proc.stop()
    if (telegram) await telegram.close()
    sandbox.dispose()
  }
}

export async function runScenario(scenario, opts) {
  const row = { id: scenario.id, group: scenario.group, gate: scenario.gate, budgetMs: scenario.budgetMs, attempts: 0 }
  let last
  const max = 1 + (opts.retry || 0)
  let firstFail = null
  for (let i = 0; i < max; i++) {
    if (opts.aborted?.()) return { ...row, status: 'skip', ms: 0, reason: 'aborted: user input detected' }
    row.attempts += 1
    last = await attemptOnce(scenario, opts)
    if (last.status !== 'fail') break
    firstFail ||= last
  }
  if (last.status === 'pass' && firstFail) return { ...row, ...last, status: 'flaky', reason: `first attempt: ${firstFail.reason}` }
  return { ...row, ...last }
}

export async function runAll(scenarios, opts) {
  const results = new Array(scenarios.length)
  const drain = async (queue, jobs) => {
    let next = 0
    const worker = async () => {
      while (next < queue.length) {
        const i = queue[next++]
        results[i] = await runScenario(scenarios[i], opts)
        opts.onResult?.(results[i])
      }
    }
    await Promise.all(Array.from({ length: jobs }, worker))
  }
  const all = [...scenarios.keys()]
  await drain(all.filter((i) => !scenarios[i].serial), Math.max(1, opts.jobs || 1))
  await drain(all.filter((i) => scenarios[i].serial), 1)
  return results
}

export const defaultReportDir = () => join(tmpdir(), `orrery-e2e-report-${Date.now()}`)
