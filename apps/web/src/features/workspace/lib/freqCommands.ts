import { maskSecrets } from '@ccm/shared'
import type { CmdEntry } from './cmdHistory'

export const FREQ_SHOWN_MAX = 8
export const FREQ_MIN_COUNT = 2
export const FREQ_CMD_MAX = 200
export const FREQ_PINS_MAX = 10
export const FREQ_HIDDEN_MAX = 50
export const FREQ_PROJECTS_MAX = 40
export const FREQ_KEY = 'ccm.freqCmds.v2'
export const FREQ_LEGACY_KEY = 'ccm.freqCmds'

export function pickStoreRaw(current: string | null, legacy: string | null): string | null {
  return current ?? legacy
}

export interface FreqPrefs {
  pins: string[]
  hidden: string[]
}

export interface FreqChip {
  cmd: string
  count: number
  pinned: boolean
}

export type FreqStore = Record<string, FreqPrefs>

const SECRET_WORDS = /token|secret|passw(?:or)?d|passwd|api[_-]?key|apikey|bearer|credential|private[_-]?key|authorization/i
const SENSITIVE_ASSIGN = /\b[A-Za-z0-9_]*(?:key|token|secret|pass|pwd|auth)[A-Za-z0-9_]*\s*=/i
const TRIVIAL = new Set(['cd', 'ls', 'dir', 'clear', 'cls', 'exit', 'pwd', 'll', 'history'])

export function normalizeCmd(cmd: string): string {
  return cmd.trim()
}

export function isSecretCommand(cmd: string): boolean {
  if (SECRET_WORDS.test(cmd) || SENSITIVE_ASSIGN.test(cmd)) return true
  return maskSecrets(cmd, '', 'linux') !== cmd
}

export function isChipCommand(raw: string): boolean {
  const cmd = normalizeCmd(raw)
  if (!cmd || cmd.length > FREQ_CMD_MAX || /[\r\n]/.test(cmd)) return false
  const words = cmd.split(/\s+/)
  if (TRIVIAL.has(words[0] ?? '') && words.length <= 2) return false
  return !isSecretCommand(cmd)
}

export const emptyPrefs = (): FreqPrefs => ({ pins: [], hidden: [] })

function uniqueCapped(list: readonly string[], max: number): string[] {
  const out: string[] = []
  for (const s of list) if (s && !out.includes(s)) out.push(s)
  return out.slice(-max)
}

export function sanitizePrefs(v: unknown): FreqPrefs {
  const o = (v && typeof v === 'object' ? v : {}) as Record<string, unknown>
  const arr = (x: unknown): string[] => (Array.isArray(x) ? x.filter((s): s is string => typeof s === 'string') : [])
  return {
    pins: uniqueCapped(arr(o.pins).filter(isChipCommand), FREQ_PINS_MAX),
    hidden: uniqueCapped(arr(o.hidden), FREQ_HIDDEN_MAX),
  }
}

export function parseStore(raw: string | null): FreqStore {
  if (!raw) return {}
  try {
    const v: unknown = JSON.parse(raw)
    if (!v || typeof v !== 'object' || Array.isArray(v)) return {}
    const out: FreqStore = {}
    for (const [k, p] of Object.entries(v as Record<string, unknown>).slice(-FREQ_PROJECTS_MAX)) out[k] = sanitizePrefs(p)
    return out
  } catch {
    return {}
  }
}

export function withPrefs(store: FreqStore, project: string, prefs: FreqPrefs): FreqStore {
  const next: FreqStore = { ...store }
  delete next[project]
  const clean = sanitizePrefs(prefs)
  if (clean.pins.length || clean.hidden.length) next[project] = clean
  const keys = Object.keys(next)
  for (const k of keys.slice(0, Math.max(0, keys.length - FREQ_PROJECTS_MAX))) delete next[k]
  return next
}

export function togglePin(prefs: FreqPrefs, cmd: string): FreqPrefs {
  const pins = prefs.pins.includes(cmd) ? prefs.pins.filter((p) => p !== cmd) : [...prefs.pins, cmd]
  return sanitizePrefs({ pins, hidden: prefs.hidden.filter((h) => h !== cmd) })
}

export function hideCmd(prefs: FreqPrefs, cmd: string): FreqPrefs {
  return sanitizePrefs({ pins: prefs.pins.filter((p) => p !== cmd), hidden: [...prefs.hidden, cmd] })
}

export function clearHidden(prefs: FreqPrefs): FreqPrefs {
  return { pins: prefs.pins, hidden: [] }
}

export function countCommands(history: readonly CmdEntry[]): Map<string, { count: number; last: number }> {
  const map = new Map<string, { count: number; last: number }>()
  for (const e of history) {
    const cmd = normalizeCmd(e.cmd)
    if (!isChipCommand(cmd)) continue
    const cur = map.get(cmd)
    if (cur) {
      cur.count += 1
      cur.last = Math.max(cur.last, e.at)
    } else map.set(cmd, { count: 1, last: e.at })
  }
  return map
}

export function rankCommands(history: readonly CmdEntry[], prefs: FreqPrefs, limit = FREQ_SHOWN_MAX): FreqChip[] {
  const counts = countCommands(history)
  const hidden = new Set(prefs.hidden)
  const pinned: FreqChip[] = prefs.pins.filter((c) => isChipCommand(c) && !hidden.has(c)).map((cmd) => ({ cmd, count: counts.get(cmd)?.count ?? 0, pinned: true }))
  const pinSet = new Set(pinned.map((p) => p.cmd))
  const rest = [...counts.entries()]
    .filter(([cmd, v]) => v.count >= FREQ_MIN_COUNT && !hidden.has(cmd) && !pinSet.has(cmd))
    .sort((a, b) => b[1].count - a[1].count || b[1].last - a[1].last || a[0].localeCompare(b[0]))
    .map(([cmd, v]) => ({ cmd, count: v.count, pinned: false }))
  return [...pinned, ...rest].slice(0, Math.max(limit, pinned.length))
}

export function stripVisible(chipCount: number, hiddenCount: number): boolean {
  return chipCount > 0 || hiddenCount > 0
}
