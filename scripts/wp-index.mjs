#!/usr/bin/env node
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const DIR = join(ROOT, '.planning', 'native-ui')
const OUT_JSON = join(DIR, 'wp.json')
const OUT_MD = join(DIR, 'WP-INDEX.md')
const args = new Set(process.argv.slice(2))

const PHASES = ['P0', 'P1', 'P2', 'P3', 'P4.0', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9', 'P10', 'P11', 'P12']
const ORD = Object.fromEntries(PHASES.map((p) => [p, p === 'P4.0' ? 4 : p === 'P4' ? 4.5 : Number(p.slice(1))]))
const WEIGHT = { S: 1, M: 2, L: 4 }
const SUB = '(?:\\d+(?:[WM]-[ab]|[a-z])?|[SUV]\\d*)'

const PHASE_OVERRIDES = {
  '01': { default: 'P1', '01.14a': 'P3', '01.14': 'P4.0', '01.15a': 'P4.0', '01.15b': 'P4.0', '01.16': 'P4.0' },
  '02': {
    default: 'P2', '02.1': 'P1', '02.2': 'P1', '02.3': 'P1', '02.4': 'P1', '02.5': 'P1', '02.6': 'P1',
    '02.17a': 'P6', '02.17b': 'P7', '02.17c': 'P9', '02.17d': 'P10', '02.17e': 'P11',
    '02.18': 'P4.0', '02.19': 'P4', '02.20': 'P5', '02.21': 'P6', '02.22': 'P7'
  },
  '03': {
    default: 'P2', '03.S1': 'P0', '03.S2': 'P0', '03.S3': 'P0',
    '03.10W-a': 'P5', '03.10W-b': 'P5', '03.10M-a': 'P5', '03.10M-b': 'P5', '03.12': 'P5', '03.13': 'P5'
  },
  '04': {
    default: 'P3', '04.1': 'P2', '04.2': 'P2', '04.6': 'P2', '04.13': 'P6'
  },
  '05': { default: 'P3', '05.0': 'P0', '05.1': 'P0', '05.2': 'P0' },
  '06': { default: 'P3', '06.S6': 'P0', '06.S7': 'P0', '06.S5': 'P0' },
  '07': { default: 'P3', '07.0': 'P0', '07.10': 'P5', '07.14': 'P12' },
  '09': {
    default: 'P3', '09.0': 'P0', '09.8': 'P0', '09.9': 'P0', '09.2': 'P2', '09.6': 'P5', '09.10': 'P5',
    '09.12': 'P4', '09.15': 'P12'
  },
  '10': {
    default: 'P3', '10.1': 'P1', '10.2': 'P1', '10.3': 'P1', '10.11': 'P5', '10.12': 'P12', '10.14': 'P5',
    '10.13': null
  }
}
PHASE_OVERRIDES['07']['07.13'] = null

const PLATFORM_OVERRIDES = {
  '01': { default: 'rust' },
  '02': { default: 'rust' },
  '03': {
    default: 'rust', '03.S1': 'win', '03.S2': 'mac', '03.S3': 'both', '03.9': 'mac',
    '03.10W-a': 'win', '03.10W-b': 'win', '03.10M-a': 'mac', '03.10M-b': 'mac', '03.12': 'both', '03.13': 'both'
  },
  '05': { default: 'win' },
  '06': { default: 'mac' },
  '09': {
    default: 'tool', '09.1': 'rust', '09.4': 'win', '09.5': 'mac', '09.6': 'both', '09.7': 'both',
    '09.10': 'both', '09.15': 'both'
  },
  '10': {
    default: 'tool', '10.1': 'rust', '10.3': 'rust', '10.4': 'rust', '10.5': 'win', '10.6': 'win',
    '10.7': 'mac', '10.8': 'mac', '10.9': 'both', '10.11': 'both', '10.12': 'both'
  }
}

const sanitize = (s) => s.replace(/\u2014/g, ', ').replace(/\u00b7/g, ', ')
const strip = (s) => s.replace(/\*\*/g, '').replace(/`/g, '').trim()

function splitRow(line) {
  const cells = []
  let cur = ''
  let tick = false
  const body = line.trim().replace(/^\|/, '').replace(/\|$/, '')
  for (let i = 0; i < body.length; i++) {
    const c = body[i]
    if (c === '\\' && body[i + 1] === '|') { cur += '|'; i++; continue }
    if (c === '`') tick = !tick
    if (c === '|' && !tick) { cells.push(cur.trim()); cur = ''; continue }
    cur += c
  }
  cells.push(cur.trim())
  return cells
}

function present(s) {
  if (s == null) return false
  const t = strip(s)
  return t !== '' && t !== '-' && t !== '\u2014'
}

function sizeOf(s) {
  if (!s) return null
  const m = s.match(/\b[SML]\b/g)
  if (!m) return null
  return m.reduce((a, b) => (WEIGHT[b] > WEIGHT[a] ? b : a))
}

function platformFromHalf(s) {
  if (!s) return null
  const t = s.toLowerCase()
  if (t.includes('web')) return 'web'
  if (/cả hai/.test(t)) return 'both'
  const w = /\bwin|w\+m|windows/.test(t)
  const m = /\bmac|w\+m/.test(t)
  if (w && m) return 'both'
  if (w) return 'win'
  if (m) return 'mac'
  if (/chung/.test(t)) return 'rust'
  return null
}

function phaseFor(specNum, id, specNumber) {
  if (specNum === '08') {
    const m = id.match(/^08\.P(\d+)\./)
    return m ? 'P' + m[1] : null
  }
  const o = PHASE_OVERRIDES[specNum]
  if (!o) return null
  if (id in o) return o[id]
  return o.default ?? null
}

function platformFor(specNum, id) {
  const o = PLATFORM_OVERRIDES[specNum]
  if (!o) return null
  if (id in o) return o[id]
  return o.default ?? null
}

function gateOf(phase) {
  if (!phase) return null
  if (phase === 'P4.0') return 'G4'
  return 'G' + phase.slice(1)
}

const files = readdirSync(DIR).filter((f) => /^SPEC-.*\.md$/.test(f)).sort()
const allFiles = [...files, 'PLAN-native-ui.md']
const text = {}
for (const f of allFiles) text[f] = readFileSync(join(DIR, f), 'utf8').split('\n')

const defs = []
const aliases = new Set()
const dupes = []
const defOrder = {}

function addDef(wp, file, line) {
  wp.file = file
  wp.line = line
  defs.push(wp)
}

function parseTables(file) {
  const lines = text[file]
  const spec = file.match(/^(SPEC-[0-9a-z]+)-/)[1]
  const specNum = spec.slice(5, 7)
  for (let i = 0; i < lines.length; i++) {
    const L = lines[i]
    if (!L.startsWith('|')) continue
    const head = splitRow(L)
    if (!/^(WP|id)$/i.test(strip(head[0]))) continue
    if (!/^\|\s*-/.test(lines[i + 1] || '')) continue
    const col = {}
    head.forEach((h, k) => {
      const t = strip(h)
      if (/^(Mục tiêu|tên)/i.test(t)) col.goal = k
      else if (/^phase$/i.test(t)) col.phase = k
      else if (/^máy$/i.test(t)) col.machine = k
      else if (/^File chạm/i.test(t)) col.files = k
      else if (/^Bước/i.test(t)) col.steps = k
      else if (/^Test/i.test(t)) col.tests = k
      else if (/^Xong khi/i.test(t)) col.done = k
      else if (/^Phụ thuộc/i.test(t)) col.deps = k
      else if (/^(Cỡ|size)/i.test(t)) col.size = k
      else if (/^Nửa/i.test(t)) col.half = k
    })
    if (col.goal == null && col.files == null) continue
    let j = i + 2
    for (; j < lines.length; j++) {
      if (!lines[j].trim()) {
        let k = j
        while (k < lines.length && !lines[k].trim()) k++
        if (k < lines.length && lines[k].startsWith('|') && !/^\|\s*:?-/.test(lines[k + 1] || '')) { j = k - 1; continue }
        break
      }
      if (!lines[j].startsWith('|')) break
      const cells = splitRow(lines[j])
      const idCell = strip(cells[0])
      if (idCell.includes('<')) continue
      if (/đến WP-|\(SPEC-/.test(idCell)) continue
      const get = (k) => (k == null ? '' : cells[k] ?? '')
      const steps = get(col.steps)
      const goal = get(col.goal)
      if (/^\(thuộc/.test(strip(goal)) || /Xem SPEC-\d+ WP-/.test(steps)) {
        const pm = idCell.match(/^(?:WP-)?(\d{2}\.[A-Za-z0-9.]*[A-Za-z0-9])/)
        if (pm) aliases.add('WP-' + pm[1])
        continue
      }
      const rm = idCell.match(/^(?:WP-)?(\d{2})\.([A-Za-z0-9.]*[A-Za-z0-9](?:-[a-z])?)(?:\s|$)/)
      if (!rm) continue
      let ids = ['WP-' + rm[1] + '.' + rm[2]]
      const rg = idCell.match(/^(?:WP-)?(\d{2}\.\d+)([a-z]) đến ([a-z])/)
      if (rg) {
        ids = []
        for (let c = rg[2].charCodeAt(0); c <= rg[3].charCodeAt(0); c++) ids.push('WP-' + rg[1] + String.fromCharCode(c))
      }
      for (const id of ids) {
        const short = id.slice(3)
        const half = get(col.half)
        const phaseCell = strip(get(col.phase)).replace(/\s.*$/, '')
        const machineCell = strip(get(col.machine)).toLowerCase()
        const machine = ['win', 'mac', 'any'].includes(machineCell) ? machineCell : /^(win\s*,\s*mac|mac\s*,\s*win)$/.test(machineCell) ? 'both' : null
        const wp = {
          id,
          spec,
          phase: PHASES.includes(phaseCell) ? phaseCell : phaseFor(specNum, short),
          machine,
          title: sanitize(strip(goal)).slice(0, 110),
          size: sizeOf(get(col.size)),
          platform: platformFromHalf(half) || (machine === 'any' ? null : machine) || platformFor(specNum, short),
          depsText: get(col.deps),
          has: {
            files: present(get(col.files)),
            steps: present(steps),
            tests: col.tests != null && present(get(col.tests)),
            done: present(get(col.done))
          },
          specNum
        }
        addDef(wp, file, j + 1)
      }
    }
    i = j - 1
  }
}

function parseBullets(file) {
  const lines = text[file]
  const spec = file.match(/^(SPEC-[0-9a-z]+)-/)[1]
  const specNum = spec.slice(5, 7)
  for (let i = 0; i < lines.length; i++) {
    const m = lines[i].match(/^\*\*WP-(\d{2}\.[A-Za-z0-9.]*[A-Za-z0-9])\s+(.+?)\*\*\s*\(([^)]*)\)/)
    if (!m) continue
    const short = m[1]
    const meta = m[3]
    const f = {}
    let key = null
    let j = i + 1
    for (; j < lines.length && !/^\*\*WP-/.test(lines[j]) && !/^#{1,6} /.test(lines[j]); j++) {
      const b = lines[j].match(/^- (Mục tiêu|Chạm|Bước|Test|Xong khi|Phụ thuộc):\s*(.*)$/)
      if (b) { key = b[1]; f[key] = b[2]; continue }
      if (key && lines[j].trim() && /^\s+/.test(lines[j])) f[key] += ' ' + lines[j].trim()
    }
    const pm = meta.match(/\bP(\d+)\b/)
    let platform = platformFor(specNum, short)
    const t = meta.toLowerCase()
    const w = /win/.test(t)
    const mc = /mac/.test(t)
    platform = w && mc ? 'both' : w ? 'win' : mc ? 'mac' : /chung/.test(t) ? 'rust' : platform
    const wp = {
      id: 'WP-' + short,
      spec,
      phase: pm ? 'P' + pm[1] : phaseFor(specNum, short),
      title: sanitize(strip(m[2])).slice(0, 110),
      size: sizeOf(meta),
      platform,
      depsText: f['Phụ thuộc'] || '',
      has: {
        files: present(f['Chạm']),
        steps: present(f['Bước']),
        tests: present(f['Test']),
        done: present(f['Xong khi'])
      },
      specNum
    }
    addDef(wp, file, i + 1)
    i = j - 1
  }
}

for (const f of files) {
  parseTables(f)
  if (/^SPEC-04-/.test(f)) parseBullets(f)
}

const byId = new Map()
for (const d of defs) {
  if (byId.has(d.id)) {
    dupes.push({ id: d.id, spec: d.spec, first: byId.get(d.id), again: d })
    continue
  }
  byId.set(d.id, d)
}

const groupOrder = {}
for (const d of byId.values()) (groupOrder[d.specNum] ||= []).push(d.id)

const tokenRe = new RegExp(
  `WP-(\\d{2}\\.(?:P\\d+\\.\\d+[a-z]?|${SUB}))` +
    `|(?<![\\w.\\/-])(\\d{2}\\.${SUB})(?![\\w.]*\\d)` +
    `|(?<![\\w.])(P(?:[1-9]\\d?)\\.(?:[1-9]\\d?)[a-z]?)(?![\\w.])`,
  'g'
)

function parseDeps(wp) {
  const out = []
  const t = wp.depsText
  const hits = []
  let m
  tokenRe.lastIndex = 0
  while ((m = tokenRe.exec(t))) {
    let short
    if (m[1]) short = m[1]
    else if (m[2]) short = m[2]
    else if (wp.specNum === '08') short = '08.' + m[3]
    else continue
    hits.push({ id: 'WP-' + short, start: m.index, end: m.index + m[0].length })
  }
  for (let k = 0; k < hits.length; k++) {
    const h = hits[k]
    const prev = hits[k - 1]
    if (prev && /^\s*đến\s*$/.test(t.slice(prev.end, h.start))) {
      const grp = groupOrder[prev.id.slice(3, 5)] || []
      const a = grp.indexOf(prev.id)
      const b = grp.indexOf(h.id)
      if (a >= 0 && b >= a) {
        for (let x = a + 1; x <= b; x++) out.push(grp[x])
        continue
      }
    }
    out.push(h.id)
  }
  return [...new Set(out)].filter((id) => id !== wp.id)
}

const errors = []
const err = (id, spec, type, detail) => errors.push({ id, spec, type, detail })

for (const d of dupes) {
  err(d.id, d.spec, 'duplicate', `định nghĩa ở ${d.first.file}:${d.first.line} và ${d.again.file}:${d.again.line}`)
}

for (const wp of byId.values()) {
  wp.deps = parseDeps(wp)
  wp.gateDeps = [...new Set([...wp.depsText.matchAll(/(?<![\w.])G(\d{1,2})(?![\w.])/g)].map((m) => Number(m[1])))].filter((n) => n <= 12)
}

for (const wp of byId.values()) {
  for (const d of wp.deps) {
    if (!byId.has(d) && !aliases.has(d)) err(wp.id, wp.spec, 'missing_ref', `cột phụ thuộc trỏ tới ${d} không được định nghĩa (${wp.file}:${wp.line})`)
  }
  wp.deps = wp.deps.filter((d) => byId.has(d))
}

const strictRe = new RegExp(`WP-(\\d{2}\\.(?:P\\d+\\.\\d+[a-z]?|${SUB}))`, 'g')
const seenMissing = new Set()
for (const f of allFiles) {
  const spec = f.startsWith('SPEC-') ? f.match(/^(SPEC-[0-9a-z]+)-/)[1] : 'PLAN'
  text[f].forEach((line, i) => {
    let m
    strictRe.lastIndex = 0
    while ((m = strictRe.exec(line))) {
      if (line[m.index + m[0].length] === '<') continue
      const id = 'WP-' + m[1]
      if (byId.has(id) || aliases.has(id)) continue
      const key = id + '@' + f
      if (seenMissing.has(key)) continue
      seenMissing.add(key)
      err(id, spec, 'missing_ref', `${f}:${i + 1} nhắc ${id}, không có định nghĩa`)
    }
  })
}

const refsFrom = new Map([...byId.keys()].map((k) => [k, []]))
for (const wp of byId.values()) for (const d of wp.deps) refsFrom.get(d).push(wp.id)

const removed = new Set()
const color = new Map()
const stack = []
const cycles = []
const seenCycle = new Set()
function dfs(id) {
  color.set(id, 1)
  stack.push(id)
  for (const d of byId.get(id).deps) {
    const c = color.get(d) || 0
    if (c === 0) dfs(d)
    else if (c === 1) {
      const chain = stack.slice(stack.indexOf(d))
      const min = chain.reduce((a, b) => (b < a ? b : a))
      const k = chain.indexOf(min)
      const norm = [...chain.slice(k), ...chain.slice(0, k)]
      const key = norm.join('>')
      removed.add(id + '>' + d)
      if (!seenCycle.has(key)) {
        seenCycle.add(key)
        cycles.push(chain)
      }
    }
  }
  stack.pop()
  color.set(id, 2)
}
for (const id of byId.keys()) if (!color.get(id)) dfs(id)
for (const c of cycles) {
  err(c[0], byId.get(c[0]).spec, 'cycle', [...c, c[0]].join(' -> '))
}

for (const wp of byId.values()) {
  if (!wp.phase) err(wp.id, wp.spec, 'no_phase', 'không suy ra được phase')
  if (!wp.has.files) err(wp.id, wp.spec, 'missing_files', 'thiếu mục file chạm')
  if (!wp.has.tests) err(wp.id, wp.spec, 'missing_tests', 'thiếu mục test')
  if (!wp.has.done) err(wp.id, wp.spec, 'missing_done', 'thiếu điều kiện xong')
  if (wp.phase) {
    for (const d of wp.deps) {
      const dp = byId.get(d).phase
      if (dp && ORD[dp] > ORD[wp.phase]) {
        err(wp.id, wp.spec, 'reverse_dep', `${wp.id} (${wp.phase}) phụ thuộc ${d} (${dp}) ở phase sau`)
      }
    }
  }
}

function criticalPath(maxOrd) {
  const inSet = (wp) => wp.phase && ORD[wp.phase] <= maxOrd
  const memo = new Map()
  const next = new Map()
  const visiting = new Set()
  function best(id) {
    if (memo.has(id)) return memo.get(id)
    visiting.add(id)
    const wp = byId.get(id)
    const w = WEIGHT[wp.size] || 2
    let top = 0
    let pick = null
    for (const d of wp.deps) {
      if (removed.has(id + '>' + d)) continue
      const dw = byId.get(d)
      if (!inSet(dw) || visiting.has(d)) continue
      const v = best(d)
      if (v > top) { top = v; pick = d }
    }
    for (const g of wp.gateDeps) {
      for (const o of byId.values()) {
        if (o.id === id || !inSet(o) || ORD[o.phase] > g || visiting.has(o.id)) continue
        const v = best(o.id)
        if (v > top) { top = v; pick = o.id }
      }
    }
    visiting.delete(id)
    memo.set(id, top + w)
    next.set(id, pick)
    return top + w
  }
  let endId = null
  let max = -1
  for (const wp of byId.values()) {
    if (!inSet(wp)) continue
    const v = best(wp.id)
    if (v > max) { max = v; endId = wp.id }
  }
  const path = []
  for (let c = endId; c; c = next.get(c)) path.push(c)
  path.reverse()
  return { weight: max, path }
}

const wps = [...byId.values()].map((w) => ({
  id: w.id,
  spec: w.spec,
  phase: w.phase,
  machine: w.machine || null,
  title: w.title,
  size: w.size,
  platform: w.platform,
  deps: w.deps,
  gate: gateOf(w.phase),
  has: w.has,
  refs_from: refsFrom.get(w.id)
}))

const phaseKey = (p) => (p ? ORD[p] : 99)
wps.sort((a, b) => phaseKey(a.phase) - phaseKey(b.phase) || a.spec.localeCompare(b.spec) || a.id.localeCompare(b.id, 'en', { numeric: true }))

function count(keyFn) {
  const m = new Map()
  for (const w of wps) {
    const k = keyFn(w) ?? '(trống)'
    m.set(k, (m.get(k) || 0) + 1)
  }
  return m
}

const cp5 = criticalPath(5)
const cp12 = criticalPath(99)
const fmtPath = (c) => c.path.map((id) => `${id.slice(3)}(${byId.get(id).size || '?'},${byId.get(id).phase || '?'})`).join(' -> ')

const TYPE_VI = {
  duplicate: 'định nghĩa trùng',
  missing_ref: 'tham chiếu không tồn tại',
  cycle: 'vòng phụ thuộc',
  reverse_dep: 'phụ thuộc ngược',
  missing_files: 'thiếu files',
  missing_tests: 'thiếu tests',
  missing_done: 'thiếu done',
  no_phase: 'không có phase'
}
const errCount = new Map()
for (const e of errors) errCount.set(e.type, (errCount.get(e.type) || 0) + 1)

const cell = (s) => String(s ?? '').replace(/\|/g, '/').replace(/\n/g, ' ')
const missingParts = (w) => ['files', 'steps', 'tests', 'done'].filter((k) => !w.has[k]).join(', ') || '-'
const sizeLine = (m) => [...m.entries()].map(([k, v]) => `${k}: ${v}`).join('; ')

const md = []
md.push('# WP-INDEX')
md.push('')
md.push('Sinh tự động bởi `scripts/wp-index.mjs`, không sửa tay. Nguồn: `SPEC-*.md` (bảng WP và mục WP-04.x). Dữ liệu máy đọc: `wp.json`.')
md.push('')
md.push('Phase của WP thuộc SPEC-08a / 08b lấy từ id (`WP-08.P<n>.<m>`); phase của các SPEC khác lấy từ cột `phase` của bảng WP, thiếu cột thì suy từ bảng `PHASE_OVERRIDES` trong script. Máy chạy lấy từ cột `máy` (`win`, `mac`, `any`). Nền tảng lấy từ cột "Nửa" hoặc cột `máy`, còn lại theo bảng `PLATFORM_OVERRIDES`.')
md.push('')
md.push(`Tổng: **${wps.length}** WP, **${errors.length}** lỗi.`)
md.push('')
const groups = [...PHASES, null]
for (const p of groups) {
  const list = wps.filter((w) => (w.phase || null) === p)
  if (!list.length) continue
  md.push(`## ${p || 'Không có phase'} (${list.length} WP${p ? ', cổng ' + gateOf(p) : ''})`)
  md.push('')
  md.push('| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |')
  md.push('|---|---|---|---|---|---|---|---|---|')
  for (const w of list) {
    md.push(`| ${w.id} | ${w.spec} | ${cell(w.title)} | ${w.size || '?'} | ${w.machine || '?'} | ${w.platform || '?'} | ${cell(w.deps.map((d) => d.slice(3)).join(', ') || '-')} | ${w.gate || '-'} | ${missingParts(w)} |`)
  }
  md.push('')
}
md.push('## Thống kê')
md.push('')
md.push(`- Mỗi phase: ${sizeLine(new Map([...count((w) => w.phase)].sort((a, b) => phaseKey(a[0]) - phaseKey(b[0]))))}`)
md.push(`- Mỗi spec: ${sizeLine(new Map([...count((w) => w.spec)].sort()))}`)
md.push(`- Mỗi cỡ: ${sizeLine(count((w) => w.size))}`)
md.push(`- Mỗi nền tảng: ${sizeLine(count((w) => w.platform))}`)
md.push(`- Mỗi máy: ${sizeLine(count((w) => w.machine))}`)
md.push('')
md.push('## Đường găng')
md.push('')
md.push('Trọng số S=1, M=2, L=4 (thiếu cỡ tính 2). Tính trên đồ thị phụ thuộc đã bỏ cạnh tạo vòng.')
md.push('')
md.push(`- Tới G5 (phase P0 đến P5): ${cp5.path.length} WP, tổng trọng số ${cp5.weight}`)
md.push(`  ${fmtPath(cp5)}`)
md.push(`- Tới G12 (toàn bộ): ${cp12.path.length} WP, tổng trọng số ${cp12.weight}`)
md.push(`  ${fmtPath(cp12)}`)
md.push('')
md.push('## Lỗi cần sửa')
md.push('')
md.push(`Tổng ${errors.length}: ${[...errCount.entries()].map(([k, v]) => `${TYPE_VI[k]} ${v}`).join('; ') || 'không có'}.`)
md.push('')
if (errors.length) {
  md.push('| id | spec | loại | chi tiết |')
  md.push('|---|---|---|---|')
  const sorted = [...errors].sort((a, b) => a.type.localeCompare(b.type) || a.id.localeCompare(b.id, 'en', { numeric: true }))
  for (const e of sorted) md.push(`| ${e.id} | ${e.spec} | ${TYPE_VI[e.type]} | ${cell(e.detail)} |`)
  md.push('')
}

writeFileSync(OUT_JSON, JSON.stringify(wps, null, 2) + '\n')
writeFileSync(OUT_MD, sanitize(md.join('\n')))

console.log(`WP: ${wps.length}`)
console.log('Phase: ' + sizeLine(new Map([...count((w) => w.phase)].sort((a, b) => phaseKey(a[0]) - phaseKey(b[0])))))
console.log(`Duong gang toi G5 (trong so ${cp5.weight}, ${cp5.path.length} WP): ${fmtPath(cp5)}`)
console.log(`Duong gang toi G12 (trong so ${cp12.weight}, ${cp12.path.length} WP): ${fmtPath(cp12)}`)
if (errors.length) {
  console.log(`Loi: ${errors.length}`)
  for (const [k, v] of errCount) console.log(`  ${k}: ${v}`)
  if (!args.has('--quiet')) {
    for (const e of errors) console.log(`${e.type}\t${e.id}\t${e.spec}\t${e.detail}`)
  }
  process.exit(1)
}
