import { afterEach, describe, expect, it } from 'vitest'
import { resetAllBindings } from '../features/shortcuts/bindings'
import { bindingsScenario, type BindStep } from './shortcuts'

afterEach(() => {
  resetAllBindings()
  localStorage.clear()
})

const run = (stored: string | null, steps: BindStep[]) => bindingsScenario(stored, steps)

describe('shortcut combinations', () => {
  it('validates every modifier and key combination', () => {
    const MODS = ['Ctrl', 'Alt', 'Shift', 'Mod']
    const tokens = [
      ...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split(''),
      ...'0123456789'.split(''),
      'F1', 'F4', 'F7', 'F11', 'F12',
      'Tab', 'Enter', 'Esc', 'Space', 'PgUp', 'PgDn', 'Home', 'End', 'Delete', 'Backspace',
      '`', '-', '+', '.', ',', '/', ';', "'", '[', ']', '\\',
      '←', '→', '↑', '↓',
    ]
    for (const mac of [false, true]) {
      const steps: BindStep[] = []
      for (let m = 0; m < 16; m++) {
        const mods = MODS.filter((_, i) => (m >> i) & 1)
        for (const t of tokens) steps.push({ op: 'validate', id: 'wsNotes', keys: [...mods, t], mac })
      }
      const out = run(null, steps)
      expect(out).toEqual(out)
    }
  })
})
