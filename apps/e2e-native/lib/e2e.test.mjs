import assert from 'node:assert/strict'
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
import { createApp } from './app.mjs'
import { Client, E2EError } from './client.mjs'
import { main } from './cli.mjs'
import { launchApp, readE2eJson } from './launch.mjs'
import { runAll, runScenario } from './runner.mjs'
import { createSandbox } from './sandbox.mjs'
import { startStub } from './stub.mjs'

async function boot(extra = {}) {
  const sb = createSandbox()
  const stub = await startStub({ token: sb.token, dataDir: sb.dataDir, outDir: sb.outDir, temp: tmpdir(), ...extra })
  return { sb, stub, done: async () => { await stub.close(); sb.dispose() } }
}

test('client: token, hello, one client, errors', async () => {
  const { sb, stub, done } = await boot()
  try {
    await assert.rejects(Client.connect({ port: stub.port, token: 'wrong' }), (e) => e.code === 'connect_failed')
    const c = await Client.connect({ port: stub.port, token: sb.token })
    const info = await c.hello()
    assert.equal(info.sandbox, true)
    await assert.rejects(Client.connect({ port: stub.port, token: sb.token }), (e) => e.code === 'connect_failed')
    const app = createApp(c)
    await assert.rejects(app.find('nope.id'), (e) => e instanceof E2EError && e.code === 'not_found')
    await assert.rejects(app.find({ role: 'row' }), (e) => e.code === 'ambiguous')
    await assert.rejects(app.call('menu', {}), (e) => e.code === 'unsupported')
    await assert.rejects(app.call('mcp', { tool: 'list_sessions', args: {} }), (e) => e.code === 'unsupported')
    await assert.rejects(app.seed('telegram', { api: 'http://127.0.0.1:1', token: 't', pairedChatId: 1 }), (e) => e.code === 'unsupported')
    await assert.rejects(app.call('app', { op: 'open-link', url: 'https://example.com/x' }), (e) => e.code === 'bad_args')
    assert.deepEqual(await app.call('app', { op: 'open-link', url: 'agent-monitor://focus?k=a&t=b' }), {})
    assert.deepEqual(await app.call('app', { op: 'second-instance', args: [] }), { exited: true, code: 0 })
    assert.equal(await app.count('rail.row.*'), 3)
    assert.equal(await app.exists('toolbar.open'), true)
    assert.equal(await app.exists('zzz'), false)
    await assert.rejects(app.waitFor({ id: 'zzz', visible: true }, 50), (e) => e.code === 'timeout')
    c.close()
  } finally {
    await done()
  }
})

test('client: os key blocked locally without allow, timeout and close reject', async () => {
  const { sb, stub, done } = await boot()
  try {
    const c = await Client.connect({ port: stub.port, token: sb.token, defaultTimeoutMs: 100 })
    await assert.rejects(createApp(c).key('Ctrl+K', undefined, { os: true }), (e) => e.code === 'forbidden')
    await createApp(c).key('Ctrl+K')
    assert.deepEqual(stub.state.log, ['Ctrl+K'])
    c.close()
    await new Promise((r) => setTimeout(r, 30))
    await assert.rejects(c.call('tree'), (e) => e.code === 'closed')
  } finally {
    await done()
  }
})

test('client: hello rejects non-sandbox app', async () => {
  const sb = createSandbox()
  const stub = await startStub({ token: sb.token, dataDir: sb.dataDir, outDir: sb.outDir, temp: join(tmpdir(), 'other-root') })
  try {
    const c = await Client.connect({ port: stub.port, token: sb.token })
    await assert.rejects(c.hello(), (e) => e.code === 'forbidden')
    c.close()
  } finally {
    await stub.close()
    sb.dispose()
  }
})

test('launch: reads e2e.json, fails when app dies or no exe', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'e2e-launch-'))
  assert.equal(readE2eJson(dir), null)
  writeFileSync(join(dir, 'e2e.json'), '{"port":1234,"pid":9}')
  assert.deepEqual(readE2eJson(dir), { port: 1234, pid: 9 })
  await assert.rejects(launchApp({ exe: '', sandbox: { env: {}, dataDir: dir } }), (e) => e.code === 'launch_failed')
  const sb = createSandbox()
  await assert.rejects(launchApp({ exe: process.execPath, args: ['-e', '0'], sandbox: sb, timeoutMs: 3000 }), (e) => e.code === 'launch_failed' || e.code === 'timeout')
  sb.dispose()
})

const sc = (id, run, extra = {}) => ({ id, group: 'g', gate: 'G2', budgetMs: 1000, seed: null, run, ...extra })
const opts = (o = {}) => ({ stub: true, platform: 'mac', retry: 0, reportDir: mkdtempSync(join(tmpdir(), 'e2e-rep-')), ...o })

test('runner: pass, fail, skip, budget, flaky, sandbox cleanup', async () => {
  const pass = await runScenario(sc('p', async ({ app, expect }) => expect(await app.count('rail.row.*')).toBe(3)), opts())
  assert.equal(pass.status, 'pass')
  const fail = await runScenario(sc('f', async ({ expect }) => expect(1).toBe(2)), opts())
  assert.equal(fail.status, 'fail')
  assert.match(fail.reason, /toBe/)
  const skip = await runScenario(sc('s', async ({ app }) => app.call('menu', {})), opts())
  assert.equal(skip.status, 'skip')
  assert.match(skip.reason, /unsupported/)
  const skip2 = await runScenario(sc('s2', async ({ skip }) => skip('no thing')), opts())
  assert.equal(skip2.reason, 'no thing')
  const slow = await runScenario(sc('slow', () => new Promise(() => {}), { budgetMs: 50 }), opts())
  assert.equal(slow.status, 'fail')
  assert.match(slow.reason, /budget/)
  let n = 0
  const flaky = await runScenario(sc('fl', async () => { if (n++ === 0) throw new Error('boom') }), opts({ retry: 1 }))
  assert.equal(flaky.status, 'flaky')
  assert.equal(flaky.attempts, 2)
  const aborted = await runScenario(sc('ab', async () => {}), opts({ aborted: () => true }))
  assert.equal(aborted.status, 'skip')
})

test('runner: fail screenshots kept only with --shots-on-fail, temp deleted', async () => {
  let outDir
  const o = opts({ shotsOnFail: true })
  const r = await runScenario(sc('shot', async ({ app, expect }) => { outDir = app.outDir; expect(0).toBe(1) }), o)
  assert.equal(r.status, 'fail')
  assert.equal(existsSync(outDir), false)
  assert.ok(existsSync(join(o.reportDir, 'shots', 'shot', 'fail-shot.png')))
  const o2 = opts()
  await runScenario(sc('noshot', async ({ expect }) => expect(0).toBe(1)), o2)
  assert.equal(existsSync(join(o2.reportDir, 'shots')), false)
})

test('cli: sample group on stub, report columns, exit codes, list-skipped', async () => {
  const lines = []
  const rep = mkdtempSync(join(tmpdir(), 'e2e-cli-'))
  const code = await main(['--stub', '--group', 'sample', '--report', rep], { out: (s) => lines.push(s) })
  assert.equal(code, 0)
  const report = JSON.parse(readFileSync(join(rep, 'report.json'), 'utf8'))
  assert.equal(report.summary.pass, 2)
  assert.equal(report.summary.skip, 1)
  for (const k of ['id', 'group', 'gate', 'status', 'ms', 'budgetMs', 'attempts']) assert.ok(k in report.results[0])
  const l2 = []
  assert.equal(await main(['--list-skipped', '--platform', 'win', '--report', rep], { out: (s) => l2.push(s) }), 0)
  assert.match(l2.join('\n'), /sample-menu/)
  assert.equal(await main(['--group', 'sample'], { out: () => {} }), 1)
  assert.equal(await main(['--stub', '--group', 'nope'], { out: () => {} }), 1)
  assert.equal(await main(['--stub', '--group', 'sample', '--os-input'], { out: () => {} }), 1)
  assert.equal(await main(['--stub', '--group', 'sample', '--exclusive', '--report', rep], { out: () => {}, idle: { ok: () => false, describe: () => 'busy' } }), 1)
  assert.equal(await main(['--stub', '--group', 'sample', '--exclusive', '--report', rep], { out: () => {}, idle: { ok: () => true, describe: () => '' } }), 0)
})

test('runner: serial scenarios run alone after the parallel ones', async () => {
  let running = 0
  const order = []
  const body = (id) => async () => {
    running += 1
    order.push([id, running])
    await new Promise((r) => setTimeout(r, 30))
    running -= 1
  }
  await runAll([sc('alone', body('alone'), { serial: true }), sc('a', body('a')), sc('b', body('b'))], opts({ jobs: 2 }))
  assert.deepEqual(order.map(([id]) => id), ['a', 'b', 'alone'])
  assert.equal(order[2][1], 1)
})
