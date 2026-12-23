import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { dmgName, installerName } from './dist-native.mjs'
import { PICKERS, REPO_URL, checkAssets, mergeFragments, nativeName, sha256Text, sourceParity, tagVersion, verifyFeed } from './release-assets-check.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const PICK_RS = 'apps/core/crates/core-desk/src/update/pick.rs'
const SHA = 'a'.repeat(64)

const stableAssets = (v = '5.0.0') => [
  { name: installerName('stable', v) },
  { name: dmgName('stable', v, 'arm64') },
  { name: dmgName('stable', v, 'x64') },
  { name: `Orrery-Remote-${v}.apk` },
]

const previewAssets = (v = '5.0.0-preview.2') => [
  { name: installerName('preview', v) },
  { name: dmgName('preview', v, 'arm64') },
  { name: dmgName('preview', v, 'x64') },
]

test('stable release: 4.0 and 4.1 pick nothing, HEAD reaches the native asset', () => {
  const res = checkAssets(stableAssets(), { version: '5.0.0', channel: 'stable' })
  assert.deepEqual(res.errors, [])
  const by = (picker, kind, arch) => res.picks.find((p) => p.picker === picker && p.kind === kind && p.arch === arch).name
  for (const old of ['v4.0.0', 'v4.1.0']) {
    assert.equal(by(old, 'nsis', 'x64'), null)
    assert.equal(by(old, 'mac', 'arm64'), null)
    assert.equal(by(old, 'mac', 'x64'), null)
  }
  assert.equal(by('HEAD', 'nsis', 'x64'), 'Orrery_Setup_5.0.0.exe')
  assert.equal(by('HEAD', 'mac', 'arm64'), 'Orrery_5.0.0_arm64.dmg')
  assert.equal(by('HEAD', 'mac', 'x64'), 'Orrery_5.0.0_x64.dmg')
})

test('stable release without the native installer is rejected', () => {
  const res = checkAssets(stableAssets().slice(1), { version: '5.0.0', channel: 'stable' })
  assert.ok(res.errors.some((e) => e.includes('missing asset Orrery_Setup_5.0.0.exe')))
})

test('a 4.x style asset in any release is rejected', () => {
  const res = checkAssets([...stableAssets(), { name: 'Orrery-Setup-4.2.3.exe' }], { version: '5.0.0', channel: 'stable' })
  assert.ok(res.errors.some((e) => e.includes('matches a 4.x regex')))
  const pre = checkAssets([...previewAssets(), { name: 'Orrery-Setup-4.2.3.exe' }], { version: '5.0.0-preview.2', channel: 'preview' })
  assert.ok(pre.errors.some((e) => e.includes('matches a 4.x regex')))
})

test('the Windows installer under its 4.x name is allowed only as the same bytes', () => {
  const sha = 'a'.repeat(64)
  const native = stableAssets().map((a) => ({ ...a, digest: `sha256:${a.name.endsWith('.exe') ? sha : 'b'.repeat(64)}` }))
  const withAlias = (digest) => checkAssets([...native, { name: 'Orrery-Setup-5.0.0.exe', digest }], { version: '5.0.0', channel: 'stable' })
  const good = withAlias(`sha256:${sha}`)
  assert.deepEqual(good.errors, [])
  const picked = (id, kind) => good.picks.filter((p) => p.picker === id && p.kind === kind).map((p) => p.name)
  assert.deepEqual(picked('v4.1.0', 'nsis'), ['Orrery-Setup-5.0.0.exe'])
  assert.deepEqual(picked('v4.1.0', 'mac'), [null, null])
  assert.deepEqual(picked('HEAD', 'nsis'), ['Orrery_Setup_5.0.0.exe'])
  assert.ok(!withAlias(`sha256:${'c'.repeat(64)}`).ok)
  assert.ok(!withAlias(undefined).ok)
})

test('preview release: no 4.x picker, no legacy regex match', () => {
  const res = checkAssets(previewAssets(), { version: '5.0.0-preview.2', channel: 'preview' })
  assert.deepEqual(res.errors, [])
  assert.ok(res.picks.every((p) => p.name === null))
})

test('a Preview asset named like 4.x is caught', () => {
  const bad = [...previewAssets(), { name: 'Orrery-Preview-Setup-5.0.0-preview.2.exe' }, { name: 'Orrery-Preview-arm64.dmg' }]
  const res = checkAssets(bad, { version: '5.0.0-preview.2', channel: 'preview' })
  assert.ok(res.errors.some((e) => e.includes('Preview asset matches a 4.x regex')))
  const stable = checkAssets([...stableAssets(), { name: 'Orrery_Preview_Setup_5.0.0-preview.1.exe' }], { version: '5.0.0', channel: 'stable' })
  assert.ok(stable.errors.some((e) => e.includes('Preview asset in a stable release')))
})

test('x86_64 label, bad digest, missing digest when required', () => {
  const res = checkAssets([...stableAssets(), { name: 'Orrery_5.0.0_x86_64.dmg' }], { version: '5.0.0', channel: 'stable' })
  assert.ok(res.errors.some((e) => e.includes('x64, not x86_64')))
  const dig = checkAssets([{ name: installerName('stable', '5.0.0'), digest: 'sha256:zz' }], { version: '5.0.0', channel: 'stable' })
  assert.ok(dig.errors.some((e) => e.includes('not sha256 hex')))
  const req = checkAssets(stableAssets(), { version: '5.0.0', channel: 'stable', requireDigest: true })
  assert.ok(req.errors.some((e) => e.includes('no sha256 digest')))
})

test('version and channel must agree', () => {
  assert.ok(checkAssets(stableAssets('5.0.0-preview.1'), { version: '5.0.0-preview.1', channel: 'stable' }).errors.some((e) => e.includes('must not carry a preview version')))
  assert.ok(checkAssets(previewAssets('5.0.0'), { version: '5.0.0', channel: 'preview' }).errors.some((e) => e.includes('needs a -preview.N version')))
  assert.throws(() => checkAssets([], { version: '5.0.0', channel: 'tauri' }))
})

test('release below 5 keeps the exact legacy names for every picker', () => {
  const list = [{ name: 'Orrery-Setup-4.2.3.exe' }, { name: 'Orrery-4.2.3-arm64.dmg' }, { name: 'Orrery-4.2.3-x64.dmg' }]
  for (const p of PICKERS) {
    assert.equal(p.pick(list, '4.2.3', 'nsis', 'x64').name, 'Orrery-Setup-4.2.3.exe')
    assert.equal(p.pick(list, '4.2.3', 'mac', 'x64').name, 'Orrery-4.2.3-x64.dmg')
  }
})

test('native names match dist-native and host picker', () => {
  assert.equal(nativeName('5.0.0', 'nsis', 'x64'), installerName('stable', '5.0.0'))
  assert.equal(nativeName('5.0.0', 'mac', 'arm64'), dmgName('stable', '5.0.0', 'arm64'))
  assert.equal(nativeName('5.0.0', 'mac', 'ia32'), null)
})

test('tag version', () => {
  assert.equal(tagVersion('v5.0.0'), '5.0.0')
  assert.equal(tagVersion('preview-v5.0.0-preview.12'), '5.0.0-preview.12')
  assert.throws(() => tagVersion('feed-stable'))
  assert.throws(() => tagVersion('v5.0'))
})

const fragment = (channel, version, key, name, tag, extra = {}) => ({
  file: `latest.${channel}.${key === 'windows-x86_64' ? 'windows' : key === 'darwin-aarch64' ? 'arm64' : 'x64'}.json`,
  data: {
    version,
    minOs: key.startsWith('windows') ? '10.0' : '15.0',
    pub_date: '2026-12-16T00:00:00.000Z',
    notes: '',
    platforms: { [key]: { url: `${REPO_URL}/releases/download/${tag}/${encodeURIComponent(name)}`, signature: 'sig', sha256: SHA, format: 'nsis', ...extra } },
  },
})

const stableFrags = () => [
  fragment('stable', '5.0.0', 'windows-x86_64', 'Orrery_Setup_5.0.0.exe', 'v5.0.0'),
  fragment('stable', '5.0.0', 'darwin-aarch64', 'Orrery_5.0.0_arm64.dmg', 'v5.0.0'),
  fragment('stable', '5.0.0', 'darwin-x86_64', 'Orrery_5.0.0_x64.dmg', 'v5.0.0'),
]

test('merge fragments into latest.json', () => {
  const feed = mergeFragments(stableFrags(), { channel: 'stable', notes: 'n', now: new Date('2026-12-16T00:00:00Z') })
  assert.equal(feed.version, '5.0.0')
  assert.deepEqual(feed.minOs, { windows: '10.0.17763', macos: '15.0' })
  assert.deepEqual(Object.keys(feed.platforms), ['windows-x86_64', 'darwin-aarch64', 'darwin-x86_64'])
  assert.equal(feed.pubDate, '2026-12-16T00:00:00.000Z')
  assert.equal(feed.notes, 'n')
})

test('merge and verify-feed accept unsigned entries that carry sha256', () => {
  const unsigned = stableFrags()
  for (const f of unsigned) for (const e of Object.values(f.data.platforms)) delete e.signature
  const feed = mergeFragments(unsigned, { channel: 'stable' })
  assert.equal(Object.values(feed.platforms).some((e) => 'signature' in e), false)
  assert.deepEqual(verifyFeed(feed, releaseWithDigests(stableAssets()), { channel: 'stable', tag: 'v5.0.0' }).errors, [])
  const noSha = stableFrags()
  delete noSha[0].data.platforms['windows-x86_64'].signature
  delete noSha[0].data.platforms['windows-x86_64'].sha256
  assert.throws(() => mergeFragments(noSha, { channel: 'stable' }), /windows-x86_64 has no sha256/)
  const blank = { ...feed, platforms: { ...feed.platforms, 'windows-x86_64': { ...feed.platforms['windows-x86_64'], signature: '' } } }
  assert.ok(verifyFeed(blank, releaseWithDigests(stableAssets()), { channel: 'stable', tag: 'v5.0.0' }).errors.some((e) => e.includes('empty signature')))
})

test('merge rejects partial, mixed versions, wrong channel, empty signature, duplicates', () => {
  assert.throws(() => mergeFragments(stableFrags().slice(1), { channel: 'stable' }), /missing platform windows-x86_64/)
  assert.equal(Object.keys(mergeFragments(stableFrags().slice(1), { channel: 'stable', allowPartial: true }).platforms).length, 2)
  const mixed = stableFrags()
  mixed[1].data.version = '5.0.1'
  assert.throws(() => mergeFragments(mixed, { channel: 'stable' }), /versions/)
  assert.throws(() => mergeFragments(stableFrags(), { channel: 'preview' }), /not for channel preview/)
  const unsigned = stableFrags()
  unsigned[0].data.platforms['windows-x86_64'].signature = ''
  assert.throws(() => mergeFragments(unsigned, { channel: 'stable' }), /empty signature/)
  const dup = [...stableFrags(), { ...stableFrags()[0], file: 'latest.stable.windows2.json' }]
  assert.throws(() => mergeFragments(dup, { channel: 'stable' }), /twice/)
})

const releaseWithDigests = (assets) => assets.map((a) => ({ ...a, digest: `sha256:${SHA}` }))

test('verify-feed checks url, asset presence, digest and channel naming', () => {
  const feed = mergeFragments(stableFrags(), { channel: 'stable' })
  const assets = releaseWithDigests(stableAssets())
  assert.deepEqual(verifyFeed(feed, assets, { channel: 'stable', tag: 'v5.0.0' }).errors, [])
  assert.ok(verifyFeed(feed, assets, { channel: 'stable', tag: 'v5.0.1' }).errors.some((e) => e.includes('url must start with')))
  const wrong = assets.map((a) => (a.name.endsWith('.exe') && a.name.startsWith('Orrery_') ? { ...a, digest: `sha256:${'b'.repeat(64)}` } : a))
  assert.ok(verifyFeed(feed, wrong, { channel: 'stable', tag: 'v5.0.0' }).errors.some((e) => e.includes('differs from the release digest')))
  const none = stableAssets().filter((a) => !a.name.startsWith('Orrery_Setup'))
  assert.ok(verifyFeed(feed, releaseWithDigests(none), { channel: 'stable', tag: 'v5.0.0' }).errors.some((e) => e.includes('is not an asset')))
  assert.ok(verifyFeed(feed, stableAssets(), { channel: 'stable', tag: 'v5.0.0' }).errors.some((e) => e.includes('no digest')))
  assert.ok(verifyFeed(feed, assets, { channel: 'preview', tag: 'v5.0.0' }).errors.some((e) => e.includes('preview feed points at')))
})

test('verify-feed hashes downloaded files', () => {
  const dir = mkdtempSync(path.join(tmpdir(), 'rac-'))
  try {
    const body = 'installer bytes'
    writeFileSync(path.join(dir, 'Orrery_Setup_5.0.0.exe'), body)
    const feed = { version: '5.0.0', minOs: { windows: '10.0.17763', macos: '15.0' }, platforms: { 'windows-x86_64': { url: `${REPO_URL}/releases/download/v5.0.0/Orrery_Setup_5.0.0.exe`, signature: 's', sha256: sha256Text(body) } } }
    const assets = [{ name: 'Orrery_Setup_5.0.0.exe', digest: `sha256:${sha256Text(body)}` }]
    assert.deepEqual(verifyFeed(feed, assets, { channel: 'stable', tag: 'v5.0.0', filesDir: dir }).errors, [])
    writeFileSync(path.join(dir, 'Orrery_Setup_5.0.0.exe'), 'tampered')
    assert.ok(verifyFeed(feed, assets, { channel: 'stable', tag: 'v5.0.0', filesDir: dir }).errors.some((e) => e.includes('downloaded')))
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test('preview feed accepts Preview assets only', () => {
  const frags = [
    fragment('preview', '5.0.0-preview.2', 'windows-x86_64', 'Orrery_Preview_Setup_5.0.0-preview.2.exe', 'preview-v5.0.0-preview.2'),
    fragment('preview', '5.0.0-preview.2', 'darwin-aarch64', 'Orrery_Preview_5.0.0-preview.2_arm64.dmg', 'preview-v5.0.0-preview.2'),
    fragment('preview', '5.0.0-preview.2', 'darwin-x86_64', 'Orrery_Preview_5.0.0-preview.2_x64.dmg', 'preview-v5.0.0-preview.2'),
  ]
  const feed = mergeFragments(frags, { channel: 'preview' })
  const assets = releaseWithDigests(previewAssets())
  assert.deepEqual(verifyFeed(feed, assets, { channel: 'preview', tag: 'preview-v5.0.0-preview.2' }).errors, [])
})

function gitShow(rev) {
  try {
    const spec = rev === 'HEAD' ? null : `${rev}:${PICK_RS}`
    if (!spec) return readFileSync(path.join(ROOT, PICK_RS), 'utf8')
    return execFileSync('git', ['show', spec], { cwd: ROOT, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] })
  } catch {
    return null
  }
}

test('JS pickers still mirror pick.rs of v4.0.0, v4.1.0 and HEAD', () => {
  assert.deepEqual(sourceParity(gitShow), [])
  assert.ok(sourceParity((rev) => (rev === 'HEAD' ? 'fn x() {}' : null)).length > 0)
  assert.ok(sourceParity((rev) => (rev === 'v4.0.0' ? 'Orrery_Setup_' : null)).length > 0)
})
