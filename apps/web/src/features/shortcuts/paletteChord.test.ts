import { beforeEach, describe, expect, it } from 'vitest'
import { resetAllBindings, setBinding, findConflict } from './bindings'
import { paletteShortcutText } from './lib/shortcuts'
import { isTermPaletteChord } from './paletteChord'

const ev = (over: Partial<{ key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean; shiftKey: boolean }>) => ({ key: 'K', ctrlKey: false, metaKey: false, altKey: false, shiftKey: true, ...over })

describe('terminal palette chord', () => {
  beforeEach(() => {
    localStorage.clear()
    resetAllBindings()
  })

  it('is Ctrl+Shift+K on Windows and Linux, Cmd+Shift+K on macOS', () => {
    expect(isTermPaletteChord(ev({ ctrlKey: true }), false)).toBe(true)
    expect(isTermPaletteChord(ev({ metaKey: true }), true)).toBe(true)
    expect(isTermPaletteChord(ev({ metaKey: true }), false)).toBe(false)
    expect(isTermPaletteChord(ev({ ctrlKey: true }), true)).toBe(false)
  })

  it('leaves plain Ctrl+K and other combos to the shell', () => {
    expect(isTermPaletteChord(ev({ ctrlKey: true, shiftKey: false, key: 'k' }), false)).toBe(false)
    expect(isTermPaletteChord(ev({ ctrlKey: true, altKey: true }), false)).toBe(false)
    expect(isTermPaletteChord(ev({ ctrlKey: true, key: 'J' }), false)).toBe(false)
    expect(isTermPaletteChord(ev({ ctrlKey: true, metaKey: true }), false)).toBe(false)
  })

  it('shows the chord from the shortcut table, or the custom palette key when rebound', () => {
    expect(paletteShortcutText(false)).toBe('Ctrl+Shift+K')
    expect(paletteShortcutText(true)).toBe('⇧⌘K')
    expect(setBinding('palette', ['Ctrl', 'Shift', 'J'], false)).toEqual({ ok: true })
    expect(paletteShortcutText(false)).toBe('Ctrl+Shift+J')
  })

  it('reserves the chord against other commands', () => {
    expect(findConflict('wsNew', ['Ctrl', 'Shift', 'K'], false)).toBe('paletteTerm')
  })
})
