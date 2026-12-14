import { describe, expect, it } from 'vitest'
import { HANDED_OFF_KEEP_MS, handedOffState, handoffPrompt, isHandoffName, newestHandoff, parseHandoffList, parsePreview, PREVIEW_LINES } from './handoffMove'

describe('handoff names', () => {
  it('accepts HANDOFF markdown only, no separators or dots pairs', () => {
    expect(isHandoffName('HANDOFF-2026-12-15.md')).toBe(true)
    expect(isHandoffName('../HANDOFF.md')).toBe(false)
    expect(isHandoffName('HANDOFF/a.md')).toBe(false)
    expect(isHandoffName('HANDOFF\\a.md')).toBe(false)
    expect(isHandoffName('PLAN.md')).toBe(false)
    expect(isHandoffName('HANDOFF..md')).toBe(false)
  })
})

describe('parseHandoffList', () => {
  it('drops bad rows, sorts newest first, keeps 5', () => {
    const rows = [
      ...Array.from({ length: 7 }, (_, i) => ({ name: `HANDOFF-${i}.md`, modifiedAt: 1000 + i, bytes: 10 })),
      { name: 'x.md', modifiedAt: 5000, bytes: 1 },
      { name: 'HANDOFF-bad.md', modifiedAt: 'no', bytes: 1 },
      null,
    ]
    const out = parseHandoffList(rows)
    expect(out.map((e) => e.name)).toEqual(['HANDOFF-6.md', 'HANDOFF-5.md', 'HANDOFF-4.md', 'HANDOFF-3.md', 'HANDOFF-2.md'])
    expect(newestHandoff(out)?.name).toBe('HANDOFF-6.md')
    expect(newestHandoff([])).toBeNull()
    expect(parseHandoffList('nope')).toEqual([])
  })
})

describe('parsePreview', () => {
  it('needs ok and lines, caps at 15 lines', () => {
    expect(parsePreview({ ok: false })).toBeNull()
    expect(parsePreview(null)).toBeNull()
    const out = parsePreview({ ok: true, lines: Array.from({ length: 30 }, (_, i) => `l${i}`) })
    expect(out).toHaveLength(PREVIEW_LINES)
    expect(parsePreview({ ok: true, lines: ['a', 3, 'b'] })).toEqual(['a', 'b'])
  })
})

describe('prompt and handed-off label', () => {
  it('builds the read line from the file name only', () => {
    expect(handoffPrompt('HANDOFF-a.md')).toBe('Read .planning/HANDOFF-a.md and continue the work from where it stops.')
  })
  it('keeps the label for 1 hour, then only suggests closing', () => {
    expect(handedOffState(undefined, 5)).toBe('none')
    expect(handedOffState(1000, 1000 + HANDED_OFF_KEEP_MS - 1)).toBe('kept')
    expect(handedOffState(1000, 1000 + HANDED_OFF_KEEP_MS)).toBe('expired')
  })
})
