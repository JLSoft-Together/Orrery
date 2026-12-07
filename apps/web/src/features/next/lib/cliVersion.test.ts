import { describe, expect, it } from 'vitest'
import { anyDiffers, cliRows, compareVersions, doctorCommand, updateCommand, VERIFIED_CLI } from './cliVersion'

describe('compareVersions', () => {
  it('compares numeric segments, not text', () => {
    expect(compareVersions('2.1.332', '2.1.289')).toBe(1)
    expect(compareVersions('0.162.0', '0.162.0')).toBe(0)
    expect(compareVersions('0.9.0', '0.162.0')).toBe(-1)
    expect(compareVersions('v2.1.289', '2.1.289')).toBe(0)
    expect(compareVersions('2.1', '2.1.0')).toBe(0)
    expect(compareVersions('2.1.289-beta.1', '2.1.289')).toBe(0)
  })
})

describe('cliRows', () => {
  it('flags an installed CLI that differs from the verified build', () => {
    const rows = cliRows({ claude: '2.1.332', codex: '0.169.0' })
    expect(rows.map((r) => [r.id, r.differs])).toEqual([
      ['claude', true],
      ['codex', true],
    ])
    expect(rows[0]!.verified).toBe(VERIFIED_CLI.claude)
    expect(anyDiffers(rows)).toBe(true)
  })

  it('shows no difference when both match', () => {
    const rows = cliRows({ claude: VERIFIED_CLI.claude, codex: VERIFIED_CLI.codex })
    expect(anyDiffers(rows)).toBe(false)
  })

  it('leaves a missing binary out, and a lone differing one still counts', () => {
    const rows = cliRows({ claude: null, codex: '0.169.0' })
    expect(rows.map((r) => r.id)).toEqual(['codex'])
    expect(anyDiffers(rows)).toBe(true)
  })

  it('returns nothing before the probe answered or when no binary exists', () => {
    expect(cliRows(null)).toEqual([])
    expect(cliRows(undefined)).toEqual([])
    expect(cliRows({ claude: null, codex: null })).toEqual([])
    expect(anyDiffers([])).toBe(false)
  })

  it('builds fixed commands, never taking text from the probe', () => {
    expect(updateCommand('claude')).toBe('claude update')
    expect(doctorCommand('codex')).toBe('codex doctor')
  })
})
