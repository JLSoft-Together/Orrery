export const JOB_MAX = 60

const LINK = /^https?:\/\/(?:www\.)?github\.com\/([\w.-]+)\/([\w.-]+)\/(?:pull|issues)\/(\d+)(?:[/?#].*)?$/i
const SHORT = /^([\w.-]+\/[\w.-]+)?#(\d+)$/

export function parseJob(raw: unknown): string | undefined {
  if (typeof raw !== 'string') return undefined
  const text = raw.replace(/\s+/g, ' ').trim()
  if (!text) return undefined
  const link = LINK.exec(text)
  if (link) return `${link[1]}/${link[2]}#${link[3]}`
  const short = SHORT.exec(text)
  if (short) return `${short[1] ?? ''}#${short[2]}`
  return text.length > JOB_MAX ? text.slice(0, JOB_MAX).trimEnd() : text
}

export const jobKey = (label: string): string => label.toLowerCase()

export function jobSuggestions(labels: readonly (string | undefined)[], limit = 8): string[] {
  const seen = new Map<string, { label: string; n: number; at: number }>()
  labels.forEach((label, at) => {
    if (!label) return
    const k = jobKey(label)
    const hit = seen.get(k)
    if (hit) hit.n++
    else seen.set(k, { label, n: 1, at })
  })
  return [...seen.values()].sort((a, b) => b.n - a.n || a.at - b.at).slice(0, limit).map((x) => x.label)
}

export function matchSuggestions(list: readonly string[], query: string): string[] {
  const q = query.trim().toLowerCase()
  return q ? list.filter((l) => l.toLowerCase().includes(q) && l.toLowerCase() !== q) : [...list]
}
