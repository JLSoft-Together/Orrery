import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { chmodSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { APK_DIR, daemonKit, jobs, phoneBackend, stageApk } from './phone-apk.mjs'
import { mergeFragments } from './release-assets-check.mjs'
import { compute, nsisText, readSource } from './version.mjs'

export { jobs }

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const CORE = path.join(ROOT, 'apps', 'core')
const WIN = path.join(ROOT, 'apps', 'win')
const MAC = path.join(ROOT, 'apps', 'mac')
const GRADLE_INIT = path.join(ROOT, 'apps', 'layout-daemon', 'init', 'ccm-project-model.gradle')
const REPO_URL = 'https://github.com/JLSoft-Together/Orrery'
const SETUP_MAX_MB = 70
export const PACKAGER_VERSION = '0.11.8'
const WIN_TRIPLE = 'x86_64-pc-windows-msvc'
const FIRST_RUN_SOURCE = 'Mo-lan-dau.txt'
const FIRST_RUN_NAME = 'Mở lần đầu.txt'

export const MAC_ARCHS = [
  { label: 'arm64', xcode: 'arm64', triple: 'aarch64-apple-darwin', feedKey: 'darwin-aarch64' },
  { label: 'x64', xcode: 'x86_64', triple: 'x86_64-apple-darwin', feedKey: 'darwin-x86_64' },
]

export function channelInfo(channel) {
  if (channel === 'preview') return { channel, productName: 'Orrery Preview', identifier: 'dev.ccm.monitor.preview', mainExe: 'Orrery Preview.exe', scheme: 'OrreryPreview', stem: 'Orrery_Preview' }
  if (channel === 'stable') return { channel, productName: 'Orrery', identifier: 'dev.ccm.monitor', mainExe: 'Orrery.exe', scheme: 'Orrery', stem: 'Orrery' }
  throw new Error(`channel must be preview or stable, got "${channel}"`)
}

export function parseArgs(argv, env = {}, platform = process.platform) {
  const flag = (name) => argv.find((a) => a.startsWith(`${name}=`))?.slice(name.length + 1)
  const os_ = argv.includes('--win') ? 'win' : argv.includes('--mac') ? 'mac' : platform === 'win32' ? 'win' : platform === 'darwin' ? 'mac' : null
  const channel = argv.includes('--preview') ? 'preview' : argv.includes('--stable') ? 'stable' : env.ORRERY_CHANNEL === 'preview' ? 'preview' : 'stable'
  const previewN = Number(flag('--preview-n') ?? env.ORRERY_PREVIEW_N ?? 1)
  const asked = flag('--arch')
  const archs = asked ? MAC_ARCHS.filter((a) => a.label === asked || a.xcode === asked) : MAC_ARCHS
  if (asked && archs.length === 0) throw new Error(`--arch must be arm64 or x64, got "${asked}"`)
  return { os: os_, channel, previewN, archs, dry: argv.includes('--dry') }
}

export function installerName(channel, version) {
  return `${channelInfo(channel).stem}_Setup_${version}.exe`
}

export function dmgName(channel, version, archLabel) {
  return `${channelInfo(channel).stem}_${version}_${archLabel}.dmg`
}

export function legacyMatches(name) {
  return /^Orrery-Setup-[A-Za-z0-9_.-]+\.exe$/i.test(name) || /^Orrery-Portable-[A-Za-z0-9_.-]+\.exe$/i.test(name) || /^Orrery-[A-Za-z0-9_.-]+-(arm64|x64)\.dmg$/i.test(name)
}

export function assetNameOk(name, channel) {
  if (legacyMatches(name)) return false
  const hasPreview = /Preview/.test(name)
  return channel === 'preview' ? hasPreview : !hasPreview
}

export function posix(p) {
  return p.split(path.sep).join('/')
}

export function renderPackager(template, vars) {
  const out = template.replace(/@([A-Z_]+)@/g, (m, k) => (k in vars ? String(vars[k]) : m))
  const left = out.match(/@[A-Z_]+@/g)
  if (left) throw new Error(`Packager template has no value for ${[...new Set(left)].join(', ')}`)
  return out
}

export function winPackagerVars(v, info, dirs) {
  return {
    PRODUCT_NAME: info.productName,
    IDENTIFIER: info.identifier,
    VERSION: v.version,
    OUT_DIR: posix(dirs.out),
    STAGE_DIR: posix(dirs.stage),
    ICON: posix(dirs.icon),
    MAIN_EXE: info.mainExe,
    APK_DIR: posix(dirs.apk),
    GRADLE_INIT: posix(dirs.gradle),
    TEMPLATE: posix(dirs.template),
  }
}

export function packagerVersionOk(output) {
  return new RegExp(`^cargo-packager ${PACKAGER_VERSION.replace(/\./g, '\\.')}\\s*$`, 'm').test(output)
}

export function renderInstaller(template, hooksPath) {
  return renderPackager(template, { HOOKS: hooksPath.split('/').join('\\') })
}

export function signingPlan(channel, env = {}) {
  const pub = Object.values(updaterKeyEnv(channel, env))[0]
  const missing = []
  if (!pub) missing.push(`ORRERY_UPDATER_PUBKEY_${channel.toUpperCase()}`)
  if (!env.ORRERY_UPDATER_KEY) missing.push('ORRERY_UPDATER_KEY')
  return { sign: missing.length === 0, missing }
}

export function updaterKeyEnv(channel, env = {}) {
  const name = `ORRERY_UPDATER_PUBKEY_${channel.toUpperCase()}`
  return { [name]: env[name] ?? env.ORRERY_UPDATER_PUBKEY ?? '' }
}

export function buildKeyEnv(channel, env = {}) {
  const keys = updaterKeyEnv(channel, env)
  return signingPlan(channel, env).sign ? keys : Object.fromEntries(Object.keys(keys).map((k) => [k, '']))
}

export function feedUrl(v, assetName) {
  return `${REPO_URL}/releases/download/${v.tag}/${encodeURIComponent(assetName)}`
}

export function feedFragment(v, minOs, platforms) {
  return { version: v.version, minOs, pub_date: new Date().toISOString(), notes: '', platforms }
}

export function platformEntry(url, sha256, signature, format) {
  return signature ? { url, signature, sha256, format } : { url, sha256, format }
}

export function sha256File(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex')
}

export function isAdhoc(output) {
  return /Signature=adhoc/.test(output)
}

export function codesignPlan(app, entitlements) {
  const sign = (target, extra = []) => ['codesign', ['--force', '--sign', '-', ...extra, target]]
  return [
    sign(path.join(app, 'Contents', 'MacOS', 'orrery-core')),
    sign(path.join(app, 'Contents', 'MacOS', 'orrery-bridge')),
    sign(app, ['--entitlements', entitlements]),
  ]
}

export function dmgLayoutScript(volume, appName) {
  return [
    'tell application "Finder"',
    `  tell disk "${volume}"`,
    '    open',
    '    set current view of container window to icon view',
    '    set toolbar visible of container window to false',
    '    set statusbar visible of container window to false',
    '    set the bounds of container window to {100, 100, 640, 480}',
    '    set viewOptions to the icon view options of container window',
    '    set arrangement of viewOptions to not arranged',
    '    set icon size of viewOptions to 96',
    `    set position of item "${appName}" of container window to {140, 170}`,
    '    set position of item "Applications" of container window to {400, 170}',
    '    close',
    '  end tell',
    'end tell',
  ].join('\n')
}

export function toolEnv(extra = {}, base = process.env) {
  const cargo = path.join(os.homedir(), '.cargo', 'bin')
  const env = { ...base, ...extra, PATH: [cargo, base.PATH ?? ''].join(path.delimiter) }
  delete env.ORRERY_E2E
  return env
}

function run(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { stdio: 'inherit', shell: process.platform === 'win32', ...opts, env: toolEnv(opts.env) })
  if (r.status !== 0) throw new Error(`${cmd} ${args.join(' ')} failed (${r.status ?? r.signal})`)
}

export function retry(fn, { tries = 5, delayMs = 5000, wait = sleepSync } = {}) {
  for (let i = 1; ; i += 1) {
    try {
      return fn(i)
    } catch (e) {
      if (i >= tries) throw e
      console.warn(`dist-native: ${e.message}, retry ${i}/${tries - 1}`)
      wait(delayMs * i)
    }
  }
}

function sleepSync(ms) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)
}

function capture(cmd, args) {
  const r = spawnSync(cmd, args, { encoding: 'utf8' })
  return `${r.stdout ?? ''}${r.stderr ?? ''}`
}

export function context(o, source = readSource()) {
  const v = compute({ source, channel: o.channel, previewN: o.previewN })
  const info = channelInfo(o.channel)
  return { o, v, info, j: jobs(process.env, os.cpus().length) }
}

function cmdStep(id, title, cmd, args, opts = {}) {
  return { id, title, cmd, args, ...opts }
}

function jsStep(id, title, js, opts = {}) {
  return { id, title, js, ...opts }
}

function versionStep(c) {
  return cmdStep('version', 'Ghi version chung theo kênh', 'node', [path.join(ROOT, 'scripts', 'version.mjs'), '--write', `--channel=${c.o.channel}`, `--preview-n=${c.o.previewN}`])
}

function stageResourcesStep(c) {
  return jsStep('stage-resources', 'daemonKit + stageApk (ký APK kiểm cert)', () => {
    daemonKit()
    stageApk(c.j, c.v.macShort, phoneBackend(process.argv.slice(2), process.env))
  })
}

function signUpdateStep(c, file, id = 'sign-update') {
  return jsStep(id, `Ký gói update bằng khoá kênh (cargo packager signer sign ${path.basename(file())})`, () => {
    const f = file()
    const s = signingPlan(c.o.channel, process.env)
    if (!s.sign) {
      console.warn(`dist-native: update package left unsigned, missing ${s.missing.join(' + ')}`)
      return
    }
    run('cargo', ['packager', 'signer', 'sign', f], {
      env: { CARGO_PACKAGER_SIGN_PRIVATE_KEY: process.env.ORRERY_UPDATER_KEY, CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD: process.env.ORRERY_UPDATER_KEY_PASSWORD ?? '' },
    })
  })
}

function readSig(file) {
  return existsSync(`${file}.sig`) ? readFileSync(`${file}.sig`, 'utf8').trim() : ''
}

export function winDirs(c) {
  const stage = path.join(WIN, 'target', 'packager', c.o.channel)
  return {
    stage,
    out: path.join(stage, 'out'),
    release: path.join(WIN, 'release'),
    icon: path.join(WIN, 'assets', 'app.ico'),
    apk: APK_DIR,
    gradle: GRADLE_INIT,
    hooks: path.join(stage, `hooks.${c.o.channel}.nsh`),
    template: path.join(stage, `installer.${c.o.channel}.nsi`),
    config: path.join(stage, `Packager.${c.o.channel}.toml`),
    exe: path.join(WIN, 'target', 'release', 'orrery-win.exe'),
  }
}

export function winSteps(c) {
  const d = winDirs(c)
  const name = installerName(c.o.channel, c.v.version)
  const final = path.join(d.release, name)
  return [
    versionStep(c),
    cmdStep('rustup', 'Thêm target Windows', 'rustup', ['target', 'add', WIN_TRIPLE]),
    cmdStep('core', 'Build orrery-core + orrery-bridge', 'cargo', ['build', '--release', '--locked', '-p', 'core-bin', '-p', 'core-bridge', '-j', c.j, '--target', WIN_TRIPLE], { cwd: CORE }),
    cmdStep('fonts', 'Kiểm font native (đã nhúng vào binary)', 'node', [path.join(ROOT, 'scripts', 'gen-fonts-native.mjs'), '--check']),
    stageResourcesStep(c),
    cmdStep('win', `Build apps/win (ORRERY_CHANNEL=${c.o.channel})`, 'cargo', ['build', '--release', '--locked', '-j', c.j], { cwd: WIN, env: { ORRERY_CHANNEL: c.o.channel, ...buildKeyEnv(c.o.channel, process.env), CARGO_BUILD_JOBS: c.j } }),
    jsStep('stage', `Chép exe + sidecar vào ${posix(path.relative(ROOT, d.stage))}, sinh hooks + Packager theo kênh`, () => stageWin(c, d)),
    jsStep('packager-version', `Kiểm cargo-packager đúng ${PACKAGER_VERSION} (template NSIS chép từ bản này)`, () => {
      const out = capture(path.join(os.homedir(), '.cargo', 'bin', process.platform === 'win32' ? 'cargo.exe' : 'cargo'), ['packager', '--version'])
      if (!packagerVersionOk(out)) throw new Error(`cargo-packager ${PACKAGER_VERSION} needed (cargo install cargo-packager --version ${PACKAGER_VERSION} --locked), got "${out.trim()}"`)
    }),
    cmdStep('packager', 'cargo packager (NSIS)', 'cargo', ['packager', '--release', '--config', d.config, '--formats', 'nsis'], { cwd: WIN }),
    jsStep('rename', `Đổi tên thành ${name}, kiểm tên + cỡ`, () => renameWin(c, d, final)),
    signUpdateStep(c, () => final),
    jsStep('feed', 'Ghi mảnh latest.json (windows-x86_64: url, sha256, signature khi đã ký), ghép latest.json', () => {
      const fragment = feedFragment(c.v, '10.0.17763', { 'windows-x86_64': platformEntry(feedUrl(c.v, name), sha256File(final), readSig(final), 'nsis') })
      const file = `latest.${c.o.channel}.windows.json`
      writeFileSync(path.join(d.release, file), `${JSON.stringify(fragment, null, 2)}\n`)
      writeLocalFeed(c, d.release, [{ file, data: fragment }])
    }),
  ]
}

export function localFeed(channel, frags) {
  const entries = frags.flatMap((f) => Object.entries(f.data.platforms))
  const noSha = entries.filter(([, e]) => !/^[0-9a-f]{64}$/.test(e.sha256 ?? '')).map(([k]) => k)
  if (noSha.length) return { feed: null, why: `${noSha.join(', ')} has no sha256` }
  const blank = entries.filter(([, e]) => 'signature' in e && !e.signature).map(([k]) => k)
  if (blank.length) return { feed: null, why: `${blank.join(', ')} has an empty signature` }
  return { feed: mergeFragments(frags, { channel, allowPartial: true }), why: '' }
}

function writeLocalFeed(c, dir, frags) {
  const out = path.join(dir, 'latest.json')
  const { feed, why } = localFeed(c.o.channel, frags)
  if (!feed) {
    rmSync(out, { force: true })
    console.warn(`dist-native: latest.json not written, ${why}`)
    return
  }
  writeFileSync(out, `${JSON.stringify(feed, null, 2)}\n`)
  console.log(`dist-native: ${posix(path.relative(ROOT, out))} ${feed.version}`)
}

function stageWin(c, d) {
  rmSync(d.stage, { recursive: true, force: true })
  mkdirSync(d.out, { recursive: true })
  copyFileSync(d.exe, path.join(d.stage, c.info.mainExe))
  for (const n of ['orrery-core.exe', 'orrery-bridge.exe']) copyFileSync(path.join(CORE, 'target', WIN_TRIPLE, 'release', n), path.join(d.stage, n))
  writeFileSync(d.hooks, `${nsisText(c.v)}\n${readFileSync(path.join(WIN, 'nsis', 'hooks.nsh'), 'utf8')}`)
  writeFileSync(d.template, renderInstaller(readFileSync(path.join(WIN, 'nsis', 'installer.nsi'), 'utf8'), d.hooks))
  writeFileSync(d.config, renderPackager(readFileSync(path.join(WIN, 'Packager.toml'), 'utf8'), winPackagerVars(c.v, c.info, d)))
}

function renameWin(c, d, final) {
  const built = readdirSync(d.out).find((f) => f.endsWith('.exe'))
  if (!built) throw new Error(`no installer in ${d.out}`)
  if (!assetNameOk(path.basename(final), c.o.channel)) throw new Error(`asset name ${path.basename(final)} breaks the channel / legacy rule`)
  mkdirSync(d.release, { recursive: true })
  copyFileSync(path.join(d.out, built), final)
  rmSync(`${final}.sig`, { force: true })
  const mb = statSync(final).size / 1024 / 1024
  console.log(`dist-native: ${posix(path.relative(ROOT, final))} ${mb.toFixed(1)} MB`)
  if (mb > SETUP_MAX_MB) console.warn(`dist-native: WARNING Setup is ${mb.toFixed(1)} MB, over ${SETUP_MAX_MB} MB`)
}

export function macDirs(c, arch) {
  const build = path.join(MAC, 'build')
  const app = `${c.info.productName}.app`
  return {
    build,
    release: path.join(MAC, 'release'),
    archive: path.join(build, `${c.info.scheme}-${arch.label}.xcarchive`),
    appFromArchive: path.join(build, `${c.info.scheme}-${arch.label}.xcarchive`, 'Products', 'Applications', app),
    stage: path.join(build, 'stage', arch.label),
    stagedApp: path.join(build, 'stage', arch.label, app),
    dmgRoot: path.join(build, 'dmg', arch.label),
    rwDmg: path.join(build, 'dmg', `${c.info.scheme}-${arch.label}-rw.dmg`),
    appName: app,
    entitlements: path.join(MAC, 'App', 'Orrery.entitlements'),
  }
}

export function macSteps(c) {
  const steps = [
    { ...versionStep(c), spec: 1 },
    { ...stageResourcesStep(c), spec: 1, title: 'daemonKit + stageApk (không build web: app không còn webview)' },
  ]
  const channelEnv = { ORRERY_CHANNEL: c.o.channel, ...buildKeyEnv(c.o.channel, process.env) }
  const channelSettings = Object.entries(channelEnv).filter(([, v]) => v).map(([k, v]) => `${k}=${v}`)
  for (const arch of c.o.archs) {
    const d = macDirs(c, arch)
    const name = dmgName(c.o.channel, c.v.version, arch.label)
    const dmg = path.join(d.release, name)
    steps.push(
      cmdStep('core', `[${arch.label}] mac-core --release (xcframework + sidecar)`, 'node', [path.join(ROOT, 'scripts', 'mac-core.mjs'), '--release'], { spec: 2, env: { NATIVE_ARCH_ACTUAL: arch.xcode, ...channelEnv } }),
      cmdStep('xcodegen', `[${arch.label}] xcodegen generate`, 'xcodegen', ['generate'], { spec: 3, cwd: MAC, env: { ORRERY_CORE_PREBUILT: '1' } }),
      cmdStep('archive', `[${arch.label}] xcodebuild archive ${c.info.scheme}`, 'xcodebuild', ['-project', 'Orrery.xcodeproj', '-scheme', c.info.scheme, '-configuration', 'Release', '-destination', 'generic/platform=macOS', `ARCHS=${arch.xcode}`, 'ONLY_ACTIVE_ARCH=NO', 'CODE_SIGN_IDENTITY=-', '-skipPackagePluginValidation', ...channelSettings, '-archivePath', d.archive, 'archive'], { spec: 3, cwd: MAC, env: channelEnv }),
      jsStep('embed', `[${arch.label}] Chép app từ archive, nhúng apk + layout-daemon vào Resources`, () => embedMac(d), { spec: 4 }),
    )
    for (const [cmd, args] of codesignPlan(d.stagedApp, d.entitlements)) steps.push(cmdStep('codesign', `[${arch.label}] ${cmd} ${path.basename(args[args.length - 1])} (ad-hoc, không --deep, không hardened runtime)`, cmd, args, { spec: 4 }))
    steps.push(
      jsStep('verify', `[${arch.label}] codesign -dv phải báo Signature=adhoc`, () => verifyMac(d), { spec: 4 }),
      jsStep('dmg-root', `[${arch.label}] Dựng thư mục dmg: app + link Applications + ${FIRST_RUN_NAME}`, () => dmgRoot(d), { spec: 5 }),
      cmdStep('hdiutil-create', `[${arch.label}] hdiutil create (đọc ghi) cửa sổ 540x380`, 'hdiutil', ['create', '-volname', c.info.productName, '-srcfolder', d.dmgRoot, '-fs', 'HFS+', '-format', 'UDRW', '-ov', d.rwDmg], { spec: 5, tries: 5 }),
      jsStep('dmg-layout', `[${arch.label}] Mở dmg, osascript xếp icon, hdiutil convert UDZO (lỗi Finder chỉ cảnh báo)`, () => finishDmg(c, d, dmg), { spec: 5 }),
      { ...signUpdateStep(c, () => dmg), spec: 6, title: `[${arch.label}] Ký Ed25519 gói update ${name} (khoá kênh) + SHA-256 vào mảnh feed` },
      jsStep('feed', `[${arch.label}] Ghi mảnh latest.json (${arch.feedKey}: url, sha256, signature khi đã ký, minOs)`, () => {
        const fragment = feedFragment(c.v, '15.0', { [arch.feedKey]: platformEntry(feedUrl(c.v, name), sha256File(dmg), readSig(dmg), 'dmg') })
        writeFileSync(path.join(d.release, `latest.${c.o.channel}.${arch.label}.json`), `${JSON.stringify(fragment, null, 2)}\n`)
      }, { spec: 7 }),
      jsStep('output', `[${arch.label}] Đầu ra ${posix(path.relative(ROOT, dmg))} (tên kiểm: không khớp regex 4.x, Preview đúng kênh)`, () => {
        if (!assetNameOk(name, c.o.channel)) throw new Error(`asset name ${name} breaks the channel / legacy rule`)
        console.log(`dist-native: ${posix(path.relative(ROOT, dmg))} ${(statSync(dmg).size / 1024 / 1024).toFixed(1)} MB`)
      }, { spec: 8 }),
    )
  }
  return steps
}

function embedMac(d) {
  rmSync(d.stage, { recursive: true, force: true })
  mkdirSync(d.stage, { recursive: true })
  run('ditto', [d.appFromArchive, d.stagedApp])
  const res = path.join(d.stagedApp, 'Contents', 'Resources')
  mkdirSync(path.join(res, 'apk'), { recursive: true })
  mkdirSync(path.join(res, 'layout-daemon'), { recursive: true })
  copyFileSync(path.join(APK_DIR, 'orrery-remote.apk'), path.join(res, 'apk', 'orrery-remote.apk'))
  copyFileSync(path.join(APK_DIR, 'version.txt'), path.join(res, 'apk', 'version.txt'))
  copyFileSync(GRADLE_INIT, path.join(res, 'layout-daemon', 'ccm-project-model.gradle'))
  for (const n of ['orrery-core', 'orrery-bridge']) chmodSync(path.join(d.stagedApp, 'Contents', 'MacOS', n), 0o755)
}

function verifyMac(d) {
  const out = capture('codesign', ['-dv', '--verbose=2', d.stagedApp])
  console.log(out.split('\n').filter((l) => /Identifier|Signature|CDHash/.test(l)).join('\n'))
  if (!isAdhoc(out)) throw new Error('codesign -dv did not report Signature=adhoc')
  run('codesign', ['--verify', '--strict', '--verbose=2', d.stagedApp])
}

function dmgRoot(d) {
  rmSync(d.dmgRoot, { recursive: true, force: true })
  mkdirSync(d.dmgRoot, { recursive: true })
  run('ditto', [d.stagedApp, path.join(d.dmgRoot, d.appName)])
  symlinkSync('/Applications', path.join(d.dmgRoot, 'Applications'))
  copyFileSync(path.join(MAC, 'App', FIRST_RUN_SOURCE), path.join(d.dmgRoot, FIRST_RUN_NAME))
}

function finishDmg(c, d, dmg) {
  mkdirSync(d.release, { recursive: true })
  rmSync(dmg, { force: true })
  const attach = capture('hdiutil', ['attach', '-readwrite', '-noverify', '-noautoopen', d.rwDmg])
  const mount = attach.split('\n').map((l) => l.split('\t').pop().trim()).find((l) => l.startsWith('/Volumes/'))
  try {
    const r = spawnSync('osascript', ['-e', dmgLayoutScript(c.info.productName, d.appName)], { encoding: 'utf8' })
    if (r.status !== 0) console.warn(`dist-native: Finder layout skipped (${(r.stderr ?? '').trim()})`)
  } finally {
    if (mount) retry((i) => run('hdiutil', ['detach', mount, ...(i > 2 ? ['-force'] : [])]))
  }
  retry(() => run('hdiutil', ['convert', d.rwDmg, '-format', 'UDZO', '-ov', '-o', dmg]))
  rmSync(d.rwDmg, { force: true })
}

export function plan(o, source) {
  const c = context(o, source)
  return { c, steps: o.os === 'win' ? winSteps(c) : macSteps(c) }
}

export function formatStep(s, i, n) {
  const head = `[${i + 1}/${n}]${s.spec ? ` (SPEC-06 9.2 bước ${s.spec})` : ''} ${s.title}`
  if (!s.cmd) return head
  const env = s.env ? Object.entries(s.env).filter(([, v]) => v !== '').map(([k, v]) => `${k}=${v}`).join(' ') : ''
  return `${head}\n    $ ${env ? `${env} ` : ''}${s.cmd} ${s.args.join(' ')}${s.cwd ? `   (cwd ${posix(path.relative(ROOT, s.cwd)) || '.'})` : ''}`
}

function main() {
  const o = parseArgs(process.argv.slice(2), process.env, process.platform)
  if (!o.os) {
    console.error(`dist-native: unsupported platform "${process.platform}" (use --win or --mac)`)
    process.exit(1)
  }
  if (!o.dry && ((o.os === 'win') !== (process.platform === 'win32') || (o.os === 'mac') !== (process.platform === 'darwin'))) {
    console.error(`dist-native: --${o.os} must run on ${o.os === 'win' ? 'Windows' : 'macOS'}`)
    process.exit(1)
  }
  const { c, steps } = plan(o)
  console.log(`dist-native: ${o.os} ${c.o.channel} ${c.v.version}${o.dry ? ' (dry)' : ''}`)
  steps.forEach((s, i) => console.log(formatStep(s, i, steps.length)))
  if (o.dry) return
  steps.forEach((s, i) => {
    console.log(`dist-native: step ${i + 1}/${steps.length} ${s.id}`)
    if (s.js) s.js()
    else retry(() => run(s.cmd, s.args.map(String), { cwd: s.cwd, env: s.env }), { tries: s.tries ?? 1 })
  })
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main()
  } catch (e) {
    console.error(`dist-native: ${e.message}`)
    process.exit(1)
  }
}
