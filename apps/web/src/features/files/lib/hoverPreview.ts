import type { ChangeKind, ChangesFile, FileView } from '../../../core/lib/preview'

export const HOVER_DELAY_MS = 400
export const HOVER_GRACE_MS = 250
export const WINDOW_ROWS = 8
const LINE_CHARS = 160

export interface PreviewRow {
  n: number
  text: string
  hit: boolean
}

export type GitPill = 'modified' | 'new' | 'clean'
export type Unavailable = 'secret' | 'tooLarge' | 'other'

const SECRET_NAMES = /^(\.env(\..*)?|\.envrc|\.npmrc|\.netrc|\.pypirc|key\.properties|local\.properties|google-services\.json|googleservice-info\.plist|id_(rsa|dsa|ecdsa|ed25519)(\.pub)?|credentials(\..*)?|secrets?(\..*)?|.*\.(pem|key|p12|pfx|jks|keystore|mobileprovision|secret|secrets|gpg|asc|kdbx))$/i
const SECRET_DIRS = new Set(['.ssh', '.aws', '.gnupg'])

const parts = (path: string): string[] => path.split(/[\\/]/).filter(Boolean)

export function isSecretPath(path: string): boolean {
  const segs = parts(path)
  const name = segs[segs.length - 1] ?? ''
  if (SECRET_NAMES.test(name) && !/^\.env\.(example|sample|template)$/i.test(name)) return true
  return segs.slice(0, -1).some((s) => SECRET_DIRS.has(s.toLowerCase()))
}

export function fileLabel(path: string): string {
  const segs = parts(path)
  return segs[segs.length - 1] ?? path
}

export function windowStart(total: number, line: number | undefined, size = WINDOW_ROWS): number {
  if (total <= size) return 1
  if (!line || line < 1) return 1
  const target = Math.min(line, total)
  const start = target - Math.floor((size - 1) / 2)
  return Math.max(1, Math.min(start, total - size + 1))
}

export function lineWindow(text: string, line: number | undefined, size = WINDOW_ROWS): PreviewRow[] {
  const lines = text.split(/\r\n|\r|\n/)
  if (lines.length > 1 && lines[lines.length - 1] === '') lines.pop()
  const start = windowStart(lines.length, line, size)
  const rows: PreviewRow[] = []
  for (let n = start; n < start + size && n <= lines.length; n++) {
    const raw = (lines[n - 1] ?? '').replace(/\t/g, '  ')
    rows.push({ n, text: raw.length > LINE_CHARS ? `${raw.slice(0, LINE_CHARS)}...` : raw, hit: n === line })
  }
  return rows
}

export function gitPill(res: ChangesFile): GitPill | null {
  if (!res.ok) return null
  const kind: ChangeKind | null = res.kind
  if (kind === null) return 'clean'
  return kind === 'untracked' || kind === 'added' ? 'new' : 'modified'
}

export function unavailableOf(view: FileView | null): Unavailable | null {
  if (!view) return 'other'
  if (view.kind === 'text') return null
  return view.kind === 'too-large' ? 'tooLarge' : 'other'
}

export interface PreviewPlacement {
  left: number
  top?: number
  bottom?: number
}

export function placePopover(x: number, y: number, vw: number, vh: number, width = 420): PreviewPlacement {
  const left = Math.max(8, Math.min(x, vw - width - 8))
  return y > vh * 0.6 ? { left, bottom: Math.max(8, vh - y + 14) } : { left, top: y + 16 }
}
