import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { MAC_ARCHS, assetNameOk, channelInfo, codesignPlan, dmgLayoutScript, dmgName, feedFragment, feedUrl, installerName, isAdhoc, jobs, legacyMatches, parseArgs, plan, renderPackager, updaterKeyEnv, winPackagerVars } from './dist-native.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

test('installer and dmg names follow SPEC-10 table 2.1', () => {
  assert.equal(installerName('stable', '5.0.0'), 'Orrery_Setup_5.0.0.exe')
  assert.equal(installerName('preview', '5.0.0-preview.3'), 'Orrery_Preview_Setup_5.0.0-preview.3.exe')
  assert.equal(dmgName('stable', '5.0.0', 'arm64'), 'Orrery_5.0.0_arm64.dmg')
  assert.equal(dmgName('preview', '5.0.0-preview.3', 'x64'), 'Orrery_Preview_5.0.0-preview.3_x64.dmg')
})

test('no native asset name matches the loose 4.x regexes, bridge assets still do', () => {
  for (const ch of ['stable', 'preview']) {
    assert.equal(legacyMatches(installerName(ch, '5.0.0')), false)
    for (const a of MAC_ARCHS) assert.equal(legacyMatches(dmgName(ch, '5.0.0', a.label)), false)
  }
  assert.equal(legacyMatches('Orrery-Setup-4.2.1.exe'), true)
  assert.equal(legacyMatches('Orrery-4.2.1-arm64.dmg'), true)
})

test('channel rule on asset names', () => {
  assert.equal(assetNameOk('Orrery_Setup_5.0.0.exe', 'stable'), true)
  assert.equal(assetNameOk('Orrery_Preview_Setup_5.0.0-preview.1.exe', 'stable'), false)
  assert.equal(assetNameOk('Orrery_Preview_Setup_5.0.0-preview.1.exe', 'preview'), true)
  assert.equal(assetNameOk('Orrery_Setup_5.0.0.exe', 'preview'), false)
  assert.equal(assetNameOk('Orrery-Setup-4.2.1.exe', 'stable'), false)
})

test('channel identity matches host-core', () => {
  assert.equal(channelInfo('stable').identifier, 'dev.ccm.monitor')
  assert.equal(channelInfo('stable').mainExe, 'Orrery.exe')
  assert.equal(channelInfo('preview').identifier, 'dev.ccm.monitor.preview')
  assert.equal(channelInfo('preview').mainExe, 'Orrery Preview.exe')
  assert.throws(() => channelInfo('tauri'))
})

test('parseArgs picks os, channel, preview number and arch', () => {
  const a = parseArgs(['--win', '--preview', '--preview-n=4', '--dry'], {}, 'darwin')
  assert.deepEqual({ os: a.os, channel: a.channel, previewN: a.previewN, dry: a.dry }, { os: 'win', channel: 'preview', previewN: 4, dry: true })
  assert.equal(parseArgs([], {}, 'darwin').os, 'mac')
  assert.equal(parseArgs([], {}, 'win32').os, 'win')
  assert.equal(parseArgs([], {}, 'linux').os, null)
  assert.equal(parseArgs([], {}, 'win32').channel, 'stable')
  assert.equal(parseArgs([], { ORRERY_CHANNEL: 'preview' }, 'win32').channel, 'preview')
  assert.equal(parseArgs(['--stable'], { ORRERY_CHANNEL: 'preview' }, 'win32').channel, 'stable')
  assert.deepEqual(parseArgs(['--mac', '--arch=x86_64'], {}, 'darwin').archs.map((x) => x.label), ['x64'])
  assert.equal(parseArgs(['--mac'], {}, 'darwin').archs.length, 2)
  assert.throws(() => parseArgs(['--mac', '--arch=ppc'], {}, 'darwin'))
})

test('jobs obeys JIN_MAX_THREADS and max 6', () => {
  assert.equal(jobs({}, 16), '6')
  assert.equal(jobs({ JIN_MAX_THREADS: '3' }, 16), '3')
  assert.equal(jobs({ JIN_MAX_THREADS: '12' }, 16), '6')
  assert.equal(jobs({ JIN_MAX_THREADS: '4' }, 2), '2')
  assert.equal(jobs({ JIN_MAX_THREADS: 'x' }, 8), '6')
})

test('Packager.toml renders per channel with no token left', () => {
  const template = readFileSync(path.join(ROOT, 'apps', 'win', 'Packager.toml'), 'utf8')
  const c = plan({ os: 'win', channel: 'preview', previewN: 2, archs: [], dry: true }, '4.1.1').c
  const dirs = { out: '/o', stage: '/s', icon: '/i.ico', apk: '/apk', gradle: '/g.gradle', hooks: '/h.nsh' }
  const text = renderPackager(template, winPackagerVars(c.v, c.info, dirs, { ORRERY_UPDATER_PUBKEY: 'PUB' }))
  assert.match(text, /^product-name = "Orrery Preview"$/m)
  assert.match(text, /^identifier = "dev\.ccm\.monitor\.preview"$/m)
  assert.match(text, /^version = "5\.0\.0-preview\.2"$/m)
  assert.match(text, /\{ path = "Orrery Preview\.exe", main = true \}/)
  assert.match(text, /endpoints = \["https:\/\/github\.com\/JLSoft-Together\/Orrery\/releases\/download\/feed-preview\/latest\.json"\]/)
  assert.match(text, /^pubkey = "PUB"$/m)
  assert.match(text, /^appdata-paths = \[\]$/m)
  assert.doesNotMatch(text, /sign-command|certificate/)
  assert.throws(() => renderPackager('x = "@MISSING@"', {}), /MISSING/)
})

test('hooks.nsh keeps the shared identity and has no comments', () => {
  const hooks = readFileSync(path.join(ROOT, 'apps', 'win', 'nsis', 'hooks.nsh'), 'utf8')
  assert.match(hooks, /!define ORRERY_AUTOSTART_NAME "Orrery"/)
  assert.match(hooks, /AppUserModelId\\\$\{ORRERY_APP_ID\}/)
  assert.match(hooks, /--force-run/)
  assert.match(hooks, /--hidden/)
  assert.doesNotMatch(hooks, /AppUserModelId\\dev\.ccm\.monitor"/)
  assert.doesNotMatch(hooks, /^\s*[;#]/m)
  assert.doesNotMatch(hooks, /WebView2|EdgeUpdate/i)
})

test('win plan builds the channel, packages, signs and writes the feed', () => {
  const { steps } = plan({ os: 'win', channel: 'stable', previewN: 1, archs: [], dry: true }, '4.1.1')
  const ids = steps.map((s) => s.id)
  assert.deepEqual(ids, ['version', 'rustup', 'core', 'fonts', 'stage-resources', 'win', 'stage', 'packager', 'rename', 'sign-update', 'feed'])
  const win = steps.find((s) => s.id === 'win')
  assert.equal(win.env.ORRERY_CHANNEL, 'stable')
  assert.ok(win.args.includes('--locked') && win.args.includes('--release'))
  const packager = steps.find((s) => s.id === 'packager')
  assert.deepEqual(packager.args.slice(0, 2), ['packager', '--release'])
  assert.ok(packager.args.includes('nsis'))
  assert.ok(steps.find((s) => s.id === 'core').args.includes(`x86_64-pc-windows-msvc`))
  assert.ok(steps.find((s) => s.id === 'rename').title.includes('Orrery_Setup_5.0.0.exe'))
})

test('mac plan covers the 8 steps of SPEC-06 9.2 for both archs', () => {
  const { steps } = plan({ os: 'mac', channel: 'preview', previewN: 1, archs: MAC_ARCHS, dry: true }, '4.1.1')
  assert.deepEqual([...new Set(steps.map((s) => s.spec))], [1, 2, 3, 4, 5, 6, 7, 8])
  const archives = steps.filter((s) => s.id === 'archive')
  assert.equal(archives.length, 2)
  assert.deepEqual(archives.map((s) => s.args[s.args.indexOf('-arch') + 1]), ['arm64', 'x86_64'])
  assert.ok(archives.every((s) => s.args.includes('OrreryPreview') && s.args.includes('CODE_SIGN_IDENTITY=-')))
  const cores = steps.filter((s) => s.id === 'core')
  assert.deepEqual(cores.map((s) => s.env.NATIVE_ARCH_ACTUAL), ['arm64', 'x86_64'])
  assert.ok(steps.some((s) => s.title.includes('Orrery_Preview_5.0.0-preview.1_arm64.dmg')))
  assert.ok(steps.some((s) => s.title.includes('Orrery_Preview_5.0.0-preview.1_x64.dmg')))
})

test('codesign is ad-hoc, inside out, never deep or hardened', () => {
  const app = '/b/Orrery.app'
  const list = codesignPlan(app, '/e.entitlements')
  assert.equal(list.length, 3)
  assert.ok(list[0][1].at(-1).endsWith('orrery-core'))
  assert.ok(list[1][1].at(-1).endsWith('orrery-bridge'))
  assert.equal(list[2][1].at(-1), app)
  for (const [cmd, args] of list) {
    assert.equal(cmd, 'codesign')
    assert.deepEqual(args.slice(0, 3), ['--force', '--sign', '-'])
    assert.ok(!args.includes('--deep') && !args.includes('--options') && !args.includes('runtime'))
  }
  assert.ok(list[2][1].includes('--entitlements'))
})

test('adhoc detection reads codesign -dv output', () => {
  assert.equal(isAdhoc('Identifier=dev.ccm.monitor\nSignature=adhoc\nTeamIdentifier=not set'), true)
  assert.equal(isAdhoc('Authority=Developer ID Application: X\nTeamIdentifier=ABC'), false)
})

test('mac entitlements keep the app unsandboxed and the help file ships', () => {
  const ent = readFileSync(path.join(ROOT, 'apps', 'mac', 'App', 'Orrery.entitlements'), 'utf8')
  assert.match(ent, /com\.apple\.security\.app-sandbox<\/key>\s*<false\/>/)
  assert.doesNotMatch(ent, /<!--/)
  const help = readFileSync(path.join(ROOT, 'apps', 'mac', 'App', 'Mo-lan-dau.txt'), 'utf8')
  for (const needle of ['Open Anyway', 'xattr -dr com.apple.quarantine', 'chuột phải', 'Always Allow']) assert.ok(help.includes(needle), needle)
})

test('dmg layout script uses the 540x380 window and both icons', () => {
  const s = dmgLayoutScript('Orrery', 'Orrery.app')
  assert.match(s, /\{100, 100, 640, 480\}/)
  assert.match(s, /item "Orrery\.app"/)
  assert.match(s, /item "Applications"/)
})

test('feed fragment carries url, version and platforms', () => {
  const { c } = plan({ os: 'win', channel: 'stable', previewN: 1, archs: [], dry: true }, '4.1.1')
  assert.equal(feedUrl(c.v, 'Orrery_Setup_5.0.0.exe'), 'https://github.com/JLSoft-Together/Orrery/releases/download/v5.0.0/Orrery_Setup_5.0.0.exe')
  const f = feedFragment(c.v, '15.0', { 'darwin-aarch64': { url: 'u', signature: 's', sha256: 'h' } })
  assert.equal(f.version, '5.0.0')
  assert.equal(f.minOs, '15.0')
  assert.deepEqual(Object.keys(f.platforms), ['darwin-aarch64'])
})

test('updater key env is named per channel', () => {
  assert.deepEqual(updaterKeyEnv('preview', { ORRERY_UPDATER_PUBKEY: 'P' }), { ORRERY_UPDATER_PUBKEY_PREVIEW: 'P' })
  assert.deepEqual(updaterKeyEnv('stable', { ORRERY_UPDATER_PUBKEY_STABLE: 'S', ORRERY_UPDATER_PUBKEY: 'P' }), { ORRERY_UPDATER_PUBKEY_STABLE: 'S' })
  assert.deepEqual(updaterKeyEnv('stable', {}), { ORRERY_UPDATER_PUBKEY_STABLE: '' })
})
