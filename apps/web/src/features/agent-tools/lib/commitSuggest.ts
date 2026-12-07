export const COMMIT_SUBJECT_MAX = 72

const LEADING = /^(?:#{1,6}\s+|>\s*|[-*+]\s+|\d+[.)]\s+|\[[ xX]\]\s+)+/

function clean(line: string): string {
  return line
    .replace(LEADING, '')
    .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
    .replace(/[*_`]+/g, '')
    .replace(/\s+/g, ' ')
    .trim()
}

export function suggestCommitMessage(reply: string | null | undefined): string {
  if (!reply) return ''
  let inFence = false
  for (const raw of reply.split(/\r?\n/)) {
    if (/^\s*(```|~~~)/.test(raw)) {
      inFence = !inFence
      continue
    }
    if (inFence) continue
    const line = clean(raw)
    if (!line || /^[-=_*]{3,}$/.test(line)) continue
    return cut(line.replace(/[.:;,\s]+$/, ''))
  }
  return ''
}

function cut(line: string): string {
  if (line.length <= COMMIT_SUBJECT_MAX) return line
  const head = line.slice(0, COMMIT_SUBJECT_MAX)
  const space = head.lastIndexOf(' ')
  const out = space >= COMMIT_SUBJECT_MAX / 2 ? head.slice(0, space) : head
  return out.replace(/[.:;,\s]+$/, '')
}
