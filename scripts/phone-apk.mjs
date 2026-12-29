import { spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { kitEmbed, readKitPin } from './lib/daemon-kit.mjs'
import { NATIVE_BASE } from './version.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const MOBILE = path.join(ROOT, 'apps', 'mobile')
const ANDROID = path.join(ROOT, 'apps', 'android')
export const APK_DIR = path.join(ROOT, 'resources', 'apk')

export function jobs(env, cpus) {
  const asked = Number(env.JIN_MAX_THREADS)
  const cap = Number.isInteger(asked) && asked > 0 ? asked : 6
  return String(Math.max(1, Math.min(cap, 6, cpus)))
}

function run(cmd, args, opts = {}) {
  console.log(`phone-apk: ${cmd} ${args.join(' ')}`)
  const r = spawnSync(cmd, args, { stdio: 'inherit', shell: process.platform === 'win32', ...opts })
  if (r.status !== 0) {
    console.error(`phone-apk: ${cmd} failed (${r.status ?? r.signal})`)
    process.exit(1)
  }
}

export function daemonKit(pin = readKitPin()) {
  const kit = kitEmbed(pin)
  if (!kit) {
    console.error('phone-apk: apps/layout-daemon/kit.json is not pinned yet (placeholder sha256); run "node scripts/kit-release.mjs" once and publish the kit first')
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

export function badgingVersionName(output) {
  const m = /^package:.*\bversionName='([^']+)'/m.exec(String(output))
  return m ? m[1] : null
}

export function expectedApkVersion(desktop, backend, prebuilt) {
  if (!prebuilt || backend !== 'compose') return desktop
  return propertiesVersionName(readFileSync(phoneLayout(backend).versionFile, 'utf8'))
}

export function stagedApkProblem(version, expected) {
  if (!version) return 'cannot read versionName from the APK'
  return version === expected ? null : `the APK is Orrery Remote ${version}, expected ${expected}`
}

function findBuildTool(name, env = process.env) {
  const roots = [env.ANDROID_HOME, env.ANDROID_SDK_ROOT].filter(Boolean)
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
  console.error(`phone-apk: ${message}`)
  process.exit(1)
}

export function desktopVersion() {
  return NATIVE_BASE
}

export function buildRemoteApk(j, version, backend = 'flutter') {
  const layout = phoneLayout(backend)
  if (backend === 'compose') {
    const text = androidVersionProperties(version)
    if (text === null) fail(`cannot set Orrery Remote version to ${version} in apps/android/version.properties`)
    const current = existsSync(layout.versionFile) ? readFileSync(layout.versionFile, 'utf8') : ''
    if (current !== text) {
      writeFileSync(layout.versionFile, text)
      console.log(`phone-apk: Orrery Remote version set to ${version}`)
    }
    const gradlew = path.join(ANDROID, process.platform === 'win32' ? 'gradlew.bat' : 'gradlew')
    run(gradlew, gradleReleaseArgs(j), { cwd: ANDROID })
    verifyApk(layout.apk, backend)
    return layout.apk
  }
  const current = readFileSync(layout.versionFile, 'utf8')
  const synced = syncPubspecVersion(current, version)
  if (synced === null) fail(`cannot set Orrery Remote version to ${version} in apps/mobile/pubspec.yaml`)
  if (synced !== current) {
    writeFileSync(layout.versionFile, synced)
    console.log(`phone-apk: Orrery Remote version set to ${version}`)
  }
  run('flutter', ['build', 'apk', '--release', '--target-platform', 'android-arm64'], { cwd: MOBILE, env: { ...process.env, GRADLE_OPTS: `${process.env.GRADLE_OPTS ?? ''} -Dorg.gradle.workers.max=${j}`.trim() } })
  verifyApk(layout.apk, backend)
  return layout.apk
}

export function verifyApk(source, backend = 'flutter') {
  if (!existsSync(source) || statSync(source).size === 0) fail(`APK not found: ${source}`)
  const signer = findBuildTool(process.platform === 'win32' ? 'apksigner.bat' : 'apksigner')
  if (!signer) fail('apksigner not found: set ANDROID_HOME or ANDROID_SDK_ROOT with build-tools installed')
  const certFile = phoneLayout(backend).certFile
  if (!existsSync(certFile)) fail(`missing ${path.relative(ROOT, certFile)}`)
  const r = spawnSync(process.platform === 'win32' ? `"${signer}"` : signer, ['verify', '--print-certs', process.platform === 'win32' ? `"${source}"` : source], { encoding: 'utf8', shell: process.platform === 'win32' })
  if (r.status !== 0) fail(`apksigner verify failed for ${source}`)
  if (!certMatches(r.stdout, readFileSync(certFile, 'utf8'))) fail(`APK signing certificate does not match ${path.relative(ROOT, certFile).split(path.sep).join('/')}`)
}

function apkVersionName(source) {
  const aapt = findBuildTool(process.platform === 'win32' ? 'aapt2.exe' : 'aapt2')
  if (!aapt) fail('aapt2 not found: set ANDROID_HOME or ANDROID_SDK_ROOT with build-tools installed')
  const r = spawnSync(aapt, ['dump', 'badging', source], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 })
  return badgingVersionName(r.stdout)
}

export function stageApk(j, desktopVersion, backend = 'flutter') {
  const fromEnv = process.env.ORRERY_APK
  const source = fromEnv ? path.resolve(fromEnv) : buildRemoteApk(j, desktopVersion, backend)
  if (fromEnv) verifyApk(source, backend)
  const version = apkVersionName(source)
  const problem = stagedApkProblem(version, expectedApkVersion(desktopVersion, backend, Boolean(fromEnv)))
  if (problem && (!version || !fromEnv || process.env.CI)) fail(problem)
  if (problem) console.warn(`phone-apk: ORRERY_APK is used as is; ${problem}`)
  mkdirSync(APK_DIR, { recursive: true })
  copyFileSync(source, path.join(APK_DIR, 'orrery-remote.apk'))
  writeFileSync(path.join(APK_DIR, 'version.txt'), `${version}
`)
  console.log(`phone-apk: staged orrery-remote.apk ${version} (${backend})`)
}
