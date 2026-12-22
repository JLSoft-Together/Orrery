#!/usr/bin/env node
import { execFileSync } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const src = path.join(root, 'apps', 'device-agent', 'src')
const work = path.join(root, 'apps', 'device-agent', 'build')
const classes = path.join(work, 'classes')
const dexOut = path.join(work, 'dex')
const assets = path.join(root, 'apps', 'core', 'crates', 'core-adb', 'assets')
const win = process.platform === 'win32'
const exe = win ? '.exe' : ''
const bat = win ? '.bat' : ''

function fail(msg) {
  console.error(`FAIL ${msg}`)
  process.exit(1)
}

function compareVersion(a, b) {
  const num = (s) => s.split(/[.-]/).map((x) => Number.parseInt(x, 10) || 0)
  const x = num(a)
  const y = num(b)
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const d = (x[i] || 0) - (y[i] || 0)
    if (d) return d
  }
  return 0
}

function highest(dir, version, has) {
  if (!fs.existsSync(dir)) return null
  const names = fs.readdirSync(dir).filter((n) => fs.existsSync(path.join(dir, n, has)))
  names.sort((a, b) => compareVersion(version(b), version(a)))
  return names.length ? path.join(dir, names[0]) : null
}

function sdkRoot() {
  return [
    process.env.ANDROID_HOME,
    process.env.ANDROID_SDK_ROOT,
    '/opt/homebrew/share/android-commandlinetools',
    path.join(os.homedir(), 'Library', 'Android', 'sdk'),
    process.env.LOCALAPPDATA && path.join(process.env.LOCALAPPDATA, 'Android', 'Sdk'),
  ]
    .filter(Boolean)
    .find((d) => fs.existsSync(path.join(d, 'platforms')) && fs.existsSync(path.join(d, 'build-tools')))
}

function javac() {
  const home = process.env.JAVA_HOME
  const full = home && path.join(home, 'bin', `javac${exe}`)
  return full && fs.existsSync(full) ? full : `javac${exe}`
}

function walk(dir, ext) {
  return fs
    .readdirSync(dir, { withFileTypes: true })
    .flatMap((e) => {
      const p = path.join(dir, e.name)
      if (e.isDirectory()) return walk(p, ext)
      return p.endsWith(ext) ? [p] : []
    })
    .sort()
}

function run(cmd, args) {
  try {
    execFileSync(cmd, args, { stdio: 'inherit', cwd: root, shell: win && cmd.endsWith('.bat'), timeout: 300_000 })
  } catch (e) {
    fail(`${path.basename(cmd)}: ${e.status ?? e.code}`)
  }
}

const sdk = sdkRoot()
if (!sdk) fail('Android SDK not found (ANDROID_HOME, ANDROID_SDK_ROOT, Homebrew, Library/Android/sdk)')
const platform = highest(path.join(sdk, 'platforms'), (n) => n.replace(/^android-/, ''), 'android.jar')
const tools = highest(path.join(sdk, 'build-tools'), (n) => n, `d8${bat}`)
if (!platform || !tools) fail(`missing platforms/android.jar or build-tools/d8 in ${sdk}`)
const androidJar = path.join(platform, 'android.jar')
console.log(`SDK ${path.basename(platform)}, build-tools ${path.basename(tools)}`)

fs.rmSync(work, { recursive: true, force: true })
fs.mkdirSync(classes, { recursive: true })
fs.mkdirSync(dexOut, { recursive: true })
run(javac(), ['--release', '11', '-encoding', 'UTF-8', '-Xlint:-options', '-cp', androidJar, '-d', classes, ...walk(src, '.java')])
run(path.join(tools, `d8${bat}`), ['--release', '--min-api', '26', '--lib', androidJar, '--output', dexOut, ...walk(classes, '.class')])

const dex = path.join(dexOut, 'classes.dex')
if (!fs.existsSync(dex)) fail('classes.dex missing')
const data = fs.readFileSync(dex)
const sha = crypto.createHash('sha256').update(data).digest('hex')
fs.mkdirSync(assets, { recursive: true })
fs.writeFileSync(path.join(assets, 'orrery-agent.dex'), data)
fs.writeFileSync(path.join(assets, 'orrery-agent.dex.sha256'), `${sha}\n`)
console.log(`orrery-agent.dex ${data.length} B sha256 ${sha}`)
