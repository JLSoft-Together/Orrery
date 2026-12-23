import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const CORE = path.join(ROOT, 'apps', 'core')
const MAC = path.join(ROOT, 'apps', 'mac')
const CRATE = 'ffi-swift'
const LIB = 'libffi_swift.a'
const SWIFT_NAME = 'OrreryCore.swift'
const FFI_MODULE = 'OrreryCoreFFI'
const XCF = 'OrreryCore.xcframework'

export const ARCHS = { arm64: 'aarch64-apple-darwin', x86_64: 'x86_64-apple-darwin' }

export function parseArgs(argv, env = process.env) {
  const value = (flag) => {
    const i = argv.indexOf(flag)
    return i >= 0 && i + 1 < argv.length ? argv[i + 1] : null
  }
  const release = argv.includes('--release') || /^(Release|QA)$/.test(env.CONFIGURATION || '')
  const universal = argv.includes('--universal')
  const e2e = !argv.includes('--no-e2e') && (argv.includes('--e2e') || !release || env.CONFIGURATION === 'QA')
  const native = ARCHS[env.NATIVE_ARCH_ACTUAL] ? env.NATIVE_ARCH_ACTUAL : process.arch === 'arm64' ? 'arm64' : 'x86_64'
  const wanted = env.CONFIGURATION ? Object.keys(ARCHS).filter((a) => (env.ARCHS || '').split(/\s+/).includes(a)) : []
  const archs = universal ? Object.keys(ARCHS) : wanted.length ? wanted : [native]
  const frameworks = path.resolve(value('--frameworks') || path.join(MAC, 'Frameworks'))
  const swiftOut = path.resolve(value('--swift-out') || path.join(MAC, 'Sources', 'OrreryFFI'))
  return { release, e2e, archs, frameworks, swiftOut, copyBins: value('--copy-bins'), force: argv.includes('--force'), xcode: argv.includes('--xcode') }
}

export function jobs(env, cpus) {
  const asked = Number(env.JIN_MAX_THREADS)
  const cap = Number.isInteger(asked) && asked > 0 ? asked : 4
  return String(Math.max(1, Math.min(cap, cpus)))
}

function withToolPath(env) {
  const extra = [path.join(os.homedir(), '.cargo', 'bin'), '/opt/homebrew/bin', '/usr/local/bin']
  return { ...env, MACOSX_DEPLOYMENT_TARGET: env.MACOSX_DEPLOYMENT_TARGET || '15.0', PATH: [...extra, env.PATH || ''].join(path.delimiter) }
}

function run(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { stdio: 'inherit', ...opts })
  if (r.status !== 0) throw new Error(`mac-core: ${cmd} ${args.join(' ')} failed (${r.status ?? r.signal})`)
}

function read(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, ...opts })
  if (r.status !== 0) throw new Error(`mac-core: ${cmd} ${args.join(' ')} failed: ${r.stderr}`)
  return r.stdout
}

export function pathDeps(metadata, root) {
  const byId = new Map(metadata.packages.map((p) => [p.id, p]))
  const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]))
  const start = metadata.packages.find((p) => p.name === root)
  if (!start) return []
  const seen = new Set()
  const stack = [start.id]
  while (stack.length) {
    const id = stack.pop()
    if (seen.has(id)) continue
    const pkg = byId.get(id)
    if (!pkg || pkg.source) continue
    seen.add(id)
    for (const dep of nodes.get(id)?.deps || []) stack.push(dep.pkg)
  }
  return [...seen].map((id) => path.dirname(byId.get(id).manifest_path)).sort()
}

function sourceFiles(dir) {
  const out = []
  const walk = (d) => {
    for (const e of readdirSync(d, { withFileTypes: true })) {
      if (e.name === 'target' || e.name.startsWith('.')) continue
      const p = path.join(d, e.name)
      if (e.isDirectory()) walk(p)
      else if (/\.(rs|toml|json|js|html|css|txt|md|bin|h)$/.test(e.name)) out.push(p)
    }
  }
  walk(dir)
  return out.sort()
}

const BUILD_ENV = ['ORRERY_CHANNEL', 'ORRERY_UPDATER_PUBKEY_PREVIEW', 'ORRERY_UPDATER_PUBKEY_STABLE', 'ORRERY_UPDATER_PUBKEY']
const VERSION_FILE = path.join(CORE, 'version.json')

export function cacheKey({ files, lock, rustc, release, archs, e2e = false, env = process.env, version = VERSION_FILE }) {
  const h = createHash('sha256')
  for (const name of BUILD_ENV) h.update(`${name}=${env[name] || ''}\n`)
  h.update(readFileSync(version))
  h.update(`${process.env.MACOSX_DEPLOYMENT_TARGET || '15.0'}\n${rustc}\n${release ? 'release' : 'debug'}\n${archs.join(',')}\n${e2e ? 'e2e' : 'plain'}\n`)
  h.update(lock)
  for (const f of files) {
    const s = statSync(f, { throwIfNoEntry: false })
    h.update(`${f}\0${s ? `${s.size}:${s.mtimeMs}` : 'gone'}\n`)
  }
  return h.digest('hex')
}

function readStamp(file) {
  try {
    return JSON.parse(readFileSync(file, 'utf8'))
  } catch {
    return null
  }
}

function rustcVersion(env) {
  return read('rustc', ['-V'], { env }).trim()
}

function crateDirs(env) {
  const meta = JSON.parse(read('cargo', ['metadata', '--format-version', '1', '--offline', '--manifest-path', path.join(CORE, 'Cargo.toml')], { env }))
  return pathDeps(meta, CRATE)
}

function libPath(triple, release) {
  return path.join(CORE, 'target', triple, release ? 'release' : 'debug', LIB)
}

function generate(lib, outDir, env) {
  rmSync(outDir, { recursive: true, force: true })
  mkdirSync(outDir, { recursive: true })
  run('cargo', ['run', '--offline', '-q', '-p', CRATE, '--features', 'bindgen', '--bin', 'uniffi-bindgen', '--', 'generate', '--library', lib, '--language', 'swift', '--out-dir', outDir], { cwd: CORE, env })
  const swift = readdirSync(outDir).find((f) => f.endsWith('.swift'))
  if (!swift) throw new Error('mac-core: uniffi-bindgen made no .swift file')
  return path.join(outDir, swift)
}

function buildBins(dir, opts, env) {
  const profile = opts.release ? 'release' : 'debug'
  const outs = { 'orrery-core': [], 'orrery-bridge': [] }
  for (const arch of opts.archs) {
    const triple = ARCHS[arch]
    const args = ['build', '-p', 'core-bin', '-p', 'core-bridge', '--target', triple, '-j', jobs(env, os.cpus().length)]
    if (opts.release) args.push('--release')
    run('cargo', args, { cwd: CORE, env })
    for (const name of Object.keys(outs)) outs[name].push(path.join(CORE, 'target', triple, profile, name))
  }
  mkdirSync(dir, { recursive: true })
  for (const [name, list] of Object.entries(outs)) {
    const dest = path.join(dir, name)
    if (list.length > 1) run('lipo', ['-create', ...list, '-output', dest])
    else if (!sameFile(list[0], dest)) copyFileSync(list[0], dest)
    if (opts.archs.includes('x86_64')) run('codesign', ['--force', '--sign', '-', dest])
  }
}

export function sameFile(src, dest) {
  if (!existsSync(dest)) return false
  const a = statSync(src)
  const b = statSync(dest)
  return a.size === b.size && b.mtimeMs >= a.mtimeMs
}

export function build(opts, env = withToolPath(process.env)) {
  const t0 = Date.now()
  const stampFile = path.join(opts.frameworks, '.stamp')
  const lock = readFileSync(path.join(CORE, 'Cargo.lock'))
  const rustc = rustcVersion(env)
  const old = readStamp(stampFile)
  const xcf = path.join(opts.frameworks, XCF)
  const swiftFile = path.join(opts.swiftOut, SWIFT_NAME)
  if (!opts.force && old?.dirs && existsSync(xcf) && existsSync(swiftFile)) {
    const files = old.dirs.flatMap(sourceFiles)
    if (old.key === cacheKey({ files, lock, rustc, release: opts.release, archs: opts.archs, e2e: opts.e2e, env })) {
      console.log(`mac-core: up to date (${Date.now() - t0} ms)`)
      return { cached: true }
    }
  }
  const dirs = crateDirs(env)
  const files = dirs.flatMap(sourceFiles)
  const libs = []
  for (const arch of opts.archs) {
    const triple = ARCHS[arch]
    const args = ['build', '-p', CRATE, '--lib', '--target', triple, '-j', jobs(env, os.cpus().length)]
    if (opts.release) args.push('--release')
    if (opts.e2e) args.push('--features', 'e2e')
    run('cargo', args, { cwd: CORE, env })
    libs.push(libPath(triple, opts.release))
  }
  const work = path.join(CORE, 'target', 'mac-core')
  rmSync(work, { recursive: true, force: true })
  mkdirSync(work, { recursive: true })
  const lib = path.join(work, LIB)
  if (libs.length > 1) run('lipo', ['-create', ...libs, '-output', lib])
  else copyFileSync(libs[0], lib)
  const gen = generate(lib, path.join(work, 'gen'), env)
  const headers = path.join(work, 'headers')
  mkdirSync(headers, { recursive: true })
  copyFileSync(path.join(work, 'gen', `${FFI_MODULE}.h`), path.join(headers, `${FFI_MODULE}.h`))
  copyFileSync(path.join(work, 'gen', `${FFI_MODULE}.modulemap`), path.join(headers, 'module.modulemap'))
  copyFileSync(path.join(CORE, 'crates', CRATE, 'include', 'orrery_term.h'), path.join(headers, 'orrery_term.h'))
  const mapFile = path.join(headers, 'module.modulemap')
  writeFileSync(mapFile, readFileSync(mapFile, 'utf8').replace(/(header "[^"]+"\n)/, '$1    header "orrery_term.h"\n'))
  mkdirSync(opts.frameworks, { recursive: true })
  rmSync(stampFile, { force: true })
  rmSync(xcf, { recursive: true, force: true })
  run('xcodebuild', ['-create-xcframework', '-library', lib, '-headers', headers, '-output', xcf], { stdio: ['ignore', 'ignore', 'inherit'] })
  mkdirSync(opts.swiftOut, { recursive: true })
  copyFileSync(gen, swiftFile)
  writeFileSync(path.join(opts.frameworks, 'rust-inputs.xcfilelist'), `${[...files, VERSION_FILE].join('\n')}\n`)
  const key = cacheKey({ files, lock, rustc, release: opts.release, archs: opts.archs, e2e: opts.e2e, env })
  const tmp = `${stampFile}.tmp`
  writeFileSync(tmp, JSON.stringify({ key, dirs, archs: opts.archs, release: opts.release }))
  renameSync(tmp, stampFile)
  console.log(`mac-core: built ${XCF} (${opts.archs.join('+')}, ${opts.release ? 'release' : 'debug'}) in ${Date.now() - t0} ms`)
  return { cached: false }
}

function main() {
  if (process.platform !== 'darwin') {
    console.error('mac-core: macOS only')
    process.exit(1)
  }
  const opts = parseArgs(process.argv.slice(2))
  try {
    if (opts.copyBins) buildBins(path.resolve(opts.copyBins), opts, withToolPath(process.env))
    else build(opts)
  } catch (e) {
    console.error(e.message)
    process.exit(1)
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) main()
