import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
export const ROOT = path.resolve(HERE, '..')
export const SOURCE_FILE = 'apps/shell/package.json'
export const JSON_FILE = 'apps/core/version.json'
export const XCCONFIG_FILE = 'apps/mac/App/Version.xcconfig'
export const NATIVE_BASE = '5.0.0'
export const CHANNELS = ['tauri', 'preview', 'stable']
export const STABLE_BUILD = 65535
export const PREVIEW_MAX = 65534
export const RELEASE_ID = 'dev.ccm.monitor'
export const PREVIEW_ID = 'dev.ccm.monitor.preview'

const SEMVER = /^(\d+)\.(\d+)\.(\d+)$/

export function parseTriple(text) {
  const m = SEMVER.exec(String(text).trim())
  if (!m) throw new Error(`version "${text}" is not major.minor.patch`)
  const n = m.slice(1).map(Number)
  if (n.some((x) => x > 65535)) throw new Error(`version "${text}" has a part above 65535`)
  return { major: n[0], minor: n[1], patch: n[2] }
}

export function readSource(root = ROOT) {
  const pkg = JSON.parse(fs.readFileSync(path.join(root, SOURCE_FILE), 'utf8'))
  parseTriple(pkg.version)
  return pkg.version
}

export function compute({ source, channel, base = NATIVE_BASE, previewN = 1 }) {
  if (!CHANNELS.includes(channel)) throw new Error(`channel must be one of ${CHANNELS.join(', ')}`)
  parseTriple(source)
  if (channel === 'tauri') {
    const t = parseTriple(source)
    return finish({ source, channel, version: source, triple: t, build: 0, preview: null })
  }
  const t = parseTriple(base)
  if (channel === 'stable') return finish({ source, channel, version: base, triple: t, build: STABLE_BUILD, preview: null })
  const n = Number(previewN)
  if (!Number.isInteger(n) || n < 1 || n > PREVIEW_MAX) throw new Error(`preview number must be 1..${PREVIEW_MAX}`)
  return finish({ source, channel, version: `${base}-preview.${n}`, triple: t, build: n, preview: n })
}

function finish({ source, channel, version, triple, build, preview }) {
  const preview_ = channel === 'preview'
  const dotted = `${triple.major}.${triple.minor}.${triple.patch}`
  return {
    version,
    source,
    channel,
    preview,
    winFile: `${dotted}.${build}`,
    macShort: dotted,
    macBuild: String(build === 0 ? 1 : build),
    tag: preview_ ? `preview-v${version}` : `v${version}`,
    prerelease: preview_,
    appId: preview_ ? PREVIEW_ID : RELEASE_ID,
    displayName: preview_ ? 'Orrery Preview' : 'Orrery',
    feed: channel === 'tauri' ? null : `feed-${channel}`,
  }
}

export function compareWinFile(a, b) {
  const pa = a.split('.').map(Number)
  const pb = b.split('.').map(Number)
  for (let i = 0; i < 4; i++) if (pa[i] !== pb[i]) return pa[i] < pb[i] ? -1 : 1
  return 0
}

export function jsonText(v) {
  return `${JSON.stringify({ version: v.version, source: v.source, channel: v.channel, preview: v.preview, winFile: v.winFile, tag: v.tag }, null, 2)}\n`
}

export function xcconfigText(v) {
  return [
    `MARKETING_VERSION = ${v.macShort}`,
    `CURRENT_PROJECT_VERSION = ${v.macBuild}`,
    `ORRERY_FULL_VERSION = ${v.version}`,
    '',
  ].join('\n')
}

export function nsisText(v) {
  return [
    `!define ORRERY_VERSION "${v.version}"`,
    `!define ORRERY_CHANNEL "${v.channel}"`,
    `!define ORRERY_FILE_VERSION "${v.winFile}"`,
    `!define ORRERY_APP_ID "${v.appId}"`,
    `!define ORRERY_PRODUCT_NAME "${v.displayName}"`,
    '',
  ].join('\n')
}

export function parseArgs(argv, env = process.env) {
  const o = { channel: env.ORRERY_CHANNEL ?? 'preview', previewN: env.ORRERY_PREVIEW_N ?? '1', base: env.ORRERY_NATIVE_BASE ?? NATIVE_BASE, root: ROOT, write: false, check: false, json: false, nsis: null }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a === '--write') o.write = true
    else if (a === '--check') o.check = true
    else if (a === '--json') o.json = true
    else if (a === '--nsis') o.nsis = argv[++i]
    else if (a.startsWith('--channel=')) o.channel = a.slice(10)
    else if (a.startsWith('--preview-n=')) o.previewN = a.slice(12)
    else if (a.startsWith('--base=')) o.base = a.slice(7)
    else if (a.startsWith('--root=')) o.root = path.resolve(a.slice(7))
    else throw new Error(`unknown flag ${a}`)
  }
  if (!CHANNELS.includes(o.channel)) o.channel = 'preview'
  return o
}

export function outputs(v) {
  return [
    [JSON_FILE, jsonText(v)],
    [XCCONFIG_FILE, xcconfigText(v)],
  ]
}

export function main(argv, io = { log: console.log, err: console.error }) {
  const o = parseArgs(argv)
  const v = compute({ source: readSource(o.root), channel: o.channel, base: o.base, previewN: o.previewN })
  const files = outputs(v)
  if (o.nsis) files.push([o.nsis, nsisText(v)])
  if (o.json) io.log(JSON.stringify(v, null, 2))
  if (o.check) {
    const drift = files.filter(([f, text]) => {
      const p = path.isAbsolute(f) ? f : path.join(o.root, f)
      return !fs.existsSync(p) || fs.readFileSync(p, 'utf8') !== text
    })
    io.log(drift.length ? `version drift: ${drift.map(([f]) => f).join(', ')}` : `version ok ${v.version} (${v.channel})`)
    return drift.length ? 1 : 0
  }
  if (o.write) {
    for (const [f, text] of files) {
      const p = path.isAbsolute(f) ? f : path.join(o.root, f)
      fs.mkdirSync(path.dirname(p), { recursive: true })
      fs.writeFileSync(p, text)
    }
    io.log(`ok ${v.version} (${v.channel}) win ${v.winFile} mac ${v.macShort}/${v.macBuild} -> ${files.length} files`)
    return 0
  }
  if (!o.json) io.log(`${v.version} (${v.channel}) win ${v.winFile} mac ${v.macShort}/${v.macBuild} tag ${v.tag}`)
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    process.exit(main(process.argv.slice(2)))
  } catch (e) {
    console.error(String(e.message ?? e))
    process.exit(2)
  }
}
