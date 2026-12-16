import { createHash } from 'node:crypto'
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const REPO_URL = 'https://github.com/JLSoft-Together/Orrery'
export const PLATFORM_KEYS = ['windows-x86_64', 'darwin-aarch64', 'darwin-x86_64']
export const MIN_OS = { windows: '10.0.17763', macos: '15.0' }

export const LEGACY_PATTERNS = {
  nsis: String.raw`^Orrery-Setup-[A-Za-z0-9_.-]+\.exe$`,
  portable: String.raw`^Orrery-Portable-[A-Za-z0-9_.-]+\.exe$`,
  mac: (arch) => String.raw`^Orrery-[A-Za-z0-9_.-]+-${arch}\.dmg$`,
}

export const BRIDGE_NSIS = /^Orrery-Setup-4\.2\.(\d+)\.exe$/
export const BRIDGE_DMG = /^Orrery-4\.2\.(\d+)-(arm64|x64)\.dmg$/

export const KINDS = [
  { kind: 'nsis', arch: 'x64', os: 'win', platform: 'windows-x86_64' },
  { kind: 'mac', arch: 'arm64', os: 'mac', platform: 'darwin-aarch64' },
  { kind: 'mac', arch: 'x64', os: 'mac', platform: 'darwin-x86_64' },
]

export function major(version) {
  const m = /^(\d+)\./.exec(version)
  return m ? Number(m[1]) : 0
}

function legacyRegex(kind, arch) {
  if (kind === 'nsis') return new RegExp(LEGACY_PATTERNS.nsis, 'i')
  if (kind === 'portable') return new RegExp(LEGACY_PATTERNS.portable, 'i')
  if (kind === 'mac' && (arch === 'arm64' || arch === 'x64')) return new RegExp(LEGACY_PATTERNS.mac(arch), 'i')
  return null
}

function legacyExact(kind, arch, version) {
  if (kind === 'nsis') return `Orrery-Setup-${version}.exe`
  if (kind === 'portable') return `Orrery-Portable-${version}.exe`
  return `Orrery-${version}-${arch}.dmg`
}

function pickLoose(assets, version, kind, arch) {
  const re = legacyRegex(kind, arch)
  if (!re) return null
  const exact = legacyExact(kind, arch, version)
  return assets.find((a) => a.name === exact) ?? assets.find((a) => re.test(a.name)) ?? null
}

export function nativeName(version, kind, arch) {
  if (kind === 'nsis') return `Orrery_Setup_${version}.exe`
  if (kind === 'mac' && (arch === 'arm64' || arch === 'x64')) return `Orrery_${version}_${arch}.dmg`
  return null
}

function pickNative(assets, version, kind, arch) {
  const re = legacyRegex(kind, arch)
  if (!re) return null
  const exact = legacyExact(kind, arch, version)
  if (major(version) >= 5) {
    const n = nativeName(version, kind, arch)
    return (n && assets.find((a) => a.name === n)) ?? assets.find((a) => a.name === exact) ?? null
  }
  return assets.find((a) => a.name === exact) ?? assets.find((a) => re.test(a.name)) ?? null
}

export const PICKERS = [
  { id: 'v4.0.0', pick: pickLoose, native: false },
  { id: 'v4.1.0', pick: pickLoose, native: false },
  { id: 'v4.2.N', pick: pickNative, native: true },
  { id: 'HEAD', pick: pickNative, native: true },
]

export function sourceParity(readSource) {
  const errors = []
  const needLegacy = [LEGACY_PATTERNS.nsis, LEGACY_PATTERNS.portable, LEGACY_PATTERNS.mac('{}')]
  for (const tag of ['v4.0.0', 'v4.1.0']) {
    const text = readSource(tag)
    if (text == null) continue
    for (const p of needLegacy) {
      if (!text.includes(p)) errors.push(`${tag}: pick.rs no longer contains ${p}`)
    }
    if (text.includes('Orrery_Setup_')) errors.push(`${tag}: pick.rs unexpectedly knows the native names`)
  }
  const head = readSource('HEAD')
  if (head != null) {
    for (const needle of ['Orrery_Setup_{version}.exe', 'Orrery_{version}_{arch}.dmg', 'major(version) >= 5']) {
      if (!head.includes(needle)) errors.push(`HEAD: pick.rs no longer contains ${needle}`)
    }
  }
  return errors
}

export function normalizeAsset(raw) {
  const digest = typeof raw.digest === 'string' ? raw.digest : raw.sha256 ? `sha256:${raw.sha256}` : null
  return { name: raw.name, size: raw.size ?? null, url: raw.url ?? null, digest, sha256: digest ? digest.replace(/^sha256:/, '').toLowerCase() : null }
}

export function sha256Text(text) {
  return createHash('sha256').update(text).digest('hex')
}

export function sha256File(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex')
}

export function assetsFromDir(dir) {
  return readdirSync(dir)
    .filter((n) => /\.(exe|dmg|apk)$/i.test(n))
    .sort()
    .map((name) => {
      const file = path.join(dir, name)
      return normalizeAsset({ name, size: statSync(file).size, sha256: sha256File(file) })
    })
}

export function fragmentsFromDir(dir) {
  return readdirSync(dir)
    .filter((n) => /^latest\.(preview|stable)\.[A-Za-z0-9_-]+\.json$/.test(n))
    .sort()
    .map((n) => ({ file: n, data: JSON.parse(readFileSync(path.join(dir, n), 'utf8')) }))
}

export function versionFromFragments(frags) {
  const set = new Set(frags.map((f) => f.data.version))
  if (set.size !== 1) throw new Error(`fragments carry ${set.size} versions: ${[...set].join(', ') || 'none'}`)
  return [...set][0]
}

export function tagVersion(tag) {
  const m = /^(?:preview-)?v(\d+\.\d+\.\d+(?:-preview\.\d+)?)$/.exec(tag)
  if (!m) throw new Error(`tag ${tag} is not v<version> or preview-v<version>`)
  return m[1]
}

export function expectedNames(channel, version) {
  const stem = channel === 'preview' ? 'Orrery_Preview' : 'Orrery'
  return {
    nsis: { x64: `${stem}_Setup_${version}.exe` },
    mac: { arm64: `${stem}_${version}_arm64.dmg`, x64: `${stem}_${version}_x64.dmg` },
  }
}

function nameFor(channel, version, kind, arch) {
  const n = expectedNames(channel, version)
  return kind === 'nsis' ? n.nsis.x64 : n.mac[arch]
}

export function checkAssets(rawAssets, { version, channel, only = 'all', requireDigest = false }) {
  const errors = []
  const assets = rawAssets.map(normalizeAsset)
  if (channel !== 'stable' && channel !== 'preview') throw new Error(`channel must be stable or preview, got "${channel}"`)
  if (major(version) < 5) errors.push(`version ${version} is below 5: native channels start at 5.0.0`)
  const isPre = /-preview\.\d+$/.test(version)
  if (channel === 'preview' && !isPre) errors.push(`preview channel needs a -preview.N version, got ${version}`)
  if (channel === 'stable' && isPre) errors.push(`stable channel must not carry a preview version, got ${version}`)

  const legacyHits = (name) => KINDS.some((k) => legacyRegex(k.kind, k.arch).test(name)) || legacyRegex('portable').test(name)
  for (const a of assets) {
    if (/preview/i.test(a.name) && legacyHits(a.name)) errors.push(`${a.name}: Preview asset matches a 4.x regex`)
    if (/x86_64/i.test(a.name) && /\.dmg$/i.test(a.name)) errors.push(`${a.name}: mac arch label must be x64, not x86_64`)
    if (requireDigest && !a.sha256) errors.push(`${a.name}: no sha256 digest`)
    if (a.sha256 && !/^[0-9a-f]{64}$/.test(a.sha256)) errors.push(`${a.name}: digest is not sha256 hex`)
    if (channel === 'stable' && /preview/i.test(a.name)) errors.push(`${a.name}: Preview asset in a stable release`)
    if (channel === 'preview' && /\.(exe|dmg)$/i.test(a.name) && !/preview/i.test(a.name)) errors.push(`${a.name}: installer in a preview release without Preview in its name`)
  }

  const bridges = assets.filter((a) => BRIDGE_NSIS.test(a.name) || BRIDGE_DMG.test(a.name))
  const bridgeN = new Set(bridges.map((a) => (BRIDGE_NSIS.exec(a.name) ?? BRIDGE_DMG.exec(a.name))[1]))
  if (bridgeN.size > 1) errors.push(`bridge assets mix 4.2 patches: ${[...bridgeN].join(', ')}`)
  const looseOthers = assets.filter((a) => legacyHits(a.name) && !bridges.includes(a))
  for (const a of looseOthers) errors.push(`${a.name}: matches a 4.x regex but is not a 4.2.N bridge asset`)
  if (channel === 'preview' && bridges.length) errors.push(`preview release must not carry bridge assets (${bridges.map((b) => b.name).join(', ')})`)

  const wanted = KINDS.filter((k) => only === 'all' || k.os === only)
  const picks = []
  for (const k of wanted) {
    const native = nameFor(channel, version, k.kind, k.arch)
    if (!assets.some((a) => a.name === native)) errors.push(`missing asset ${native}`)
    if (channel === 'stable' && !bridges.some((a) => (k.kind === 'nsis' ? BRIDGE_NSIS.test(a.name) : BRIDGE_DMG.exec(a.name)?.[2] === k.arch))) {
      errors.push(`missing 4.2.N bridge asset for ${k.kind} ${k.arch}`)
    }
    for (const p of PICKERS) {
      const got = p.pick(assets, version, k.kind, k.arch)
      picks.push({ picker: p.id, kind: k.kind, arch: k.arch, name: got?.name ?? null })
      if (got && /preview/i.test(got.name)) errors.push(`${p.id} ${k.kind}/${k.arch} picked a Preview asset: ${got.name}`)
      if (channel === 'preview') {
        if (got) errors.push(`${p.id} ${k.kind}/${k.arch} picked ${got.name} from a preview release`)
        continue
      }
      if (p.native) {
        if (got?.name !== native) errors.push(`${p.id} ${k.kind}/${k.arch} must pick ${native}, got ${got?.name ?? 'nothing'}`)
      } else {
        const ok = got && (k.kind === 'nsis' ? BRIDGE_NSIS.test(got.name) : BRIDGE_DMG.exec(got.name)?.[2] === k.arch)
        if (!ok) errors.push(`${p.id} ${k.kind}/${k.arch} must pick only the 4.2.N bridge asset, got ${got?.name ?? 'nothing'}`)
      }
    }
  }
  return { ok: errors.length === 0, errors, picks }
}

export function mergeFragments(frags, { channel, notes = '', allowPartial = false, now = new Date() }) {
  const errors = []
  if (!frags.length) throw new Error('no fragments to merge')
  const version = versionFromFragments(frags)
  const platforms = {}
  const minOs = { windows: MIN_OS.windows, macos: MIN_OS.macos }
  for (const { file, data } of frags) {
    if (!/^latest\.(preview|stable)\./.test(file) || file.split('.')[1] !== channel) {
      errors.push(`${file}: fragment is not for channel ${channel}`)
      continue
    }
    for (const [key, entry] of Object.entries(data.platforms ?? {})) {
      if (!PLATFORM_KEYS.includes(key)) errors.push(`${file}: unknown platform ${key}`)
      else if (platforms[key]) errors.push(`${file}: platform ${key} appears twice`)
      else platforms[key] = entry
      if (!entry.signature) errors.push(`${file}: ${key} has no signature`)
      if (!/^[0-9a-f]{64}$/.test(entry.sha256 ?? '')) errors.push(`${file}: ${key} has no sha256`)
    }
    const os = Object.keys(data.platforms ?? {}).some((k) => k.startsWith('windows')) ? 'windows' : 'macos'
    if (typeof data.minOs === 'string' && data.minOs.split('.').length >= 3) minOs[os] = data.minOs
  }
  if (!allowPartial) {
    for (const k of PLATFORM_KEYS) if (!platforms[k]) errors.push(`missing platform ${k}`)
  }
  if (errors.length) throw new Error(errors.join('\n'))
  const ordered = Object.fromEntries(PLATFORM_KEYS.filter((k) => platforms[k]).map((k) => [k, platforms[k]]))
  return { version, minOs, notes, pubDate: now.toISOString(), platforms: ordered }
}

export function verifyFeed(feed, rawAssets, { channel, tag, filesDir = null }) {
  const errors = []
  const assets = rawAssets.map(normalizeAsset)
  if (!feed.version) errors.push('feed has no version')
  if (!feed.minOs?.windows || !feed.minOs?.macos) errors.push('feed has no minOs for windows and macos')
  const entries = Object.entries(feed.platforms ?? {})
  if (!entries.length) errors.push('feed has no platforms')
  for (const [key, e] of entries) {
    const prefix = `${REPO_URL}/releases/download/${tag}/`
    if (!e.url?.startsWith(prefix)) {
      errors.push(`${key}: url must start with ${prefix}`)
      continue
    }
    const name = decodeURIComponent(e.url.slice(prefix.length))
    const asset = assets.find((a) => a.name === name)
    if (!asset) {
      errors.push(`${key}: ${name} is not an asset of ${tag}`)
      continue
    }
    if (channel === 'stable' && /preview/i.test(name)) errors.push(`${key}: stable feed points at a Preview asset`)
    if (channel === 'preview' && !/preview/i.test(name)) errors.push(`${key}: preview feed points at ${name}`)
    if (!e.signature) errors.push(`${key}: no signature`)
    if (!/^[0-9a-f]{64}$/.test(e.sha256 ?? '')) {
      errors.push(`${key}: no sha256`)
      continue
    }
    if (asset.sha256 && asset.sha256 !== e.sha256) errors.push(`${key}: sha256 differs from the release digest of ${name}`)
    if (filesDir) {
      const file = path.join(filesDir, name)
      if (!existsSync(file)) errors.push(`${key}: ${file} not downloaded`)
      else if (sha256File(file) !== e.sha256) errors.push(`${key}: sha256 of the downloaded ${name} differs from the feed`)
    } else if (!asset.sha256) {
      errors.push(`${key}: ${name} has no digest and no local file to hash`)
    }
  }
  return { ok: errors.length === 0, errors }
}

function arg(argv, name, fallback = null) {
  const i = argv.indexOf(name)
  return i >= 0 && i + 1 < argv.length ? argv[i + 1] : fallback
}

function loadAssets(argv) {
  const dir = arg(argv, '--dir')
  if (dir) return assetsFromDir(dir)
  const file = arg(argv, '--assets')
  if (!file) throw new Error('give --assets <gh release view --json assets file> or --dir <folder>')
  const json = JSON.parse(readFileSync(file, 'utf8'))
  return (Array.isArray(json) ? json : json.assets).map(normalizeAsset)
}

function report(res, label) {
  for (const e of res.errors) console.error(`FAIL ${e}`)
  console.log(res.ok ? `ok ${label}` : `${res.errors.length} problem(s) in ${label}`)
  return res.ok ? 0 : 1
}

export function main(argv) {
  const cmd = argv[0]
  const channel = arg(argv, '--channel')
  if (cmd === 'check') {
    const assets = loadAssets(argv)
    let version = arg(argv, '--version')
    if (!version) version = versionFromFragments(fragmentsFromDir(arg(argv, '--dir')))
    const res = checkAssets(assets, { version, channel, only: arg(argv, '--only', 'all'), requireDigest: argv.includes('--require-digest') })
    if (argv.includes('--table')) for (const p of res.picks) console.log(`${p.picker}\t${p.kind}/${p.arch}\t${p.name ?? '-'}`)
    return report(res, `assets ${version} (${channel})`)
  }
  if (cmd === 'merge') {
    const dir = arg(argv, '--dir')
    const notesFile = arg(argv, '--notes-file')
    const feed = mergeFragments(fragmentsFromDir(dir), { channel, notes: notesFile ? readFileSync(notesFile, 'utf8').trim() : '', allowPartial: argv.includes('--allow-partial') })
    writeFileSync(arg(argv, '--out'), `${JSON.stringify(feed, null, 2)}\n`)
    console.log(`ok merged ${feed.version} (${Object.keys(feed.platforms).join(', ')})`)
    return 0
  }
  if (cmd === 'verify-feed') {
    const feed = JSON.parse(readFileSync(arg(argv, '--feed'), 'utf8'))
    const res = verifyFeed(feed, loadAssets(argv), { channel, tag: arg(argv, '--tag'), filesDir: arg(argv, '--files') })
    return report(res, `feed ${feed.version} (${channel})`)
  }
  if (cmd === 'tag-version') {
    console.log(tagVersion(arg(argv, '--tag')))
    return 0
  }
  console.error('usage: release-assets-check.mjs check|merge|verify-feed|tag-version ...')
  return 2
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    process.exit(main(process.argv.slice(2)))
  } catch (e) {
    console.error(`FAIL ${e.message}`)
    process.exit(1)
  }
}
