import type { JinLibModule } from '../../../core/lib/jinKit'

export const LIB_LIMIT = 12
const LIB_PREFIX = /^\s*lib\s+(.+)$/i
const SAFE_ID = /^[A-Za-z0-9][A-Za-z0-9._/-]*$/

export const foldText = (s: string): string =>
  s
    .toLowerCase()
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(/đ/g, 'd')

export function parseLibQuery(query: string): string | null {
  const m = LIB_PREFIX.exec(query)
  const text = m?.[1]?.trim()
  return text ? text : null
}

export function showCommand(id: string): string | null {
  return SAFE_ID.test(id) ? `node ~/.claude/jin/scripts/lib.mjs show ${id}` : null
}

export function scoreModule(m: JinLibModule, tokens: readonly string[]): number {
  const id = foldText(m.id)
  const name = id.slice(id.lastIndexOf('/') + 1)
  const platform = foldText(m.platform)
  const tags = m.tags.map(foldText)
  const summary = foldText(m.summary)
  let total = 0
  for (const tok of tokens) {
    let s = 0
    if (name === tok) s = 10
    else if (name.includes(tok)) s = 6
    else if (id.includes(tok)) s = 4
    else if (tags.some((t) => t === tok)) s = 5
    else if (tags.some((t) => t.includes(tok))) s = 3
    else if (platform === tok) s = 2
    else if (summary.includes(tok)) s = 2
    if (s === 0) return 0
    total += s
  }
  return total
}

export function matchModules(modules: readonly JinLibModule[], text: string, limit = LIB_LIMIT): JinLibModule[] {
  const tokens = foldText(text).split(/\s+/).filter(Boolean)
  if (!tokens.length) return []
  return modules
    .map((m) => ({ m, s: scoreModule(m, tokens) }))
    .filter((x) => x.s > 0)
    .sort((a, b) => b.s - a.s || a.m.id.localeCompare(b.m.id))
    .slice(0, limit)
    .map((x) => x.m)
}
