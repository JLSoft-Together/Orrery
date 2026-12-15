import { spawnSync } from 'node:child_process'
import { chmodSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { kitEmbed, readKitPin } from './lib/daemon-kit.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const SHELL = path.join(ROOT, 'apps', 'shell')
const CORE = path.join(ROOT, 'apps', 'core')
const OUT = path.join(SHELL, 'release')
const TAURI_CLI = '@tauri-apps/cli@2.12.4'
const SETUP_MAX_MB = 70
const MOBILE = path.join(ROOT, 'apps', 'mobile')
const ANDROID = path.join(ROOT, 'apps', 'android')
const APK_DIR = path.join(SHELL, 'resources', 'apk')

export const TARGETS = {
  win: [{ arch: 'x64', triple: 'x86_64-pc-windows-msvc', bundle: 'nsis' }],
  mac: [
    { arch: 'arm64', triple: 'aarch64-apple-darwin', bundle: 'dmg' },
    { arch: 'x64', triple: 'x86_64-apple-darwin', bundle: 'dmg' },
  ],
}

export function artifactName(version, step) {
  return step.bundle === 'nsis' ? `Orrery-Setup-${version}.exe` : `Orrery-${version}-${step.arch}.dmg`
}

export function sidecarName(name, triple) {
  return `${name}-${triple}${triple.includes('windows') ? '.exe' : ''}`
}

export function pickOs(argv, platform) {
  if (argv.includes('--win')) return 'win'
  if (argv.includes('--mac')) return 'mac'
  return platform === 'win32' ? 'win' : platform === 'darwin' ? 'mac' : null
}

export function jobs(env, cpus) {
  const asked = Number(env.JIN_MAX_THREADS)
  const cap = Number.isInteger(asked) && asked > 0 ? asked : 6
  return String(Math.max(1, Math.min(cap, 6, cpus)))
}

function run(cmd, args, opts = {}) {
  console.log(`dist-tauri: ${cmd} ${args.join(' ')}`)
  const r = spawnSync(cmd, args, { stdio: 'inherit', shell: process.platform === 'win32', ...opts })
  if (r.status !== 0) {
    console.error(`dist-tauri: ${cmd} failed (${r.status ?? r.signal})`)
    process.exit(1)
  }
}

export function daemonKit(pin = readKitPin()) {
  const kit = kitEmbed(pin)
  if (!kit) {
    console.error('dist-tauri: apps/layout-daemon/kit.json is not pinned yet (placeholder sha256); run "node scripts/kit-release.mjs" once and publish the kit first')
    process.exit(1)
  }
  return kit
}

export function pubspecVersionName(text) {
  const m = /^version:\s*([0-9]+(?:\.[0-9]+)*)/m.exec(text)
  return m ? m[1] : null
}

export function phoneVersionCode(version) {
  const m = /^(\d+)\.(\d+)\.(\d+)$/.exec(String(version).trim())
  if (!m) return null
  const [maj, min, pat] = m.slice(1).map(Number)
  if (min > 99 || pat > 99) return null
  return maj * 10000 + min * 100 + pat
}

export function syncPubspecVersion(text, version) {
  const code = phoneVersionCode(version)
  if (code === null) return null
  const line = `version: ${version}+${code}`
  if (!/^version:.*$/m.test(text)) return null
  return text.replace(/^version:.*$/m, line)
}

export function phoneBackend(argv, env) {
  if (argv.includes('--flutter')) return 'flutter'
  if (argv.includes('--compose')) return 'compose'
  const v = String(env.ORRERY_PHONE_BUILD || '').trim().toLowerCase()
  if (v === 'compose' || v === 'flutter') return v
  return 'flutter'
}

export function androidVersionProperties(version) {
  const code = phoneVersionCode(version)
  return code === null ? null : `versionName=${version}\nversionCode=${code}\n`
}

export function propertiesVersionName(text) {
  const m = /^versionName=([0-9]+(?:\.[0-9]+)*)\s*$/m.exec(text)
  return m ? m[1] : null
}

export function gradleReleaseArgs(j) {
  return [':app:assembleRelease', '--console=plain', '-Porrery.abis=arm64-v8a', `-Dorg.gradle.workers.max=${j}`]
}

export function phoneLayout(backend) {
  if (backend === 'compose') {
    return {
      versionFile: path.join(ANDROID, 'version.properties'),
      certFile: path.join(ANDROID, 'cert.sha256'),
      apk: path.join(ANDROID, 'app', 'build', 'outputs', 'apk', 'release', 'app-release.apk'),
      outDir: path.join(ANDROID, 'app', 'build', 'release-apk'),
    }
  }
  return {
    versionFile: path.join(MOBILE, 'pubspec.yaml'),
    certFile: path.join(MOBILE, 'android', 'cert.sha256'),
    apk: path.join(MOBILE, 'build', 'app', 'outputs', 'flutter-apk', 'app-release.apk'),
    outDir: path.join(MOBILE, 'build', 'release-apk'),
  }
}

export function normCert(text) {
  return String(text).replace(/[^0-9a-fA-F]/g, '').toLowerCase()
}

export function parseSignerCerts(output) {
  return [...String(output).matchAll(/certificate SHA-256 digest:\s*([0-9a-fA-F:]+)/g)].map((m) => normCert(m[1]))
}

export function certMatches(output, expected) {
  const want = normCert(expected)
  const got = parseSignerCerts(output)
  return want.length === 64 && got.length > 0 && got.every((c) => c === want)
}

function findApksigner(env = process.env) {
  const roots = [env.ANDROID_HOME, env.ANDROID_SDK_ROOT].filter(Boolean)
  const name = process.platform === 'win32' ? 'apksigner.bat' : 'apksigner'
  const hits = []
  for (const root of roots) {
    const tools = path.join(root, 'build-tools')
    if (!existsSync(tools)) continue
    for (const v of readdirSync(tools)) {
      const exe = path.join(tools, v, name)
      if (existsSync(exe)) hits.push({ v, exe })
    }
  }
  hits.sort((a, b) => a.v.localeCompare(b.v, undefined, { numeric: true }))
  return hits.length ? hits[hits.length - 1].exe : null
}

function fail(message) {
  console.error(`dist-tauri: ${message}`)
  process.exit(1)
}

export function desktopVersion() {
  return JSON.parse(readFileSync(path.join(SHELL, 'package.json'), 'utf8')).version
}

export function buildRemoteApk(j, version, backend = 'flutter') {
  const layout = phoneLayout(backend)
  if (backend === 'compose') {
    const text = androidVersionProperties(version)
    if (text === null) fail(`cannot set Orrery Remote version to ${version} in apps/android/version.properties`)
    const current = existsSync(layout.versionFile) ? readFileSync(layout.versionFile, 'utf8') : ''
    if (current !== text) {
      writeFileSync(layout.versionFile, text)
      console.log(`dist-tauri: Orrery Remote version set to ${version}`)
    }
    const gradlew = process.platform === 'win32' ? 'gradlew.bat' : './gradlew'
    run(gradlew, gradleReleaseArgs(j), { cwd: ANDROID })
    verifyApk(layout.apk, backend)
    return layout.apk
  }
  const current = readFileSync(layout.versionFile, 'utf8')
  const synced = syncPubspecVersion(current, version)
  if (synced === null) fail(`cannot set Orrery Remote version to ${version} in apps/mobile/pubspec.yaml`)
  if (synced !== current) {
    writeFileSync(layout.versionFile, synced)
    console.log(`dist-tauri: Orrery Remote version set to ${version}`)
  }
  run('flutter', ['build', 'apk', '--release', '--target-platform', 'android-arm64'], { cwd: MOBILE, env: { ...process.env, GRADLE_OPTS: `${process.env.GRADLE_OPTS ?? ''} -Dorg.gradle.workers.max=${j}`.trim() } })
  verifyApk(layout.apk, backend)
  return layout.apk
}

export function verifyApk(source, backend = 'flutter') {
  if (!existsSync(source) || statSync(source).size === 0) fail(`APK not found: ${source}`)
  const signer = findApksigner()
  if (!signer) fail('apksigner not found: set ANDROID_HOME or ANDROID_SDK_ROOT with build-tools installed')
  const certFile = phoneLayout(backend).certFile
  if (!existsSync(certFile)) fail(`missing ${path.relative(ROOT, certFile)}`)
  const r = spawnSync(process.platform === 'win32' ? `"${signer}"` : signer, ['verify', '--print-certs', process.platform === 'win32' ? `"${source}"` : source], { encoding: 'utf8', shell: process.platform === 'win32' })
  if (r.status !== 0) fail(`apksigner verify failed for ${source}`)
  if (!certMatches(r.stdout, readFileSync(certFile, 'utf8'))) fail(`APK signing certificate does not match ${path.relative(ROOT, certFile).split(path.sep).join('/')}`)
}

export function stageApk(j, desktopVersion, backend = 'flutter') {
  const layout = phoneLayout(backend)
  const fromEnv = process.env.ORRERY_APK
  const source = fromEnv ? path.resolve(fromEnv) : buildRemoteApk(j, desktopVersion, backend)
  if (fromEnv) verifyApk(source, backend)
  const text = readFileSync(layout.versionFile, 'utf8')
  const version = backend === 'compose' ? propertiesVersionName(text) : pubspecVersionName(text)
  if (!version) fail(`cannot read versionName from ${path.relative(ROOT, layout.versionFile).split(path.sep).join('/')}`)
  if (!fromEnv && version !== desktopVersion) fail(`Orrery Remote ${version} does not match desktop ${desktopVersion}`)
  if (fromEnv && version !== desktopVersion) console.warn(`dist-tauri: ORRERY_APK is used as is; ${path.basename(layout.versionFile)} says ${version}, desktop is ${desktopVersion}`)
  mkdirSync(APK_DIR, { recursive: true })
  copyFileSync(source, path.join(APK_DIR, 'orrery-remote.apk'))
  writeFileSync(path.join(APK_DIR, 'version.txt'), `${version}
`)
  console.log(`dist-tauri: staged orrery-remote.apk ${version} (${backend})`)
}

function stageSidecars(triple) {
  const dir = path.join(SHELL, 'binaries')
  mkdirSync(dir, { recursive: true })
  const ext = triple.includes('windows') ? '.exe' : ''
  for (const name of ['orrery-core', 'orrery-bridge']) {
    const from = path.join(CORE, 'target', triple, 'release', `${name}${ext}`)
    const to = path.join(dir, sidecarName(name, triple))
    copyFileSync(from, to)
    chmodSync(to, 0o755)
  }
}

export function macIdentity(env) {
  const v = String(env.ORRERY_MAC_SIGN_IDENTITY || env.APPLE_SIGNING_IDENTITY || '').trim()
  return v || '-'
}

function printDesignatedRequirement(triple) {
  const dir = path.join(SHELL, 'target', triple, 'release', 'bundle', 'macos')
  const app = existsSync(dir) ? readdirSync(dir).find((f) => f.endsWith('.app')) : undefined
  if (!app) {
    console.warn(`dist-tauri: no .app under ${path.relative(ROOT, dir)}, skip designated requirement`)
    return
  }
  const r = spawnSync('codesign', ['-dr', '-', path.join(dir, app)], { encoding: 'utf8' })
  const line = `${r.stdout || ''}${r.stderr || ''}`.split('\n').find((l) => l.includes('designated =>'))
  console.log(`dist-tauri: ${triple} ${line ? line.trim() : 'designated requirement unavailable'}`)
}

function findBundle(triple, bundle) {
  const dir = path.join(SHELL, 'target', triple, 'release', 'bundle', bundle)
  const ext = bundle === 'nsis' ? '.exe' : '.dmg'
  const hit = existsSync(dir) ? readdirSync(dir).find((f) => f.endsWith(ext)) : undefined
  return hit ? path.join(dir, hit) : null
}

function main() {
  const which = pickOs(process.argv.slice(2), process.platform)
  if (!which) {
    console.error(`dist-tauri: unsupported platform "${process.platform}" (Windows or macOS only)`)
    process.exit(1)
  }
  const version = desktopVersion()
  const j = jobs(process.env, os.cpus().length)
  run('npm', ['run', 'build', '-w', '@ccm/web'], { cwd: ROOT })
  run('node', [path.join(ROOT, 'scripts', 'gen-desk-shim.mjs')])
  daemonKit()
  stageApk(j, version, phoneBackend(process.argv.slice(2), process.env))
  rmSync(OUT, { recursive: true, force: true })
  mkdirSync(OUT, { recursive: true })
  for (const step of TARGETS[which]) {
    run('rustup', ['target', 'add', step.triple])
    run('cargo', ['build', '--release', '--locked', '-p', 'core-bin', '-p', 'core-bridge', '-j', j, '--target', step.triple], { cwd: CORE })
    stageSidecars(step.triple)
    const env = { ...process.env, CARGO_BUILD_JOBS: j }
    if (which === 'mac') {
      env.APPLE_SIGNING_IDENTITY = macIdentity(process.env)
      console.log(`dist-tauri: mac signing identity "${env.APPLE_SIGNING_IDENTITY}"`)
    }
    run('npx', ['--yes', TAURI_CLI, 'build', '--config', 'tauri.release.json', '--target', step.triple, '--bundles', step.bundle, '--ci'], { cwd: SHELL, env })
    if (which === 'mac') printDesignatedRequirement(step.triple)
    const built = findBundle(step.triple, step.bundle)
    if (!built) {
      console.error(`dist-tauri: no ${step.bundle} bundle for ${step.triple}`)
      process.exit(1)
    }
    const to = path.join(OUT, artifactName(version, step))
    copyFileSync(built, to)
    const mb = statSync(to).size / 1024 / 1024
    console.log(`dist-tauri: ${path.relative(ROOT, to)} ${mb.toFixed(1)} MB`)
    if (step.bundle === 'nsis' && mb > SETUP_MAX_MB) console.warn(`dist-tauri: WARNING Setup is ${mb.toFixed(1)} MB, over ${SETUP_MAX_MB} MB`)
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main()
