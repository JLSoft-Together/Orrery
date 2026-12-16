import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { check, defaultDataDir, extract, firstExe, judge, main, parseArgs, targets } from './external-paths-check.mjs'

const cap = () => { const l = []; return { l, log: (s) => l.push(s), err: (s) => l.push(s) } }
const DATA = '/Users/a/Library/Application Support/ccm'
const BRIDGE = `${DATA}/bin/orrery-bridge`

test('firstExe: lay file chay dau tien, co hoac khong co dau nhay', () => {
  assert.equal(firstExe('"/a b/orrery-bridge" hook-bridge'), '/a b/orrery-bridge')
  assert.equal(firstExe('/x/orrery-bridge statusline-bridge'), '/x/orrery-bridge')
  assert.equal(firstExe('"unterminated'), null)
  assert.equal(firstExe(''), null)
})

test('extract claude settings: chi lenh orrery-bridge o statusLine va hooks', () => {
  const j = JSON.stringify({ statusLine: { type: 'command', command: `"${BRIDGE}" statusline-bridge` }, hooks: { Stop: [{ hooks: [{ type: 'command', command: `"${BRIDGE}" hook-bridge` }, { type: 'command', command: 'echo other' }] }] } })
  assert.deepEqual(extract('claude-settings', j), [BRIDGE, BRIDGE])
})

test('extract mcp json: chi server orrery co command, url thi bo qua', () => {
  assert.deepEqual(extract('mcp-json', JSON.stringify({ mcpServers: { orrery: { type: 'http', url: 'x' }, other: { command: '/x/y' } } })), [])
  assert.deepEqual(extract('mcp-json', JSON.stringify({ mcpServers: { orrery: { command: '/x/o mcp' } } })), ['/x/o'])
})

test('extract codex toml: chi muc mcp_servers.orrery', () => {
  const t = '[mcp_servers.other]\ncommand = "/no"\n[mcp_servers.orrery]\ncommand = "/yes/orrery-bridge"\nargs = []\n[x]\ncommand = "/no2"\n'
  assert.deepEqual(extract('codex-toml', t), ['/yes/orrery-bridge'])
  assert.deepEqual(extract('codex-toml', 'model = "x"\n'), [])
})

test('extract plist va registry', () => {
  const plist = '<key>ProgramArguments</key>\n  <array><string>/A &amp; B/Orrery</string><string>--hidden</string></array>'
  assert.deepEqual(extract('plist', plist), ['/A & B/Orrery'])
  assert.deepEqual(extract('registry', '    Orrery    REG_SZ    "C:\\Orrery\\Orrery.exe" --hidden\r\n'), ['C:\\Orrery\\Orrery.exe'])
})

test('judge: thieu file, ngoai ccm/bin, hop le', () => {
  const t = { rule: 'data-bin', dataDir: DATA }
  assert.equal(judge(BRIDGE, t, 'darwin', () => false).reason, 'missing')
  assert.match(judge('/Applications/Orrery.app/Contents/MacOS/orrery-bridge', t, 'darwin', () => true).reason, /outside/)
  assert.equal(judge(BRIDGE, t, 'darwin', () => true).ok, true)
  assert.equal(judge('/anywhere/Orrery', { rule: 'exists', dataDir: DATA }, 'darwin', () => true).ok, true)
  assert.equal(judge('C:\\U\\AppData\\Local\\CCM\\bin\\orrery-bridge.exe', { rule: 'data-bin', dataDir: 'c:\\u\\appdata\\local\\ccm' }, 'win32', () => true).ok, true)
})

test('check: file vang thi bo qua, doi thu muc cai thi van trung ccm/bin', () => {
  const list = targets({ home: '/Users/a', dataDir: DATA, platform: 'darwin', env: {} })
  const files = { '/Users/a/.claude/settings.json': JSON.stringify({ statusLine: { command: `"${BRIDGE}" statusline-bridge` } }) }
  const rows = check(list, 'darwin', { read: (t) => files[t.file] ?? null, exists: () => true })
  const claude = rows.find((r) => r.id === 'claude-settings')
  assert.deepEqual(claude.paths.map((p) => p.ok), [true])
  assert.ok(rows.filter((r) => r.id !== 'claude-settings').every((r) => !r.present))
})

test('defaultDataDir: env, mac, win', () => {
  assert.equal(defaultDataDir({ CCM_DATA_DIR: '/d' }, 'darwin', '/h'), '/d')
  assert.equal(defaultDataDir({}, 'darwin', '/h'), '/h/Library/Application Support/ccm')
  assert.equal(defaultDataDir({ LOCALAPPDATA: 'C:\\L' }, 'win32', 'C:\\U'), 'C:\\L\\ccm')
})

test('--dry liet ke muc tieu, khong doc noi dung, thoat 0', () => {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'ext-'))
  try {
    const io = cap()
    assert.equal(main([`--home=${home}`, '--dry', '--os=mac'], io, {}), 0)
    assert.match(io.l[0], /dry/)
    assert.ok(io.l.some((s) => s.startsWith('launch-agent absent')))
    const w = cap()
    assert.equal(main([`--home=${home}`, '--dry', '--os=win', '--json'], w, { LOCALAPPDATA: 'C:\\L' }), 0)
    assert.ok(JSON.parse(w.l[0]).rows.some((r) => r.id === 'run-key'))
  } finally {
    fs.rmSync(home, { recursive: true, force: true })
  }
})

test('chay that tren thu muc tam: dung thi 0, tro ra ngoai thi 1', () => {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'ext-'))
  try {
    const data = path.join(home, 'ccm')
    fs.mkdirSync(path.join(data, 'bin'), { recursive: true })
    const exe = path.join(data, 'bin', 'orrery-bridge')
    fs.writeFileSync(exe, '')
    fs.mkdirSync(path.join(home, '.claude'))
    const f = path.join(home, '.claude', 'settings.json')
    fs.writeFileSync(f, JSON.stringify({ statusLine: { command: `"${exe}" statusline-bridge` } }))
    assert.equal(main([`--home=${home}`, `--data-dir=${data}`, '--os=mac'], cap(), {}), 0)
    fs.writeFileSync(f, JSON.stringify({ statusLine: { command: `"${path.join(home, 'gone', 'orrery-bridge')}" statusline-bridge` } }))
    const io = cap()
    assert.equal(main([`--home=${home}`, `--data-dir=${data}`, '--os=mac'], io, {}), 1)
    assert.ok(io.l.some((s) => s.includes('FAIL missing')))
  } finally {
    fs.rmSync(home, { recursive: true, force: true })
  }
})

test('--scan dung scanAbsExe cua WP-10.1 tren repo that', () => {
  const io = cap()
  assert.equal(main(['--scan'], io, {}), 0)
  assert.match(io.l[0], /ok/)
})

test('parseArgs: co co la bi tu choi', () => {
  assert.throws(() => parseArgs(['--x'], {}))
  assert.throws(() => parseArgs(['--os=linuxx'], {}))
})
