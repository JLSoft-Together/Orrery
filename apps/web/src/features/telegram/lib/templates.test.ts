import { describe, expect, it } from 'vitest'
import { parseTelegramTemplates, readTelegramTemplates, sanitizeTelegramPatch, TELEGRAM_TEMPLATES_MAX, type TelegramTemplate } from '@ccm/shared'
import { draftError, moveTemplate, newTemplateId, removeTemplate, saveTemplate } from './templates'

const seq = (...n: number[]) => {
  let i = 0
  return () => n[i++ % n.length]!
}

describe('telegram reply templates', () => {
  it('adds, edits, moves and removes', () => {
    const a = saveTemplate([], null, '  Go  on ', ' yes, go on \r\n ', seq(0))
    expect(a).toEqual([{ id: 'aaaaaa', label: 'Go on', text: 'yes, go on' }])
    const b = saveTemplate(a as TelegramTemplate[], null, 'Stop', 'stop here', seq(0.99))
    expect((b as TelegramTemplate[]).map((t) => t.label)).toEqual(['Go on', 'Stop'])
    const list = b as TelegramTemplate[]
    const edited = saveTemplate(list, list[0]!.id, 'Continue', 'go on please')
    expect((edited as TelegramTemplate[])[0]).toEqual({ id: list[0]!.id, label: 'Continue', text: 'go on please' })
    expect(moveTemplate(list, list[1]!.id, -1).map((t) => t.label)).toEqual(['Stop', 'Go on'])
    expect(moveTemplate(list, list[1]!.id, 1)).toEqual(list)
    expect(removeTemplate(list, list[0]!.id)).toEqual([list[1]])
  })

  it('refuses empty, too long and too many', () => {
    expect(draftError('', 'x')).toBe('label')
    expect(draftError('x'.repeat(25), 'x')).toBe('label')
    expect(draftError('ok', ' ')).toBe('text')
    expect(draftError('ok', 'x'.repeat(201))).toBe('text')
    expect(draftError('ok', 'x'.repeat(200))).toBeNull()
    const full = Array.from({ length: TELEGRAM_TEMPLATES_MAX }, (_, i) => ({ id: `t${i}`, label: 'L', text: 'x' }))
    expect(saveTemplate(full, null, 'L', 'x')).toBe('full')
  })

  it('makes short unique ids', () => {
    const id = newTemplateId([{ id: 'aaaaaa', label: 'L', text: 'x' }], seq(0, 0, 0, 0, 0, 0, 0.5))
    expect(id).not.toBe('aaaaaa')
    expect(id).toMatch(/^[a-z0-9]{6}$/)
    expect(`tp:${'x'.repeat(12)}`.length).toBeLessThanOrEqual(64)
  })

  it('patches and state keep only valid templates', () => {
    expect(sanitizeTelegramPatch({ templates: [{ id: 'a1', label: 'Go', text: 'go on' }] })).toEqual({ templates: [{ id: 'a1', label: 'Go', text: 'go on' }] })
    expect(sanitizeTelegramPatch({ templates: [{ id: 'bad id', label: 'Go', text: 'go' }] })).toBeNull()
    expect(sanitizeTelegramPatch({ templates: 'x' })).toBeNull()
    expect(parseTelegramTemplates([])).toEqual([])
    expect(readTelegramTemplates([{ id: 'a', label: 'A', text: 'a' }, { id: 'a', label: 'B', text: 'b' }, null])).toEqual([{ id: 'a', label: 'A', text: 'a' }])
  })
})
