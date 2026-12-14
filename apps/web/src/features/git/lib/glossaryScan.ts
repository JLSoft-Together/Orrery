import type { JinGlossaryRow } from '../../../core/lib/jinKit'
import type { DiffFile } from './diff'

export interface GlossaryRule {
  term: string
  use: string
  re: RegExp
}

export interface GlossaryHit {
  path: string
  line: number
  term: string
  use: string
  text: string
}

export const MAX_HITS = 100
const SKIP_PATH = /(^|\/)(package-lock\.json|pnpm-lock\.yaml|yarn\.lock|Cargo\.lock)$|\.(lock|svg|map|min\.js|png|jpe?g|webp|woff2?)$/i

const stripMd = (s: string): string => s.replace(/\*\*|`|"|“|”/g, '').replace(/\s+/g, ' ').trim()
const escapeRe = (s: string): string => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

export function termsOf(cell: string): string[] {
  return stripMd(cell)
    .split(/\s+·\s+|\s+\/\s+|,\s+/)
    .map((t) => t.replace(/\s*\(.*?\)\s*/g, ' ').trim())
    .filter((t) => t && /\p{L}/u.test(t))
}

export function buildRules(rows: readonly JinGlossaryRow[]): GlossaryRule[] {
  const seen = new Set<string>()
  const out: GlossaryRule[] = []
  for (const row of rows) {
    if (!row.strict) continue
    const use = stripMd(row.use)
    for (const term of termsOf(row.avoid)) {
      const key = term.toLowerCase()
      if (seen.has(key)) continue
      seen.add(key)
      out.push({ term, use, re: new RegExp(`(?<![\\p{L}\\p{N}_])${escapeRe(term)}(?![\\p{L}\\p{N}_])`, 'iu') })
    }
  }
  return out
}

export function dropQuoted(line: string): string {
  return line.replace(/`[^`]*`/g, ' ').replace(/"[^"\n]*"|“[^”\n]*”/g, ' ')
}

export function scanLine(line: string, rules: readonly GlossaryRule[]): GlossaryRule[] {
  const text = dropQuoted(line)
  if (!text.trim()) return []
  return rules.filter((r) => r.re.test(text))
}

export function scanDiff(files: readonly DiffFile[], rules: readonly GlossaryRule[], limit = MAX_HITS): GlossaryHit[] {
  const out: GlossaryHit[] = []
  if (!rules.length) return out
  for (const file of files) {
    if (file.binary || SKIP_PATH.test(file.path)) continue
    for (const hunk of file.hunks)
      for (const l of hunk.lines) {
        if (l.type !== 'add' || l.new === undefined) continue
        for (const r of scanLine(l.text, rules)) {
          out.push({ path: file.path, line: l.new, term: r.term, use: r.use, text: l.text.trim().slice(0, 160) })
          if (out.length >= limit) return out
        }
      }
  }
  return out
}

export function groupHits(hits: readonly GlossaryHit[]): Array<{ path: string; hits: GlossaryHit[] }> {
  const map = new Map<string, GlossaryHit[]>()
  for (const h of hits) {
    const list = map.get(h.path)
    if (list) list.push(h)
    else map.set(h.path, [h])
  }
  return [...map].map(([path, list]) => ({ path, hits: list }))
}
