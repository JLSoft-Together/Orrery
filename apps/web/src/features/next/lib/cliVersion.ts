import { compareVersions } from '../../../core/lib/version'

export { compareVersions }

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
  outdated: boolean
  newer: boolean
}

export function cliRows(versions: CliVersions | null | undefined): CliRow[] {
  if (!versions) return []
  const rows: CliRow[] = []
  for (const id of CLI_IDS) {
    const installed = versions[id]
    if (typeof installed !== 'string' || !/\d/.test(installed)) continue
    const cmp = compareVersions(installed, VERIFIED_CLI[id])
    rows.push({ id, installed, verified: VERIFIED_CLI[id], outdated: cmp < 0, newer: cmp > 0 })
  }
  return rows
}

export const anyOutdated = (rows: readonly CliRow[]): boolean => rows.some((r) => r.outdated)

export const updateCommand = (id: CliId): string => `${id} update`

export const doctorCommand = (id: CliId): string => `${id} doctor`
