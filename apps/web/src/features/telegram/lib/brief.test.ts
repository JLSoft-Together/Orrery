import { describe, expect, it } from 'vitest'
import { parseTelegramBrief, sanitizeTelegramPatch } from '@ccm/shared'

describe('telegram brief settings', () => {
  it('accepts only the offered hour steps', () => {
    expect(parseTelegramBrief({ morning: true, hours: 2 })).toEqual({ morning: true, hours: 2 })
    expect(parseTelegramBrief({ morning: true, hours: 3 })).toBeNull()
    expect(parseTelegramBrief({ morning: 'yes', hours: 0 })).toBeNull()
    expect(parseTelegramBrief(null)).toBeNull()
  })

  it('passes through the settings patch', () => {
    expect(sanitizeTelegramPatch({ brief: { morning: false, hours: 4, extra: 1 } })).toEqual({ brief: { morning: false, hours: 4 } })
    expect(sanitizeTelegramPatch({ brief: { morning: false, hours: 8 } })).toBeNull()
  })
})
