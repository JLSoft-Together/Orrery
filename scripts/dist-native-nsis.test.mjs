import assert from 'node:assert/strict'
import { spawn, spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { after, before, test } from 'node:test'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const NSIS = path.join(ROOT, 'apps', 'win', 'nsis')
const WAIT_MS = 3000

export function findMakensis(env = process.env) {
  const local = env.LOCALAPPDATA ?? ''
  const list = [env.ORRERY_MAKENSIS, path.join(local, '.cargo-packager', 'NSIS', 'makensis.exe'), path.join(local, 'tauri', 'NSIS', 'makensis.exe')]
  return list.find((p) => p && existsSync(p)) ?? null
}

const makensis = process.platform === 'win32' ? findMakensis() : null
const skip = makensis ? false : 'needs Windows and makensis (ORRERY_MAKENSIS, cargo-packager or tauri NSIS)'
const keyRoot = `Software\\OrreryHooksTest-${process.pid}`
const kids = []
let tmp = ''
let bin = ''

function compile(file, out, defines = {}) {
  const args = ['-V1', `-DOUT=${out}`, ...Object.entries(defines).map(([k, v]) => `-D${k}=${v}`), path.join(NSIS, 'test', file)]
  const r = spawnSync(makensis, args, { encoding: 'utf8' })
  assert.equal(r.status, 0, `${file}: ${r.stdout}${r.stderr}`)
}

function regEscape(s) {
  return s.replace(/\\/g, '\\\\').replace(/"/g, '\\"')
}

function setKeys(entries) {
  spawnSync('reg', ['delete', `HKCU\\${keyRoot}`, '/f'], { encoding: 'utf8' })
  const lines = ['Windows Registry Editor Version 5.00', '']
  for (const [name, values] of Object.entries(entries)) {
    lines.push(`[HKEY_CURRENT_USER\\${keyRoot}\\Uninstall\\${name}]`)
    for (const [k, v] of Object.entries(values)) lines.push(`"${k}"="${regEscape(v)}"`)
    lines.push('')
  }
  const file = path.join(tmp, 'keys.reg')
  writeFileSync(file, `\ufeff${lines.join('\r\n')}`, 'utf16le')
  const r = spawnSync('reg', ['import', file], { encoding: 'utf8' })
  assert.equal(r.status, 0, r.stderr)
}

function harness(kase, extra = '') {
  const out = path.join(tmp, `out-${kase}.txt`)
  rmSync(out, { force: true })
  const t0 = Date.now()
  const r = spawnSync(path.join(bin, 'harness.exe'), [`--case=${kase} --out="${out}"${extra}`], { windowsVerbatimArguments: true, encoding: 'utf8', timeout: 60000 })
  const ms = Date.now() - t0
  const text = existsSync(out) ? readFileSync(out, 'utf8') : ''
  const kv = Object.fromEntries(text.split(/\r?\n/).filter(Boolean).map((l) => [l.slice(0, l.indexOf('=')), l.slice(l.indexOf('=') + 1)]))
  return { status: r.status, text, kv, ms }
}

function tauriDir(name) {
  const dir = path.join(tmp, 'Local App', name)
  rmSync(dir, { recursive: true, force: true })
  mkdirSync(dir, { recursive: true })
  copyFileSync(path.join(bin, 'fake-uninstall.exe'), path.join(dir, 'uninstall.exe'))
  writeFileSync(path.join(dir, 'Orrery.exe'), 'x')
  return dir
}

function tauriKey(dir, version = '4.1.0') {
  return { DisplayName: 'Orrery', DisplayVersion: version, UninstallString: `"${dir}\\uninstall.exe"`, InstallLocation: `"${dir}"`, Publisher: 'Orrery' }
}

function startSleeper(dir, name) {
  mkdirSync(dir, { recursive: true })
  const exe = path.join(dir, name)
  copyFileSync(path.join(bin, 'sleeper.exe'), exe)
  const p = spawn(exe, [], { detached: true, stdio: 'ignore' })
  p.unref()
  kids.push(p.pid)
  return p.pid
}

function alive(pid) {
  try {
    process.kill(pid, 0)
    return true
  } catch {
    return false
  }
}

before(() => {
  if (skip) return
  tmp = mkdtempSync(path.join(os.tmpdir(), 'orrery-nsis-'))
  bin = path.join(tmp, 'bin')
  mkdirSync(bin)
  compile('harness.nsi', path.join(bin, 'harness.exe'), { HOOKS: path.join(NSIS, 'hooks.nsh'), ORRERY_UNINSTALL_ROOT: `${keyRoot}\\Uninstall`, ORRERY_LEGACY_WAIT_MS: WAIT_MS })
  compile('fake-uninstall.nsi', path.join(bin, 'fake-uninstall.exe'))
  compile('sleeper.nsi', path.join(bin, 'sleeper.exe'))
})

after(() => {
  for (const pid of kids) {
    try {
      process.kill(pid)
    } catch {}
  }
  if (!tmp) return
  spawnSync('reg', ['delete', `HKCU\\${keyRoot}`, '/f'], { encoding: 'utf8' })
  setTimeout(() => rmSync(tmp, { recursive: true, force: true }), 500).unref()
})

test('OrreryMajor and OrreryUnquote', { skip }, () => {
  const { text } = harness('units')
  const want = [
    'major[4.1.0]=4', 'major[5.0.0]=5', 'major[10.2.3]=10', 'major[4]=4', 'major[abc]=', 'major[]=', 'major[4a.1]=', 'major[04.1]=',
    'unquote[C:\\a b\\uninstall.exe]', 'unquote[C:\\a b\\uninstall.exe]', 'unquote[C:\\a b]', 'unquote[C:\\a b]', 'unquote[C:\\plain\\uninstall.exe]',
  ]
  assert.deepEqual(text.split(/\r?\n/).filter(Boolean), want)
})

test('detects Tauri 4.x only from a matching uninstall key', { skip }, () => {
  const dir = tauriDir('Orrery')
  setKeys({})
  assert.equal(harness('detect').kv.dir, '')
  setKeys({ Orrery: tauriKey(dir) })
  assert.deepEqual(harness('detect').kv, { key: 'Orrery', dir, uninst: `${dir}\\uninstall.exe`, version: '4.1.0' })
  setKeys({ Orrery: tauriKey(dir, '5.0.0') })
  assert.equal(harness('detect').kv.dir, '', 'native 5.x is not legacy')
  setKeys({ Orrery: tauriKey(dir, 'garbage') })
  assert.equal(harness('detect').kv.dir, '', 'unreadable version')
  setKeys({ Orrery: { ...tauriKey(dir), UninstallString: `"${tmp}\\elsewhere\\uninstall.exe"` } })
  assert.equal(harness('detect').kv.dir, '', 'uninstaller outside the install dir')
  const gone = tauriDir('Gone')
  rmSync(path.join(gone, 'uninstall.exe'))
  setKeys({ Orrery: tauriKey(gone) })
  assert.equal(harness('detect').kv.dir, '', 'uninstaller file missing')
  setKeys({ 'dev.ccm.monitor': tauriKey(dir, '4.0.9') })
  assert.deepEqual(harness('detect').kv, { key: 'dev.ccm.monitor', dir, uninst: `${dir}\\uninstall.exe`, version: '4.0.9' })
})

test('runs the Tauri uninstaller silently with /UPDATE in place and waits for it', { skip }, () => {
  const dir = tauriDir('Orrery')
  setKeys({ Orrery: tauriKey(dir) })
  const r = harness('remove')
  assert.deepEqual([r.kv.result, r.kv.exit], ['removed', '0'])
  const args = readFileSync(path.join(dir, 'uninstall-args.txt'), 'utf8')
  assert.match(args, new RegExp(`/S /UPDATE _\\?=${dir.replace(/[\\.()]/g, (m) => `\\${m}`)}$`))
  assert.equal(existsSync(path.join(dir, 'Orrery.exe')), false)
  assert.equal(existsSync(path.join(dir, 'uninstall.exe')), false)
})

function staleWeb(dir) {
  mkdirSync(path.join(dir, 'web', 'assets', 'deep'), { recursive: true })
  writeFileSync(path.join(dir, 'web', 'assets', 'old-chunk-AbC1.js'), 'x')
  writeFileSync(path.join(dir, 'web', 'assets', 'deep', 'x.woff2'), 'x')
  for (const keep of ['apk', 'layout-daemon']) {
    mkdirSync(path.join(dir, keep), { recursive: true })
    writeFileSync(path.join(dir, keep, 'keep.txt'), 'x')
  }
}

test('after the Tauri uninstaller, stale web\\ chunks it did not know are removed from the install dir', { skip }, () => {
  const dir = tauriDir('Orrery')
  staleWeb(dir)
  setKeys({ Orrery: tauriKey(dir) })
  const r = harness('remove', ` --instdir="${dir}\\"`)
  assert.equal(r.kv.result, 'removed')
  assert.equal(existsSync(path.join(dir, 'web')), false)
  assert.equal(existsSync(path.join(dir, 'apk', 'keep.txt')), true)
  assert.equal(existsSync(path.join(dir, 'layout-daemon', 'keep.txt')), true)
})

test('web\\ is kept when the install dir is not the Tauri dir, or web\\ is a junction', { skip }, () => {
  const dir = tauriDir('Orrery')
  staleWeb(dir)
  setKeys({ Orrery: tauriKey(dir) })
  assert.equal(harness('remove', ` --instdir="${tmp}\\Other"`).kv.result, 'removed')
  assert.equal(existsSync(path.join(dir, 'web', 'assets', 'old-chunk-AbC1.js')), true)
  const dir2 = tauriDir('Orrery')
  const outside = path.join(tmp, 'outside-web')
  mkdirSync(outside, { recursive: true })
  writeFileSync(path.join(outside, 'user.txt'), 'x')
  symlinkSync(outside, path.join(dir2, 'web'), 'junction')
  setKeys({ Orrery: tauriKey(dir2) })
  assert.equal(harness('remove', ` --instdir="${dir2}"`).kv.result, 'removed')
  assert.equal(existsSync(path.join(outside, 'user.txt')), true)
})

test('a failing Tauri uninstaller is reported, nothing is deleted', { skip }, () => {
  const dir = tauriDir('Orrery')
  staleWeb(dir)
  writeFileSync(path.join(dir, 'fail.flag'), '')
  setKeys({ Orrery: tauriKey(dir) })
  const r = harness('remove', ` --instdir="${dir}"`)
  assert.deepEqual([r.kv.result, r.kv.exit], ['failed 2', '2'])
  assert.equal(existsSync(path.join(dir, 'uninstall.exe')), true)
  assert.equal(existsSync(path.join(dir, 'web', 'assets', 'old-chunk-AbC1.js')), true)
})

test('a hung Tauri uninstaller is stopped at the deadline', { skip }, () => {
  const dir = tauriDir('Orrery')
  writeFileSync(path.join(dir, 'slow.flag'), '')
  setKeys({ Orrery: tauriKey(dir) })
  const r = harness('remove')
  assert.deepEqual([r.kv.result, r.kv.exit], ['failed timeout', 'timeout'])
  assert.ok(r.ms >= WAIT_MS && r.ms < 8000, `${r.ms} ms`)
  assert.equal(existsSync(path.join(dir, 'Orrery.exe')), true, 'the stopped uninstaller did not get to delete files')
})

test('closes only the app processes running from the install dir', { skip }, () => {
  const dir = path.join(tmp, 'Local App', 'Orrery')
  const inside = [startSleeper(dir, 'orreryg2t.exe'), startSleeper(dir, 'orreryg2t-core.exe')]
  const outside = [startSleeper(path.join(tmp, 'Local App', 'Orrery Preview'), 'orreryg2t.exe'), startSleeper(`${dir}2`, 'orreryg2t.exe'), startSleeper(dir, 'other.exe')]
  assert.equal(harness('procs', ` --dir="${dir}" --kill=0`).kv.count, '2')
  assert.equal(harness('procs', ` --dir="${dir}\\" --kill=0`).kv.count, '2')
  const r = harness('close', ` --dir="${dir}"`)
  assert.equal(r.kv.count, '0')
  assert.deepEqual(inside.map(alive), [false, false])
  assert.deepEqual(outside.map(alive), [true, true, true])
  assert.equal(harness('procs', ' --dir="" --kill=1').kv.count, 'error')
  assert.equal(harness('procs', ' --dir="C:" --kill=1').kv.count, 'error')
})
