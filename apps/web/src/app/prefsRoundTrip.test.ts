import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { startTheme, THEME_MIGRATION } from '../core/lib/themes'
import { legacyRows, LEGACY_KEY, MIGRATED_KEY, readLegacy } from '../features/prompts/lib/legacyPrompts'
import { normalizeBody, SCOPE_ALL } from '../features/prompts/lib/promptModel'
import { readReminder, TOKEN_REMINDER_KEY } from '../features/settings/lib/backup'
import { MRU_KEY, readMru } from '../features/workspace/lib/projectSwitcher'

const DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../core/crates/core-prefs/tests/fixtures/roundtrip')
const load = (name: string): unknown => JSON.parse(readFileSync(path.join(DIR, name), 'utf8'))

type LegacyPrompt = { name: string; text: string; scope: string }
type PrefsFile = { format: string; version: number; values: Record<string, string> }

const file = load('prefs.json') as PrefsFile
const expected = load('expected.json') as Record<string, unknown>
const values = file.values

function storageOf(entries: Record<string, string>): Pick<Storage, 'getItem'> {
  return { getItem: (k: string) => (Object.prototype.hasOwnProperty.call(entries, k) ? (entries[k] as string) : null) }
}

afterEach(() => localStorage.clear())

describe('prefs.json written by core-prefs reads back through the web store read functions', () => {
  it('is the orrery-prefs format and covers every key Rust wrote', () => {
    expect(file.format).toBe('orrery-prefs')
    expect(file.version).toBe(1)
    expect(Object.keys(values).sort()).toEqual(Object.keys(expected).sort())
  })

  it('text key: ccm.theme', () => {
    expect(startTheme(values['ccm.theme'] ?? null, THEME_MIGRATION, false).theme).toBe(expected['ccm.theme'])
  })

  it('json key with unicode: ccm.prompts', () => {
    const want = (expected[LEGACY_KEY] as LegacyPrompt[]).map((p) => ({
      title: p.name.trim(),
      body: normalizeBody(p.text),
      scope: p.scope === 'global' ? SCOPE_ALL : p.scope,
    }))
    expect(legacyRows(values[LEGACY_KEY] ?? null)).toEqual(want)
  })

  it('flag key: ccm.prompts.coreMigrated', () => {
    for (const [k, v] of Object.entries(values)) localStorage.setItem(k, v)
    expect(expected[MIGRATED_KEY]).toBe(true)
    expect(readLegacy()).toEqual([])
    localStorage.removeItem(MIGRATED_KEY)
    expect(readLegacy()).toHaveLength((expected[LEGACY_KEY] as unknown[]).length)
  })

  it('json string list: ccm.backup.tokenReminder', () => {
    expect(readReminder(storageOf(values))).toEqual(expected[TOKEN_REMINDER_KEY])
  })

  it('json object list: ccm.workspace.projectMru', () => {
    expect(readMru(values[MRU_KEY] ?? null)).toEqual(expected[MRU_KEY])
  })
})
