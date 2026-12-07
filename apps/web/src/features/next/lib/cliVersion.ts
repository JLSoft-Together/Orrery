export type CliId = 'claude' | 'codex'

export interface CliVersions {
  claude: string | null
  codex: string | null
}

export const VERIFIED_CLI: Record<CliId, string> = { claude: '2.1.289', codex: '0.162.0' }

export const CLI_IDS: readonly CliId[] = ['claude', 'codex']

export interface CliRow {
  id: CliId
  installed: string
  verified: string
  differs: boolean
}

function parts(v: string): number[] {
  return v
    .trim()
    .replace(/^v/i, '')
    .split(/[-+]/)[0]!
    .split('.')
    .map((n) => Number.parseInt(n, 10))
}

export function compareVersions(a: string, b: string): number {
  const x = parts(a)
  const y = parts(b)
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const d = (x[i] || 0) - (y[i] || 0)
    if (d !== 0) return d < 0 ? -1 : 1
  }
  return 0
}

export function cliRows(versions: CliVersions | null | undefined): CliRow[] {
  if (!versions) return []
  const rows: CliRow[] = []
  for (const id of CLI_IDS) {
    const installed = versions[id]
    if (typeof installed !== 'string' || !/\d/.test(installed)) continue
    rows.push({ id, installed, verified: VERIFIED_CLI[id], differs: compareVersions(installed, VERIFIED_CLI[id]) !== 0 })
  }
  return rows
}

export const anyDiffers = (rows: readonly CliRow[]): boolean => rows.some((r) => r.differs)

export const updateCommand = (id: CliId): string => `${id} update`

export const doctorCommand = (id: CliId): string => `${id} doctor`
