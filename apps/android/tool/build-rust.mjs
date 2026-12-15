import { spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readdirSync, rmSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..')
const CORE = path.join(REPO, 'apps/core')
const CRATE = 'ffi-remote'
const LIB = 'ffi_remote'
const MIN_API = 26
const ABIS = {
  'arm64-v8a': 'aarch64-linux-android',
  'x86_64': 'x86_64-linux-android',
  'armeabi-v7a': 'armv7-linux-androideabi',
}

export function parseArgs(argv) {
  const out = { abis: ['arm64-v8a', 'x86_64'], host: false, release: false, testkit: true, out: null, bindings: null }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a === '--abis') out.abis = argv[++i].split(',').map((s) => s.trim()).filter(Boolean)
    else if (a === '--host') out.host = true
    else if (a === '--release') out.release = true
    else if (a === '--no-testkit') out.testkit = false
    else if (a === '--out') out.out = argv[++i]
    else if (a === '--bindings') out.bindings = argv[++i]
  }
  for (const abi of out.abis) if (!ABIS[abi]) throw new Error(`unknown ABI ${abi}`)
  return out
}

function sdkRoot() {
  const env = process.env.ANDROID_HOME || process.env.ANDROID_SDK_ROOT
  if (env && existsSync(env)) return env
  const mac = path.join(os.homedir(), 'Library/Android/sdk')
  if (existsSync(mac)) return mac
  throw new Error('ANDROID_HOME is not set')
}

function ndkRoot() {
  if (process.env.ANDROID_NDK_HOME && existsSync(process.env.ANDROID_NDK_HOME)) return process.env.ANDROID_NDK_HOME
  const dir = path.join(sdkRoot(), 'ndk')
  const versions = existsSync(dir) ? readdirSync(dir).sort() : []
  if (!versions.length) throw new Error(`no NDK under ${dir}`)
  return path.join(dir, versions[versions.length - 1])
}

function hostTag() {
  if (process.platform === 'darwin') return 'darwin-x86_64'
  if (process.platform === 'win32') return 'windows-x86_64'
  return 'linux-x86_64'
}

function run(cmd, args, env = {}) {
  const r = spawnSync(cmd, args, { cwd: CORE, stdio: 'inherit', env: { ...process.env, ...env }, shell: process.platform === 'win32' })
  if (r.status !== 0) throw new Error(`${cmd} ${args.join(' ')} failed (${r.status})`)
}

function jobs() {
  return String(process.env.JIN_MAX_THREADS || Math.max(1, os.cpus().length - 1))
}

function features(opts, extra = []) {
  const list = [...(opts.testkit ? ['testkit'] : []), ...extra]
  return list.length ? ['--features', list.join(',')] : []
}

function buildAbi(opts, abi) {
  const triple = ABIS[abi]
  const bin = path.join(ndkRoot(), 'toolchains/llvm/prebuilt', hostTag(), 'bin')
  const clangTriple = triple === 'armv7-linux-androideabi' ? 'armv7a-linux-androideabi' : triple
  const ext = process.platform === 'win32' ? '.cmd' : ''
  const key = triple.toUpperCase().replace(/-/g, '_')
  const env = {
    [`CARGO_TARGET_${key}_LINKER`]: path.join(bin, `${clangTriple}${MIN_API}-clang${ext}`),
    [`AR_${triple.replace(/-/g, '_')}`]: path.join(bin, `llvm-ar${process.platform === 'win32' ? '.exe' : ''}`),
    [`CC_${triple.replace(/-/g, '_')}`]: path.join(bin, `${clangTriple}${MIN_API}-clang${ext}`),
  }
  run('cargo', ['build', '-p', CRATE, '--lib', '--target', triple, '-j', jobs(), ...(opts.release ? ['--release'] : []), ...features(opts)], env)
  const profile = opts.release ? 'release' : 'debug'
  const src = path.join(CORE, 'target', triple, profile, `lib${LIB}.so`)
  const dest = path.join(opts.out, 'jniLibs', abi)
  mkdirSync(dest, { recursive: true })
  copyFileSync(src, path.join(dest, `lib${LIB}.so`))
}

function hostLibName() {
  if (process.platform === 'darwin') return `lib${LIB}.dylib`
  if (process.platform === 'win32') return `${LIB}.dll`
  return `lib${LIB}.so`
}

function buildHost(opts) {
  run('cargo', ['build', '-p', CRATE, '--lib', '-j', jobs(), ...features(opts)])
  const src = path.join(CORE, 'target/debug', hostLibName())
  const dest = path.join(opts.out, 'host')
  mkdirSync(dest, { recursive: true })
  copyFileSync(src, path.join(dest, hostLibName()))
  return path.join(dest, hostLibName())
}

function bindings(opts, library) {
  rmSync(opts.bindings, { recursive: true, force: true })
  mkdirSync(opts.bindings, { recursive: true })
  run('cargo', ['run', '-q', '-p', CRATE, '-j', jobs(), ...features(opts, ['bindgen']), '--bin', 'uniffi-bindgen', '--', 'generate', '--library', library, '--language', 'kotlin', '--out-dir', opts.bindings, '--no-format'])
}

function main() {
  const opts = parseArgs(process.argv.slice(2))
  if (!opts.out) opts.out = path.join(REPO, 'apps/android/app/build/rust')
  if (!opts.bindings) opts.bindings = path.join(REPO, 'apps/android/app/build/generated/uniffi/kotlin')
  const started = Date.now()
  for (const abi of opts.abis) buildAbi(opts, abi)
  const host = buildHost(opts)
  bindings(opts, host)
  console.log(`ffi-remote ok: ${opts.abis.join(',')} + host in ${((Date.now() - started) / 1000).toFixed(1)}s`)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main()
  } catch (e) {
    console.error(String(e.message || e))
    process.exit(1)
  }
}
