import { createHash } from 'node:crypto'
import { spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { inflateRawSync } from 'node:zlib'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const OUT = path.join(ROOT, 'assets/fonts')
const MANIFEST = path.join(OUT, 'manifest.json')
const LOCK = path.join(OUT, 'fonts.lock.json')
const WIN_DATA = path.join(ROOT, 'apps/win/src/ui/fonts_data.rs')
const CACHE = process.env.FONTS_CACHE ?? path.join(os.tmpdir(), 'orrery-fonts-native')
const MAX_BYTES = 8 * 1024 * 1024
const GF_COMMIT = '99c71a05dd6b9e1224bd42d3ecef52ad91f72f65'
const RAW = `https://raw.githubusercontent.com/google/fonts/${GF_COMMIT}`
const GEIST = {
  key: 'vercel/geist-font@v1.8.2',
  url: 'https://github.com/vercel/geist-font/releases/download/v1.8.2/geist-font-v1.8.2.zip',
  sha256: '43ffb66912b1c49e40c371d96e86b3b3dab42db83eb2d0c8a17321210394c4c7',
  license: ['geist-font/OFL.txt', 'geist-OFL.txt'],
}
const UNICODES = [
  '0000-00FF', '0131', '0152-0153', '02BB-02BC', '02C6', '02DA', '02DC', '0304', '0308', '0329', '2000-206F', '20AC', '2122',
  '2191', '2193', '2212', '2215', 'FEFF', 'FFFD', '0100-02BA', '02BD-02C5', '02C7-02CC', '02CE-02D7', '02DD-02FF',
  '1D00-1DBF', '1E00-1E9F', '1EF2-1EFF', '2020', '20A0-20AB', '20AD-20C0', '2113', '2C60-2C7F', 'A720-A7FF', '0102-0103',
  '0110-0111', '0128-0129', '0168-0169', '01A0-01A1', '01AF-01B0', '0300-0301', '0303', '0309', '0323', '1EA0-1EF9', '20AB',
]
const VI_SAMPLE = 'AaĂăÂâÊêÔôƠơƯưĐđạảấầẩẫậắằẳẵặẹẻẽếềểễệịỉọỏốồổỗộớờởỡợụủứừửữựỳỵỷỹ'

const v = (id, name, kind, dir, file, drop = []) => ({ id, name, kind, family: name, dir, files: [[file, null]], drop, variable: true })
const s = (id, name, kind, dir, files) => ({ id, name, kind, family: name, dir, files, drop: [], variable: false })
const z = (id, name, kind, release, entry) => ({ id, name, kind, family: name, release, files: [[entry, null]], drop: [], variable: true })
const SOURCES = [
  v('cascadia-code', 'Cascadia Code', 'code', 'ofl/cascadiacode', 'CascadiaCode[wght].ttf'),
  v('jetbrains-mono', 'JetBrains Mono', 'code', 'ofl/jetbrainsmono', 'JetBrainsMono[wght].ttf'),
  v('google-sans-code', 'Google Sans Code', 'code', 'ofl/googlesanscode', 'GoogleSansCode[wght].ttf'),
  v('fira-code', 'Fira Code', 'code', 'ofl/firacode', 'FiraCode[wght].ttf'),
  v('source-code-pro', 'Source Code Pro', 'code', 'ofl/sourcecodepro', 'SourceCodePro[wght].ttf'),
  s('ibm-plex-mono', 'IBM Plex Mono', 'code', 'ofl/ibmplexmono', [['IBMPlexMono-Regular.ttf', 400], ['IBMPlexMono-Medium.ttf', 500], ['IBMPlexMono-SemiBold.ttf', 600]]),
  v('roboto-mono', 'Roboto Mono', 'code', 'ofl/robotomono', 'RobotoMono[wght].ttf'),
  z('geist-mono', 'Geist Mono', 'code', GEIST, 'geist-font/GeistMono/variable/GeistMono[wght].ttf'),
  s('ubuntu-mono', 'Ubuntu Mono', 'code', 'ufl/ubuntumono', [['UbuntuMono-Regular.ttf', 400], ['UbuntuMono-Bold.ttf', 700]]),
  v('inconsolata', 'Inconsolata', 'code', 'ofl/inconsolata', 'Inconsolata[wdth,wght].ttf', ['wdth']),
  v('google-sans-flex', 'Google Sans Flex', 'ui', 'ofl/googlesansflex', 'GoogleSansFlex[ROND,opsz,slnt,wdth,wght].ttf', ['ROND', 'opsz', 'slnt', 'wdth']),
  v('inter', 'Inter', 'ui', 'ofl/inter', 'Inter[opsz,wght].ttf', ['opsz']),
  v('roboto', 'Roboto', 'ui', 'ofl/roboto', 'Roboto[wdth,wght].ttf', ['wdth']),
  v('ibm-plex-sans', 'IBM Plex Sans', 'ui', 'ofl/ibmplexsans', 'IBMPlexSans[wdth,wght].ttf', ['wdth']),
  v('source-sans-3', 'Source Sans 3', 'ui', 'ofl/sourcesans3', 'SourceSans3[wght].ttf'),
  v('manrope', 'Manrope', 'ui', 'ofl/manrope', 'Manrope[wght].ttf'),
  v('noto-sans', 'Noto Sans', 'ui', 'ofl/notosans', 'NotoSans[wdth,wght].ttf', ['wdth']),
  v('open-sans', 'Open Sans', 'ui', 'ofl/opensans', 'OpenSans[wdth,wght].ttf', ['wdth']),
  s('be-vietnam-pro', 'Be Vietnam Pro', 'ui', 'ofl/bevietnampro', [['BeVietnamPro-Regular.ttf', 400], ['BeVietnamPro-Medium.ttf', 500], ['BeVietnamPro-SemiBold.ttf', 600], ['BeVietnamPro-Bold.ttf', 700]]),
]

const APP_SOURCES = [z('geist', 'Geist', 'ui', GEIST, 'geist-font/Geist/variable/Geist[wght].ttf')]
const only = process.argv.find((a) => a.startsWith('--only='))?.slice(7).split(',')

const viCovered = (info) => [...VI_SAMPLE].every((ch) => info.cps.has(ch.codePointAt(0)))
const sha = (b) => createHash('sha256').update(b).digest('hex')
const outName = (id, src) => (src.endsWith('.ttf') && src.includes('[') ? `${id}.ttf` : `${id}-${src.replace(/^.*-/, '')}`.toLowerCase())

function sfnt(buf) {
  const n = buf.readUInt16BE(4)
  const t = {}
  for (let i = 0; i < n; i++) {
    const o = 12 + i * 16
    t[buf.toString('latin1', o, o + 4)] = [buf.readUInt32BE(o + 8), buf.readUInt32BE(o + 12)]
  }
  return t
}
function names(buf, t) {
  const [off] = t.name
  const count = buf.readUInt16BE(off + 2)
  const base = off + buf.readUInt16BE(off + 4)
  const out = {}
  for (let i = 0; i < count; i++) {
    const r = off + 6 + i * 12
    const plat = buf.readUInt16BE(r)
    const id = buf.readUInt16BE(r + 6)
    if (plat !== 3 || out[id]) continue
    const len = buf.readUInt16BE(r + 8)
    const start = base + buf.readUInt16BE(r + 10)
    out[id] = Buffer.from(buf.subarray(start, start + len)).swap16().toString('utf16le')
  }
  return out
}
function axes(buf, t) {
  if (!t.fvar) return []
  const [off] = t.fvar
  const a = buf.readUInt16BE(off + 8)
  const size = buf.readUInt16BE(off + 10)
  const start = off + buf.readUInt16BE(off + 4)
  const out = []
  for (let i = 0; i < a; i++) {
    const o = start + i * size
    out.push({ tag: buf.toString('latin1', o, o + 4), min: buf.readInt32BE(o + 4) / 65536, def: buf.readInt32BE(o + 8) / 65536, max: buf.readInt32BE(o + 12) / 65536 })
  }
  return out
}
function cmap(buf, t) {
  const [off] = t.cmap
  const n = buf.readUInt16BE(off + 2)
  const set = new Set()
  for (let i = 0; i < n; i++) {
    const sub = off + buf.readUInt32BE(off + 4 + i * 8 + 4)
    const fmt = buf.readUInt16BE(sub)
    if (fmt === 12) {
      const g = buf.readUInt32BE(sub + 12)
      for (let k = 0; k < g; k++) {
        const o = sub + 16 + k * 12
        for (let c = buf.readUInt32BE(o); c <= buf.readUInt32BE(o + 4); c++) set.add(c)
      }
    } else if (fmt === 4) {
      const segs = buf.readUInt16BE(sub + 6) / 2
      const ends = sub + 14
      const starts = ends + segs * 2 + 2
      for (let k = 0; k < segs; k++) {
        for (let c = buf.readUInt16BE(starts + k * 2); c <= buf.readUInt16BE(ends + k * 2) && c < 0xffff; c++) set.add(c)
      }
    }
  }
  return set
}
function inspect(file) {
  const buf = readFileSync(file)
  const t = sfnt(buf)
  const nm = names(buf, t)
  return { family: nm[16] ?? nm[1], style: nm[17] ?? nm[2], ps: nm[6], axes: axes(buf, t), cps: cmap(buf, t) }
}

function tool(bin, args) {
  const dir = process.env.FONTTOOLS_BIN
  const exe = dir ? path.join(dir, bin) : bin
  const r = spawnSync(exe, args, { encoding: 'utf8' })
  if (r.status !== 0) throw new Error(`${bin} failed: ${r.stderr || r.error}`)
  return r.stdout
}

function unzip(zip, name) {
  let end = zip.length - 22
  while (end >= 0 && zip.readUInt32LE(end) !== 0x06054b50) end--
  if (end < 0) throw new Error('not a zip')
  let at = zip.readUInt32LE(end + 16)
  for (let i = zip.readUInt16LE(end + 10); i > 0; i--) {
    const [method, size, full] = [zip.readUInt16LE(at + 10), zip.readUInt32LE(at + 20), zip.readUInt32LE(at + 24)]
    const [n, extra, comment, head] = [zip.readUInt16LE(at + 28), zip.readUInt16LE(at + 30), zip.readUInt16LE(at + 32), zip.readUInt32LE(at + 42)]
    if (zip.toString('utf8', at + 46, at + 46 + n) === name) {
      const start = head + 30 + zip.readUInt16LE(head + 26) + zip.readUInt16LE(head + 28)
      const body = zip.subarray(start, start + size)
      const out = method === 8 ? inflateRawSync(body, { maxOutputLength: MAX_BYTES }) : body
      if (out.length !== full) throw new Error(`bad size ${name}`)
      return out
    }
    at += 46 + n + extra + comment
  }
  throw new Error(`missing in zip: ${name}`)
}

async function fetchRelease(rel) {
  const cached = path.join(CACHE, '_release', path.basename(rel.url))
  if (existsSync(cached)) {
    const buf = readFileSync(cached)
    if (sha(buf) === rel.sha256) return buf
  }
  const res = await fetch(rel.url)
  if (!res.ok) throw new Error(`download ${rel.url}: ${res.status}`)
  const buf = Buffer.from(await res.arrayBuffer())
  if (sha(buf) !== rel.sha256) throw new Error(`hash mismatch ${rel.url}`)
  mkdirSync(path.dirname(cached), { recursive: true })
  writeFileSync(cached, buf)
  return buf
}

async function buildRelease(src, next) {
  const zip = await fetchRelease(src.release)
  const [entry] = src.files[0]
  const bytes = unzip(zip, entry)
  const out = `${src.id}.ttf`
  writeFileSync(path.join(OUT, out), bytes)
  const [license, licenseOut] = src.release.license
  writeFileSync(path.join(OUT, licenseOut), unzip(zip, license))
  next.sources[`${src.release.key}/${entry}`] = { url: src.release.url, archive_sha256: src.release.sha256, sha256: sha(bytes), bytes: bytes.length }
  next.outputs[out] = { sha256: sha(bytes), bytes: bytes.length }
  const info = inspect(path.join(OUT, out))
  if (info.family !== src.family) throw new Error(`${out}: family ${info.family} != ${src.family}`)
  const w = info.axes.find((a) => a.tag === 'wght')
  const files = [{ file: out, weight: [Math.round(w.min), Math.round(w.max)], postscript: info.ps, style: info.style }]
  return { id: src.id, name: src.name, kind: src.kind, family: src.family, variable: true, vietnamese: viCovered(info), files }
}

async function fetchPinned(src, name, lock) {
  const url = `${RAW}/${src.dir}/${encodeURIComponent(name)}`
  const cached = path.join(CACHE, src.id, name)
  const pin = lock.sources[`${src.dir}/${name}`]
  if (existsSync(cached) && (!pin || sha(readFileSync(cached)) === pin.sha256)) return { file: cached, url }
  const res = await fetch(url)
  if (!res.ok) throw new Error(`download ${url}: ${res.status}`)
  const buf = Buffer.from(await res.arrayBuffer())
  if (pin && pin.sha256 !== sha(buf)) throw new Error(`hash mismatch ${url}`)
  mkdirSync(path.dirname(cached), { recursive: true })
  writeFileSync(cached, buf)
  return { file: cached, url }
}

async function build() {
  const lock = existsSync(LOCK) ? JSON.parse(readFileSync(LOCK, 'utf8')) : { sources: {}, outputs: {} }
  const kept = only ? JSON.parse(readFileSync(MANIFEST, 'utf8')) : { fonts: [], app: [] }
  const needTools = SOURCES.some((x) => !x.release && (!only || only.includes(x.id)))
  const next = {
    commit: GF_COMMIT,
    fonttools: needTools ? tool('python3', ['-c', 'import fontTools;print(fontTools.version)']).trim() : lock.fonttools,
    sources: {},
    outputs: {},
  }
  mkdirSync(OUT, { recursive: true })
  const work = path.join(CACHE, '_work')
  mkdirSync(work, { recursive: true })
  const families = []
  for (const src of SOURCES) {
    const old = kept.fonts.find((f) => f.id === src.id)
    if (only && old && !only.includes(src.id)) {
      for (const [name] of src.files) {
        const key = src.release ? `${src.release.key}/${name}` : `${src.dir}/${name}`
        next.sources[key] = lock.sources[key]
      }
      for (const f of old.files) next.outputs[f.file] = lock.outputs[f.file]
      families.push(old)
      continue
    }
    if (src.release) {
      families.push(await buildRelease(src, next))
      continue
    }
    const files = []
    let vietnamese = true
    for (const [name, weight] of src.files) {
      const got = await fetchPinned(src, name, lock)
      const raw = readFileSync(got.file)
      next.sources[`${src.dir}/${name}`] = { url: got.url, sha256: sha(raw), bytes: raw.length }
      let input = got.file
      if (src.variable && src.drop.length) {
        input = path.join(work, `${src.id}-inst.ttf`)
        tool('fonttools', ['varLib.instancer', got.file, ...src.drop.map((a) => `${a}=drop`), '-o', input, '-q'])
      }
      const out = outName(src.id, name)
      tool('pyftsubset', [input, `--unicodes=${UNICODES.join(',')}`, '--layout-features=*', '--name-IDs=*', '--name-languages=*', '--notdef-outline', '--drop-tables+=DSIG', `--output-file=${path.join(OUT, out)}`])
      const bytes = readFileSync(path.join(OUT, out))
      next.outputs[out] = { sha256: sha(bytes), bytes: bytes.length }
      const info = inspect(path.join(OUT, out))
      const w = info.axes.find((a) => a.tag === 'wght')
      files.push({ file: out, weight: w ? [Math.round(w.min), Math.round(w.max)] : [weight, weight], postscript: info.ps, style: info.style })
      vietnamese = vietnamese && viCovered(info)
      if (info.family !== src.family) throw new Error(`${out}: family ${info.family} != ${src.family}`)
    }
    families.push({ id: src.id, name: src.name, kind: src.kind, family: src.family, variable: src.variable, vietnamese, files })
  }
  const app = []
  for (const src of APP_SOURCES) app.push(await buildRelease(src, next))
  writeFileSync(LOCK, `${JSON.stringify(next, null, 2)}\n`)
  writeFileSync(MANIFEST, `${JSON.stringify({ version: 1, fonts: families, app }, null, 2)}\n`)
  copyFileSync(path.join(ROOT, 'apps/web/public/fonts-LICENSES.txt'), path.join(OUT, 'LICENSES.txt'))
  writeWinData([...families, ...app])
  rmSync(work, { recursive: true, force: true })
}

function writeWinData(families) {
  let rs = 'pub fn bundled_files(id: &str) -> &\'static [&\'static [u8]] {\n    match id {\n'
  for (const f of families) {
    rs += `        "${f.id}" => &[\n`
    for (const x of f.files) rs += `            include_bytes!("../../../../assets/fonts/${x.file}"),\n`
    rs += '        ],\n'
  }
  rs += '        _ => &[],\n    }\n}\n'
  writeFileSync(WIN_DATA, rs)
}

function check() {
  const errs = []
  if (!existsSync(MANIFEST) || !existsSync(LOCK)) throw new Error('manifest.json or fonts.lock.json missing')
  const man = JSON.parse(readFileSync(MANIFEST, 'utf8'))
  const lock = JSON.parse(readFileSync(LOCK, 'utf8'))
  const want = SOURCES.map((x) => x.id)
  const have = man.fonts.map((f) => f.id)
  if (JSON.stringify(want) !== JSON.stringify(have)) errs.push(`family ids differ from SOURCES: ${have.join(',')}`)
  const app = man.app ?? []
  if (JSON.stringify(APP_SOURCES.map((x) => x.id)) !== JSON.stringify(app.map((f) => f.id))) errs.push(`app font ids differ from APP_SOURCES: ${app.map((f) => f.id).join(',')}`)
  for (const [k, p] of Object.entries(lock.sources)) {
    const pinned = k.startsWith(GEIST.key) ? p.url === GEIST.url && p.archive_sha256 === GEIST.sha256 : p.url.includes(lock.commit)
    if (!/^[0-9a-f]{64}$/.test(p.sha256) || !pinned) errs.push(`bad pin ${k}`)
  }
  if (!existsSync(path.join(OUT, GEIST.license[1]))) errs.push(`${GEIST.license[1]} missing`)
  let total = 0
  const listed = new Set()
  for (const f of [...man.fonts, ...app]) {
    for (const x of f.files) {
      listed.add(x.file)
      const p = path.join(OUT, x.file)
      if (!existsSync(p)) { errs.push(`missing ${x.file}`); continue }
      const buf = readFileSync(p)
      total += buf.length
      const pin = lock.outputs[x.file]
      if (!pin || pin.sha256 !== sha(buf)) errs.push(`hash differs from lock: ${x.file}`)
      const info = inspect(p)
      if (info.family !== f.family) errs.push(`${x.file}: family ${info.family}`)
      if (f.variable && !info.axes.some((a) => a.tag === 'wght')) errs.push(`${x.file}: no wght axis`)
      if (f.variable && info.axes.length !== 1) errs.push(`${x.file}: axes ${info.axes.map((a) => a.tag)}`)
      const vi = viCovered(info)
      if (f.kind === 'ui' && !vi) errs.push(`${x.file}: ui font misses Vietnamese`)
      if (vi !== f.vietnamese) errs.push(`${x.file}: vietnamese flag`)
    }
  }
  for (const n of readdirSync(OUT)) if (n.endsWith('.ttf') && !listed.has(n)) errs.push(`orphan ${n}`)
  if (!existsSync(path.join(OUT, 'LICENSES.txt'))) errs.push('LICENSES.txt missing')
  if (!existsSync(WIN_DATA)) errs.push('fonts_data.rs missing')
  else {
    const data = readFileSync(WIN_DATA, 'utf8')
    for (const x of listed) if (!data.includes(`/${x}"`)) errs.push(`fonts_data.rs lacks ${x}`)
  }
  if (total > MAX_BYTES) errs.push(`total ${total} B > ${MAX_BYTES} B`)
  if (statSync(OUT).isDirectory() && errs.length === 0) console.log(`fonts ok: ${man.fonts.length} families + ${app.length} app, ${listed.size} files, ${(total / 1048576).toFixed(2)} MB`)
  for (const e of errs) console.error(e)
  process.exit(errs.length ? 1 : 0)
}

if (process.argv.includes('--check')) check()
else await build().then(check)
