import { afterEach, describe, expect, it, vi } from 'vitest'
import { PREFS_HELD, PREFS_HELD_EVENT, prefsHeld, watchPrefsHeld } from './prefsHeld'

const box = (): Record<string, unknown> => window as unknown as Record<string, unknown>

afterEach(() => {
  delete box()[PREFS_HELD]
  prefsHeld.value = []
})

describe('watchPrefsHeld', () => {
  it('reads keys held before the app mounted and notices each batch once', () => {
    box()[PREFS_HELD] = { held: ['ccm.big'], notice: ['ccm.big'] }
    const seen: string[][] = []
    const off = watchPrefsHeld((keys) => seen.push(keys))
    expect(prefsHeld.value).toEqual(['ccm.big'])
    expect(seen).toEqual([['ccm.big']])
    box()[PREFS_HELD] = { held: ['ccm.big', 'ccm.huge'], notice: ['ccm.huge'] }
    window.dispatchEvent(new Event(PREFS_HELD_EVENT))
    window.dispatchEvent(new Event(PREFS_HELD_EVENT))
    expect(seen).toEqual([['ccm.big'], ['ccm.huge']])
    expect(prefsHeld.value).toEqual(['ccm.big', 'ccm.huge'])
    off()
    box()[PREFS_HELD] = { held: [], notice: ['ccm.x'] }
    window.dispatchEvent(new Event(PREFS_HELD_EVENT))
    expect(seen).toHaveLength(2)
  })

  it('ignores a missing or malformed box', () => {
    const notice = vi.fn()
    box()[PREFS_HELD] = { held: 'ccm.a', notice: [1, 'ccm.b'] }
    const off = watchPrefsHeld(notice)
    expect(prefsHeld.value).toEqual([])
    expect(notice).toHaveBeenCalledWith(['ccm.b'])
    off()
  })
})
