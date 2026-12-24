import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { MAC_ARCHS, PACKAGER_VERSION, assetNameOk, buildKeyEnv, channelInfo, codesignPlan, dmgLayoutScript, dmgName, feedFragment, feedUrl, installerName, isAdhoc, jobs, legacyMatches, localFeed, packagerVersionOk, parseArgs, plan, platformEntry, renderInstaller, renderPackager, retry, signingPlan, toolEnv, updaterKeyEnv, winPackagerVars } from './dist-native.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

test('installer and dmg names follow SPEC-10 table 2.1', () => {
  assert.equal(installerName('stable', '5.0.2'), 'Orrery_Setup_5.0.2.exe')
  assert.equal(installerName('preview', '5.0.2-preview.3'), 'Orrery_Preview_Setup_5.0.2-preview.3.exe')
  assert.equal(dmgName('stable', '5.0.2', 'arm64'), 'Orrery_5.0.2_arm64.dmg')
  assert.equal(dmgName('preview', '5.0.2-preview.3', 'x64'), 'Orrery_Preview_5.0.2-preview.3_x64.dmg')
})

test('no native asset name matches the loose 4.x regexes, bridge assets still do', () => {
  for (const ch of ['stable', 'preview']) {
    assert.equal(legacyMatches(installerName(ch, '5.0.2')), false)
    for (const a of MAC_ARCHS) assert.equal(legacyMatches(dmgName(ch, '5.0.2', a.label)), false)
  }
  assert.equal(legacyMatches('Orrery-Setup-4.2.1.exe'), true)
  assert.equal(legacyMatches('Orrery-4.2.1-arm64.dmg'), true)
})

test('channel rule on asset names', () => {
  assert.equal(assetNameOk('Orrery_Setup_5.0.2.exe', 'stable'), true)
  assert.equal(assetNameOk('Orrery_Preview_Setup_5.0.2-preview.1.exe', 'stable'), false)
  assert.equal(assetNameOk('Orrery_Preview_Setup_5.0.2-preview.1.exe', 'preview'), true)
  assert.equal(assetNameOk('Orrery_Setup_5.0.2.exe', 'preview'), false)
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
  const dirs = { out: '/o', stage: '/s', icon: '/i.ico', apk: '/apk', gradle: '/g.gradle', hooks: '/h.nsh', template: '/s/installer.preview.nsi' }
  const text = renderPackager(template, winPackagerVars(c.v, c.info, dirs))
  assert.match(text, /^product-name = "Orrery Preview"$/m)
  assert.match(text, /^identifier = "dev\.ccm\.monitor\.preview"$/m)
  assert.match(text, /^version = "5\.0\.2-preview\.2"$/m)
  assert.match(text, /\{ path = "Orrery Preview\.exe", main = true \}/)
  assert.match(text, /^template = "\/s\/installer\.preview\.nsi"$/m)
  assert.match(text, /^appdata-paths = \[\]$/m)
  assert.doesNotMatch(text, /sign-command|certificate/)
  assert.doesNotMatch(text, /installer-hooks|^\[updater\]|pubkey|endpoints/m)
  assert.match(text, /^installer-mode = "currentUser"$/m)
  assert.doesNotMatch(text, /^install-mode/m)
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
  assert.doesNotMatch(hooks, /--quit-running/)
})

test('win plan builds the channel, packages, signs and writes the feed', () => {
  const { steps } = plan({ os: 'win', channel: 'stable', previewN: 1, archs: [], dry: true }, '4.1.1')
  const ids = steps.map((s) => s.id)
  assert.deepEqual(ids, ['version', 'rustup', 'core', 'fonts', 'stage-resources', 'win', 'stage', 'packager-version', 'packager', 'rename', 'sign-update', 'feed'])
  const win = steps.find((s) => s.id === 'win')
  assert.equal(win.env.ORRERY_CHANNEL, 'stable')
  assert.ok(win.args.includes('--locked') && win.args.includes('--release'))
  const packager = steps.find((s) => s.id === 'packager')
  assert.deepEqual(packager.args.slice(0, 2), ['packager', '--release'])
  assert.ok(packager.args.includes('nsis'))
  assert.ok(steps.find((s) => s.id === 'core').args.includes(`x86_64-pc-windows-msvc`))
  assert.ok(steps.find((s) => s.id === 'rename').title.includes('Orrery_Setup_5.0.2.exe'))
})

test('mac plan covers the 8 steps of SPEC-06 9.2 for both archs', () => {
  const { steps } = plan({ os: 'mac', channel: 'preview', previewN: 1, archs: MAC_ARCHS, dry: true }, '4.1.1')
  assert.deepEqual([...new Set(steps.map((s) => s.spec))], [1, 2, 3, 4, 5, 6, 7, 8])
  const archives = steps.filter((s) => s.id === 'archive')
  assert.equal(archives.length, 2)
  assert.deepEqual(archives.map((s) => s.args.find((a) => a.startsWith('ARCHS='))), ['ARCHS=arm64', 'ARCHS=x86_64'])
  assert.ok(archives.every((s) => !s.args.includes('-arch')))
  assert.ok(archives.every((s) => s.args.includes('OrreryPreview') && s.args.includes('CODE_SIGN_IDENTITY=-')))
  const cores = steps.filter((s) => s.id === 'core')
  assert.deepEqual(cores.map((s) => s.env.NATIVE_ARCH_ACTUAL), ['arm64', 'x86_64'])
  assert.ok(steps.some((s) => s.title.includes('Orrery_Preview_5.0.2-preview.1_arm64.dmg')))
  assert.ok(steps.some((s) => s.title.includes('Orrery_Preview_5.0.2-preview.1_x64.dmg')))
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
  assert.equal(feedUrl(c.v, 'Orrery_Setup_5.0.2.exe'), 'https://github.com/JLSoft-Together/Orrery/releases/download/v5.0.2/Orrery_Setup_5.0.2.exe')
  const f = feedFragment(c.v, '15.0', { 'darwin-aarch64': { url: 'u', signature: 's', sha256: 'h' } })
  assert.equal(f.version, '5.0.2')
  assert.equal(f.minOs, '15.0')
  assert.deepEqual(Object.keys(f.platforms), ['darwin-aarch64'])
})

test('updater key env is named per channel', () => {
  assert.deepEqual(updaterKeyEnv('preview', { ORRERY_UPDATER_PUBKEY: 'P' }), { ORRERY_UPDATER_PUBKEY_PREVIEW: 'P' })
  assert.deepEqual(updaterKeyEnv('stable', { ORRERY_UPDATER_PUBKEY_STABLE: 'S', ORRERY_UPDATER_PUBKEY: 'P' }), { ORRERY_UPDATER_PUBKEY_STABLE: 'S' })
  assert.deepEqual(updaterKeyEnv('stable', {}), { ORRERY_UPDATER_PUBKEY_STABLE: '' })
})

test('signing needs both the channel public key and the private key', () => {
  assert.deepEqual(signingPlan('stable', {}), { sign: false, missing: ['ORRERY_UPDATER_PUBKEY_STABLE', 'ORRERY_UPDATER_KEY'] })
  assert.deepEqual(signingPlan('stable', { ORRERY_UPDATER_KEY: 'k' }), { sign: false, missing: ['ORRERY_UPDATER_PUBKEY_STABLE'] })
  assert.deepEqual(signingPlan('stable', { ORRERY_UPDATER_PUBKEY_STABLE: 'p' }), { sign: false, missing: ['ORRERY_UPDATER_KEY'] })
  assert.deepEqual(signingPlan('stable', { ORRERY_UPDATER_PUBKEY_STABLE: 'p', ORRERY_UPDATER_KEY: 'k' }), { sign: true, missing: [] })
  assert.deepEqual(signingPlan('preview', { ORRERY_UPDATER_PUBKEY: 'p', ORRERY_UPDATER_KEY: 'k' }), { sign: true, missing: [] })
})

test('local latest.json is written from fragments with sha256, signed or not', () => {
  const { c } = plan({ os: 'win', channel: 'stable', previewN: 1, archs: [], dry: true }, '4.1.1')
  const url = feedUrl(c.v, 'Orrery_Setup_5.0.2.exe')
  const frag = (e) => [{ file: 'latest.stable.windows.json', data: feedFragment(c.v, '10.0.17763', { 'windows-x86_64': e }) }]
  const unsigned = localFeed('stable', frag(platformEntry(url, 'a'.repeat(64), '', 'nsis')))
  assert.equal(unsigned.why, '')
  assert.equal(unsigned.feed.version, '5.0.2')
  assert.equal('signature' in unsigned.feed.platforms['windows-x86_64'], false)
  assert.equal(unsigned.feed.platforms['windows-x86_64'].sha256, 'a'.repeat(64))
  const signed = localFeed('stable', frag(platformEntry(url, 'a'.repeat(64), 'SIG', 'nsis')))
  assert.deepEqual(Object.keys(signed.feed.platforms), ['windows-x86_64'])
  assert.equal(signed.feed.platforms['windows-x86_64'].signature, 'SIG')
  assert.equal(signed.feed.minOs.windows, '10.0.17763')
  const noSha = localFeed('stable', frag({ url, format: 'nsis' }))
  assert.equal(noSha.feed, null)
  assert.match(noSha.why, /windows-x86_64 has no sha256/)
  const blankSig = localFeed('stable', frag({ url, sha256: 'a'.repeat(64), signature: '', format: 'nsis' }))
  assert.equal(blankSig.feed, null)
  assert.match(blankSig.why, /empty signature/)
})

test('the public key is compiled in only when the package will be signed', () => {
  assert.deepEqual(buildKeyEnv('stable', { ORRERY_UPDATER_PUBKEY_STABLE: 'p', ORRERY_UPDATER_KEY: 'k' }), { ORRERY_UPDATER_PUBKEY_STABLE: 'p' })
  assert.deepEqual(buildKeyEnv('stable', { ORRERY_UPDATER_PUBKEY_STABLE: 'p' }), { ORRERY_UPDATER_PUBKEY_STABLE: '' })
  assert.deepEqual(buildKeyEnv('preview', { ORRERY_UPDATER_PUBKEY: 'p' }), { ORRERY_UPDATER_PUBKEY_PREVIEW: '' })
  assert.deepEqual(buildKeyEnv('preview', {}), { ORRERY_UPDATER_PUBKEY_PREVIEW: '' })
})

test('platform entry carries sha256 always and signature only when signed', () => {
  assert.deepEqual(platformEntry('u', 'h', '', 'dmg'), { url: 'u', sha256: 'h', format: 'dmg' })
  assert.deepEqual(platformEntry('u', 'h', 'S', 'nsis'), { url: 'u', signature: 'S', sha256: 'h', format: 'nsis' })
})

test('cargo-packager is pinned to the version the NSIS template was copied from', () => {
  assert.equal(packagerVersionOk(`cargo-packager ${PACKAGER_VERSION}\n`), true)
  assert.equal(packagerVersionOk('cargo-packager 0.11.9'), false)
  assert.equal(packagerVersionOk('error: no such command: `packager`'), false)
  const ci = readFileSync(path.join(ROOT, '.github', 'workflows', 'desktop.yml'), 'utf8')
  assert.match(ci, new RegExp(`cargo install cargo-packager --version ${PACKAGER_VERSION.replace(/\./g, '\\.')} --locked`))
})

test('installer template includes the hooks and calls every hook', () => {
  const nsi = readFileSync(path.join(ROOT, 'apps', 'win', 'nsis', 'installer.nsi'), 'utf8')
  const out = renderInstaller(nsi, 'D:/b/hooks.stable.nsh')
  assert.match(out, /^!include "D:\\b\\hooks\.stable\.nsh"$/m)
  assert.doesNotMatch(out, /@[A-Z_]+@/)
  assert.doesNotMatch(nsi, /^\s*;/m)
  for (const m of ['ORRERY_ONINIT', 'ORRERY_SKIP_REINSTALL_PAGE', 'NSIS_HOOK_PREINSTALL', 'NSIS_HOOK_POSTINSTALL', 'NSIS_HOOK_PREUNINSTALL', 'NSIS_HOOK_POSTUNINSTALL']) {
    assert.equal(nsi.split(`!insertmacro ${m}`).length, 2, m)
  }
  const onInit = nsi.slice(nsi.indexOf('Function .onInit'), nsi.indexOf('FunctionEnd', nsi.indexOf('Function .onInit')))
  assert.ok(onInit.indexOf('RestorePreviousInstallLocation') < onInit.indexOf('ORRERY_ONINIT'))
  const page = nsi.slice(nsi.indexOf('Function PageReinstall'), nsi.indexOf('wix_loop:'))
  assert.match(page, /ORRERY_SKIP_REINSTALL_PAGE/)
  const install = nsi.slice(nsi.indexOf('Section Install'), nsi.indexOf('SectionEnd', nsi.indexOf('Section Install')))
  assert.ok(install.indexOf('NSIS_HOOK_PREINSTALL') < install.indexOf('CheckIfAppIsRunning'))
  assert.ok(install.indexOf('CheckIfAppIsRunning') < install.indexOf('File "${MAINBINARYSRCPATH}"'))
  assert.ok(install.indexOf('NSIS_HOOK_POSTINSTALL') > install.indexOf('WriteUninstaller'))
})

test('installer template: same shortcut, uninstall key and install dir as Tauri 4.x, scheme only on stable', () => {
  const nsi = readFileSync(path.join(ROOT, 'apps', 'win', 'nsis', 'installer.nsi'), 'utf8')
  assert.match(nsi, /^!define UNINSTKEY "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\\$\{PRODUCTNAME\}"$/m)
  assert.match(nsi, /^!define MANUPRODUCTKEY "Software\\\$\{MANUFACTURER\}\\\$\{PRODUCTNAME\}"$/m)
  assert.match(nsi, /StrCpy \$INSTDIR "\$LOCALAPPDATA\\\$\{PRODUCTNAME\}"/)
  assert.match(nsi, /CreateShortcut "\$SMPROGRAMS\\\$\{PRODUCTNAME\}\.lnk"/)
  assert.doesNotMatch(nsi, /MUI_PAGE_STARTMENU|AppStartMenuFolder/)
  const scheme = nsi.slice(nsi.indexOf('!if "${ORRERY_CHANNEL}" == "stable"'), nsi.indexOf('WriteUninstaller'))
  assert.match(scheme, /\{\{#each deep_link_protocols/)
  assert.match(scheme, /!endif/)
  const un = nsi.slice(nsi.indexOf('Section Uninstall'))
  assert.match(un, /\$\{If\} \$R7 == "\$\\"\$INSTDIR\\\$\{MAINBINARYNAME\}\.exe\$\\" \$\\"%1\$\\""/)
  assert.doesNotMatch(un, /!if \$R7/)
  assert.doesNotMatch(nsi, /^Var PassiveMode$/m)
})

test('hooks: Tauri 4.x is found by version, removed silently with /UPDATE and a 60 s deadline', () => {
  const hooks = readFileSync(path.join(ROOT, 'apps', 'win', 'nsis', 'hooks.nsh'), 'utf8')
  assert.match(hooks, /!define \/ifndef ORRERY_LEGACY_KEY_A "Orrery"/)
  assert.match(hooks, /!define \/ifndef ORRERY_LEGACY_KEY_B "dev\.ccm\.monitor"/)
  assert.match(hooks, /!define \/ifndef ORRERY_NATIVE_MAJOR 5/)
  assert.match(hooks, /!define \/ifndef ORRERY_LEGACY_WAIT_MS 60000/)
  assert.match(hooks, /!define \/ifndef ORRERY_PROC_NAMES "'orrery\.exe','orrery-core\.exe','orrery-bridge\.exe'"/)
  assert.match(hooks, /StrCpy \$OrreryCmd '"\$OrreryLegacyUninst" \/S \/UPDATE _\?=\$OrreryLegacyDir'/)
  assert.match(hooks, /WaitForSingleObject\(p r3, i \$\{ORRERY_LEGACY_WAIT_MS\}\)/)
  assert.match(hooks, /TerminateProcess/)
  assert.match(hooks, /\$1 == "\$2\\uninstall\.exe"/)
  assert.match(hooks, /\$3 < \$\{ORRERY_NATIVE_MAJOR\}/)
  assert.match(hooks, /\/SD IDOK IDOK orrery_close_ok/)
  assert.match(hooks, /ExecutablePath\.StartsWith\(\$\$d/)
  assert.match(hooks, /\$\$d\.Length -lt 4\) \{ exit 250 \}/)
  assert.doesNotMatch(hooks, /ccm\\\*|DeleteRegKey HKCU "Software\\Classes\\agent-monitor"|Orrery Win Dev/)
  assert.deepEqual(hooks.match(/RMDir \/r[^\r\n]*/gi), ['RMDir /r "$0\\web"'])
  const left = hooks.slice(hooks.indexOf('Function OrreryRemoveTauriLeftovers'), hooks.indexOf('FunctionEnd', hooks.indexOf('Function OrreryRemoveTauriLeftovers')))
  assert.match(left, /\$\{AndIf\} \$0 == \$OrreryLegacyDir/)
  assert.match(left, /IntOp \$2 \$1 & 0x410\r?\n\s+\$\{If\} \$2 = 0x10/)
  const rm = hooks.slice(hooks.indexOf('Function OrreryRemoveLegacy'), hooks.indexOf('FunctionEnd', hooks.indexOf('Function OrreryRemoveLegacy')))
  assert.match(rm, /\$OrreryExit == "0"[\s\S]*Call OrreryRemoveTauriLeftovers[\s\S]*\$\{Else\}/)
  assert.doesNotMatch(hooks, /[^\x09\x0a\x0d\x20-\x7e]/)
  const pre = hooks.slice(hooks.indexOf('!macro NSIS_HOOK_PREINSTALL'), hooks.indexOf('!macroend', hooks.indexOf('!macro NSIS_HOOK_PREINSTALL')))
  const order = ['Call OrreryCloseRunning', 'Call OrreryRemoveLegacy', 'Call OrreryRemoveElectron', 'SetOutPath $INSTDIR'].map((s) => pre.indexOf(s))
  assert.ok(order.every((n, i) => n > 0 && (i === 0 || n > order[i - 1])), JSON.stringify(order))
})

test('hooks: autostart survives the Tauri uninstall and points at the native exe', () => {
  const hooks = readFileSync(path.join(ROOT, 'apps', 'win', 'nsis', 'hooks.nsh'), 'utf8')
  const init = hooks.slice(hooks.indexOf('!macro ORRERY_ONINIT'), hooks.indexOf('!macroend', hooks.indexOf('!macro ORRERY_ONINIT')))
  assert.match(init, /ReadRegStr \$OrreryRunBefore HKCU "\$\{ORRERY_RUN_KEY\}" "\$\{ORRERY_AUTOSTART_NAME\}"/)
  assert.match(init, /--updated/)
  const post = hooks.slice(hooks.indexOf('!macro NSIS_HOOK_POSTINSTALL'), hooks.indexOf('!macroend', hooks.indexOf('!macro NSIS_HOOK_POSTINSTALL')))
  assert.match(post, /\$OrreryLegacyDir != ""\n\s+StrCpy \$R0 '"\$INSTDIR\\\$\{MAINBINARYNAME\}\.exe" --hidden'/)
  const un = hooks.slice(hooks.indexOf('!macro NSIS_HOOK_POSTUNINSTALL'))
  assert.match(un, /'\$INSTDIR\\\$\{MAINBINARYNAME\}\.exe --hidden'/)
})

test('the archive step gives Xcode the same channel and keys as the core step', () => {
  const saved = { ...process.env }
  Object.assign(process.env, { ORRERY_UPDATER_PUBKEY_PREVIEW: 'pub', ORRERY_UPDATER_KEY: 'secret' })
  try {
    const { steps } = plan({ os: 'mac', channel: 'preview', previewN: 1, archs: MAC_ARCHS, dry: true }, '4.1.1')
    const core = steps.find((s) => s.id === 'core')
    for (const s of steps.filter((x) => x.id === 'archive')) {
      assert.equal(s.env.ORRERY_CHANNEL, core.env.ORRERY_CHANNEL)
      assert.equal(s.env.ORRERY_UPDATER_PUBKEY_PREVIEW, 'pub')
      assert.ok(s.args.includes('ORRERY_CHANNEL=preview') && s.args.includes('ORRERY_UPDATER_PUBKEY_PREVIEW=pub'))
      assert.ok(!s.args.some((a) => a.includes('secret')))
    }
  } finally {
    for (const k of ['ORRERY_UPDATER_PUBKEY_PREVIEW', 'ORRERY_UPDATER_KEY']) {
      if (saved[k] === undefined) delete process.env[k]
      else process.env[k] = saved[k]
    }
  }
})

test('release tools never see the e2e switch', () => {
  const env = toolEnv({ ORRERY_CHANNEL: 'stable' }, { ORRERY_E2E: '1', PATH: '/bin', HOME: '/h' })
  assert.equal('ORRERY_E2E' in env, false)
  assert.equal(env.ORRERY_CHANNEL, 'stable')
  assert.equal(env.HOME, '/h')
})

test('a busy disk image command is retried, other steps run once', () => {
  const waits = []
  const wait = (ms) => waits.push(ms)
  let n = 0
  assert.equal(retry(() => { n += 1; if (n < 3) throw new Error('Resource busy'); return n }, { delayMs: 10, wait }), 3)
  assert.deepEqual(waits, [10, 20])
  let once = 0
  assert.throws(() => retry(() => { once += 1; throw new Error('no') }, { tries: 1, wait }), /no/)
  assert.equal(once, 1)
  const { steps } = plan(parseArgs(['--mac', '--stable', '--dry'], {}, 'darwin'))
  assert.ok(steps.filter((s) => s.id === 'hdiutil-create').every((s) => s.tries === 5))
  assert.ok(steps.filter((s) => s.id !== 'hdiutil-create').every((s) => s.tries === undefined))
})
