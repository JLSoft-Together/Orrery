#!/usr/bin/env node
import { readFileSync, readdirSync, existsSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const DIR = join(ROOT, '.planning', 'native-ui')

export const PHASES = ['P0', 'P1', 'P2', 'P3', 'P4.0', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9', 'P10', 'P11', 'P12']
const WEIGHT = { S: 1, M: 2, L: 4 }
const MACHINES = ['win', 'mac']
const CFG_RE = /cfg\(|target_os|\bcfg\b/

const strip = (s) => s.replace(/\*\*/g, '').replace(/`/g, '').trim()

export function splitRow(line) {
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

function braceExpand(s) {
  const m = s.match(/^(.*?)\{([^{}]*)\}(.*)$/)
  if (!m) return [s]
  return m[2].split(',').flatMap((alt) => braceExpand(m[1] + alt.trim() + m[3]))
}

function splitTop(s) {
  const out = []
  let depth = 0
  let cur = ''
  for (const c of s) {
    if (c === '{') depth++
    if (c === '}') depth = Math.max(0, depth - 1)
    if (depth === 0 && (c === ',' || /\s/.test(c))) { if (cur) out.push(cur); cur = ''; continue }
    cur += c
  }
  if (cur) out.push(cur)
  return out
}

export function extractPaths(cell) {
  const out = new Set()
  for (const m of (cell || '').matchAll(/`([^`]+)`/g)) {
    for (const tok of splitTop(m[1])) {
      for (const p of braceExpand(tok)) {
        const n = p.replace(/\(.*$/, '').replace(/\/\*\*?$/, '').replace(/\/+$/, '').replace(/^\.\//, '')
        if (n.includes('/') || /\.[A-Za-z0-9]+$/.test(n)) out.add(n)
      }
    }
  }
  return [...out]
}

export function parseTouches(files) {
  const touches = new Map()
  const raw = new Map()
  for (const [name, content] of Object.entries(files)) {
    const sm = name.match(/^SPEC-(\d{2})/)
    if (!sm) continue
    const specNum = sm[1]
    const lines = content.split('\n')
    let fileCol = null
    let idCol = 0
    for (let i = 0; i < lines.length; i++) {
      const L = lines[i]
      const bm = L.match(/^\*\*WP-(\d{2}\.[A-Za-z0-9.]*[A-Za-z0-9])\s/)
      if (bm) {
        let txt = ''
        for (let j = i + 1; j < lines.length && !/^\*\*WP-/.test(lines[j]) && !/^#{1,6} /.test(lines[j]); j++) {
          const b = lines[j].match(/^- Chạm:\s*(.*)$/)
          if (b) { txt = b[1]; break }
        }
        const id = 'WP-' + bm[1]
        if (txt && !touches.has(id)) { touches.set(id, extractPaths(txt)); raw.set(id, txt) }
        continue
      }
      if (!L.startsWith('|')) { fileCol = null; continue }
      const cells = splitRow(L)
      if (/^(id|WP)$/i.test(strip(cells[0]))) {
        fileCol = cells.findIndex((c) => /^file chạm/i.test(strip(c)))
        if (fileCol < 0) fileCol = null
        idCol = 0
        continue
      }
      if (fileCol == null || /^\|\s*:?-/.test(L)) continue
      const idCell = strip(cells[idCol] || '')
      let ids = []
      const rg = idCell.match(/^(?:WP-)?(\d{2}\.\d+)([a-z]) đến ([a-z])/)
      if (rg) {
        for (let c = rg[2].charCodeAt(0); c <= rg[3].charCodeAt(0); c++) ids.push('WP-' + rg[1] + String.fromCharCode(c))
      } else {
        const m1 = idCell.match(/^(?:WP-)?(\d{2}\.[A-Za-z0-9.]*[A-Za-z0-9](?:-[a-z])?)(?:\s|$)/)
        const m2 = idCell.match(/^(P\d+\.\d+[a-z]?)(?:\s|$)/)
        if (m1) ids = ['WP-' + m1[1]]
        else if (m2 && specNum === '08') ids = ['WP-08.' + m2[1]]
      }
      const cell = cells[fileCol] || ''
      for (const id of ids) {
        if (touches.has(id)) continue
        touches.set(id, extractPaths(cell))
        raw.set(id, cell)
      }
    }
  }
  return { touches, raw }
}

export function parseCriticalPath(md) {
  const out = []
  const sec = md.split('\n')
  let on = false
  for (const L of sec) {
    if (/^## Đường găng/.test(L)) { on = true; continue }
    if (on && /^## /.test(L)) break
    if (!on) continue
    for (const m of L.matchAll(/(\d{2}\.[A-Za-z0-9.]*?)\([SML],P[\d.]+\)/g)) out.push('WP-' + m[1])
  }
  return out
}

export function halvesOf(wp) {
  return wp.machine === 'both' || wp.platform === 'both' ? MACHINES : ['x']
}

export function queueOf(wp) {
  if (halvesOf(wp).length === 2) return 'both'
  if (wp.machine === 'win' || wp.machine === 'mac') return wp.machine
  if (wp.machine === 'any') return 'any'
  if (wp.platform === 'win' || wp.platform === 'mac') return wp.platform
  if (wp.platform === 'both') return 'both'
  return 'any'
}

export function halfStatus(status, wp, half) {
  const base = status[wp.id]
  if (half !== 'x') {
    const keyed = status[`${wp.id}@${half}`]
    if (keyed) return keyed.s || 'todo'
    if (base && base[half]) return base[half].s || 'todo'
  }
  if (base && base.s) return base.s
  if (half === 'x') {
    const subs = MACHINES.map((h) => status[`${wp.id}@${h}`] || (base && base[h])).filter(Boolean)
    if (subs.length) return subs.every((x) => isClosed(x.s)) ? 'done' : subs.some((x) => x.s === 'doing') ? 'doing' : 'todo'
  }
  return 'todo'
}

export function statusEntry(status, wp, half) {
  const base = status[wp.id]
  if (half !== 'x') return status[`${wp.id}@${half}`] || (base && base[half]) || (base && base.s ? base : null) || {}
  return base && base.s ? base : {}
}

export const isClosed = (s) => s === 'done' || s === 'skip'

export function isDone(status, wp) {
  return halvesOf(wp).every((h) => isClosed(halfStatus(status, wp, h)))
}

export function isDoing(status, wp) {
  return halvesOf(wp).some((h) => halfStatus(status, wp, h) === 'doing')
}

export function depSatisfied(status, dep, forQueue) {
  if (!dep) return false
  const hs = halvesOf(dep)
  if (hs.length === 2 && (forQueue === 'win' || forQueue === 'mac')) return halfStatus(status, dep, forQueue) === 'done'
  return hs.every((h) => halfStatus(status, dep, h) === 'done')
}

const phaseIdx = (p) => (p == null ? null : PHASES.indexOf(p))

export function pathsOverlap(a, b) {
  return a === b || a.startsWith(b + '/') || b.startsWith(a + '/')
}

export function overlapOf(ta, tb) {
  const hit = []
  for (const a of ta || []) for (const b of tb || []) if (pathsOverlap(a, b)) hit.push(a === b ? a : a.length < b.length ? a : b)
  return [...new Set(hit)]
}

export function currentPhase(wps, status, machine) {
  let best = null
  for (const wp of wps) {
    const q = queueOf(wp)
    const hs = halvesOf(wp)
    let open = false
    if (q === 'any') open = !isDone(status, wp)
    else if (hs.length === 2) open = !isClosed(halfStatus(status, wp, machine))
    else open = q === machine && !isDone(status, wp)
    if (!open) continue
    const i = phaseIdx(wp.phase)
    if (i != null && i >= 0 && (best == null || i < best)) best = i
  }
  return best
}

export function computeNext({ wps, status, touches = new Map(), raw = new Map(), critical = [], machine, limit = Infinity, noLag = false }) {
  const byId = new Map(wps.map((w) => [w.id, w]))
  const cpIdx = new Map(critical.map((id, i) => [id, i]))
  const other = machine === 'win' ? 'mac' : 'win'
  const warnings = []
  const excluded = []

  const doing = wps.filter((w) => isDoing(status, w))
  for (let i = 0; i < doing.length; i++) {
    for (let j = i + 1; j < doing.length; j++) {
      const hit = overlapOf(touches.get(doing[i].id), touches.get(doing[j].id))
      if (hit.length) warnings.push({ kind: 'doing-overlap', ids: [doing[i].id, doing[j].id], files: hit, msg: `${doing[i].id} và ${doing[j].id} đang doing cùng chạm ${hit.join(', ')}` })
    }
  }

  for (const w of wps) {
    if (queueOf(w) !== 'any') continue
    const states = halvesOf(w).map((h) => [h, halfStatus(status, w, h)])
    const hasWork = states.some(([, s]) => s === 'done' || s === 'review')
    if (!hasWork) continue
    const cfgHit = CFG_RE.test(raw.get(w.id) || '')
    if (!cfgHit) continue
    const ent = statusEntry(status, w, halvesOf(w)[0])
    if (ent.cross !== 'ok') warnings.push({ kind: 'cross-missing', ids: [w.id], msg: `${w.id} là any, chạm code cfg OS, thiếu cross: ok` })
  }

  const myPhase = currentPhase(wps, status, machine)
  const otherPhase = currentPhase(wps, status, other)
  if (myPhase != null && otherPhase != null && Math.abs(myPhase - otherPhase) > 1) {
    warnings.push({ kind: 'phase-lag', ids: [], msg: `lệch phase ${machine} ${PHASES[myPhase]} và ${other} ${PHASES[otherPhase]} lớn hơn 1` })
  }

  const doingFiles = doing.map((d) => ({ id: d.id, files: touches.get(d.id) || [] }))
  const candidates = []
  const winOnlyReady = []
  for (const w of wps) {
    const q = queueOf(w)
    const hs = halvesOf(w)
    let half = 'x'
    if (hs.length === 2) half = machine
    else if (q === 'any') half = 'x'
    else if (q !== machine) continue
    if (halfStatus(status, w, half) !== 'todo') continue
    const myQ = q === 'both' ? machine : q
    const missing = (w.deps || []).filter((d) => !depSatisfied(status, byId.get(d), myQ))
    if (missing.length) continue
    const clash = doingFiles.filter((d) => d.id !== w.id).map((d) => ({ id: d.id, files: overlapOf(touches.get(w.id), d.files) })).filter((x) => x.files.length)
    if (clash.length) {
      excluded.push({ id: w.id, reason: 'file-overlap', with: clash.map((c) => c.id), files: [...new Set(clash.flatMap((c) => c.files))] })
      continue
    }
    const pi = phaseIdx(w.phase)
    if (!noLag && q !== 'any' && pi != null && pi >= 0 && otherPhase != null && pi > otherPhase + 1) {
      excluded.push({ id: w.id, reason: 'phase-lag', phase: w.phase, otherPhase: PHASES[otherPhase] })
      continue
    }
    const entry = {
      id: w.id,
      half: hs.length === 2 ? machine : null,
      phase: w.phase,
      size: w.size || null,
      queue: q,
      critical: cpIdx.has(w.id),
      cpPos: cpIdx.has(w.id) ? cpIdx.get(w.id) : null,
      refs: (w.refs_from || []).length,
      title: w.title
    }
    candidates.push(entry)
    if (machine === 'win' && q === 'win' || (machine === 'win' && q === 'both')) winOnlyReady.push(entry)
  }

  const weight = (e) => WEIGHT[e.size] ?? 2
  candidates.sort((a, b) =>
    (b.critical - a.critical) ||
    (a.critical && b.critical ? a.cpPos - b.cpPos : 0) ||
    (b.refs - a.refs) ||
    (weight(a) - weight(b)) ||
    a.id.localeCompare(b.id, 'en', { numeric: true })
  )

  let ready = candidates
  const note = []
  if (machine === 'win') {
    const own = candidates.filter((c) => c.queue !== 'any')
    if (own.length) {
      ready = own
      const anyCount = candidates.length - own.length
      if (anyCount) note.push(`${anyCount} WP any bị ẩn: Windows chỉ lấy WP any khi hàng đợi win rỗng`)
    }
  }
  return {
    machine,
    phases: { [machine]: myPhase == null ? null : PHASES[myPhase], [other]: otherPhase == null ? null : PHASES[otherPhase] },
    total: ready.length,
    ready: ready.slice(0, limit),
    excluded,
    warnings,
    note
  }
}

function loadInputs() {
  const wps = JSON.parse(readFileSync(join(DIR, 'wp.json'), 'utf8'))
  const status = existsSync(join(DIR, 'wp-status.json')) ? JSON.parse(readFileSync(join(DIR, 'wp-status.json'), 'utf8')) : {}
  const files = {}
  for (const f of readdirSync(DIR).filter((x) => /^SPEC-.*\.md$/.test(x))) files[f] = readFileSync(join(DIR, f), 'utf8')
  const { touches, raw } = parseTouches(files)
  for (const w of wps) {
    const arr = w.touches || w.files_touch
    if (Array.isArray(arr)) touches.set(w.id, arr)
  }
  const idx = join(DIR, 'WP-INDEX.md')
  const critical = existsSync(idx) ? parseCriticalPath(readFileSync(idx, 'utf8')) : []
  return { wps, status, touches, raw, critical }
}

export function parseArgs(argv) {
  const o = { machine: null, json: false, limit: Infinity, noLag: false }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a === '--json') o.json = true
    else if (a === '--no-lag') o.noLag = true
    else if (a === '--machine') o.machine = argv[++i]
    else if (a.startsWith('--machine=')) o.machine = a.slice(10)
    else if (a === '--limit') o.limit = Number(argv[++i])
    else if (a.startsWith('--limit=')) o.limit = Number(a.slice(8))
  }
  return o
}

export function formatText(r) {
  const lines = []
  const ph = Object.entries(r.phases).map(([m, p]) => `${m}=${p ?? '-'}`).join(' ')
  lines.push(`machine ${r.machine} | phase ${ph} | sẵn sàng ${r.total}${r.ready.length < r.total ? ` (hiện ${r.ready.length})` : ''}`)
  r.ready.forEach((e, i) => {
    const id = e.half ? `${e.id}@${e.half}` : e.id
    lines.push(`${String(i + 1).padStart(2)}. ${id.padEnd(16)} ${(e.phase || '-').padEnd(5)} ${(e.size || '-').padEnd(2)} ${e.queue.padEnd(4)} ${e.critical ? 'CP' : '  '} refs=${String(e.refs).padEnd(2)} ${e.title}`)
  })
  for (const n of r.note) lines.push(`ghi chú: ${n}`)
  for (const x of r.excluded) lines.push(`loại: ${x.id} ${x.reason === 'file-overlap' ? `trùng file với ${x.with.join(', ')} (${x.files.join(', ')})` : `lệch phase (${x.phase} so với ${x.otherPhase})`}`)
  for (const w of r.warnings) lines.push(`CẢNH BÁO: ${w.msg}`)
  return lines.join('\n')
}

function main() {
  const o = parseArgs(process.argv.slice(2))
  if (!MACHINES.includes(o.machine)) {
    console.error('dùng: node scripts/wp-next.mjs --machine mac|win [--json] [--limit N] [--no-lag]')
    process.exit(2)
  }
  const inp = loadInputs()
  const r = computeNext({ ...inp, machine: o.machine, noLag: o.noLag, limit: Number.isFinite(o.limit) && o.limit > 0 ? o.limit : Infinity })
  console.log(o.json ? JSON.stringify(r, null, 2) : formatText(r))
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) main()
