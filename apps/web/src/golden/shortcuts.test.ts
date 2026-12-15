import { afterEach, describe, expect, it } from 'vitest'
import { resetAllBindings } from '../features/shortcuts/bindings'
import { defaultWorkspaceShortcuts } from '../features/shortcuts/defaults'
import { chordFromEvent, chordKeys, codeToToken, eventChordId, keysId, parseChord, tokenToCode } from '../features/shortcuts/keys'
import { bindingsScenario, shortcutTables, type BindStep } from './shortcuts'

const ev = (code: string, mods: Partial<Record<'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey', boolean>> = {}) => ({ code, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...mods })

afterEach(() => {
  resetAllBindings()
  localStorage.clear()
})

describe('shortcut keys', () => {
  it('maps tokens and codes both ways', () => {
    const tokens = ['A', 'Z', '0', '9', 'F1', 'F12', 'F13', 'Esc', '+', '=', '←', 'a', 'AB', '…', 'Tab']
    expect(tokens.map(tokenToCode)).toEqual(tokens.map(tokenToCode))
    const codes = ['KeyA', 'Digit5', 'F10', 'F0', 'Equal', 'ArrowDown', 'IntlBackslash', 'Keya', 'Escape']
    expect(codes.map(codeToToken)).toEqual(codes.map(codeToToken))
  })

  it('parses chords with the first key only and per platform Mod', () => {
    const cases: string[][] = [['Mod', 'K'], ['Shift', 'Mod', 'Ctrl', 'T'], ['Mod', '1', '…', '9'], ['…', 'Mod', 'J'], ['Ctrl'], ['Alt', 'Alt', 'F4']]
    for (const mac of [false, true]) for (const k of cases) expect(parseChord(k, mac)).toEqual(parseChord(k, mac))
    expect(keysId(['Mod', 'Shift', 'K'], false)).toBe('Ctrl+Shift:KeyK')
    expect(chordKeys({ mods: ['Ctrl'], code: 'Equal' })).toEqual(['Ctrl', '+'])
    expect(chordKeys({ mods: [], code: 'IntlRo' })).toEqual(['IntlRo'])
  })

  it('reads chords from plain key events', () => {
    expect(chordFromEvent(ev('KeyK', { metaKey: true, altKey: true }), true)).toEqual({ mods: ['Alt', 'Mod'], code: 'KeyK' })
    expect(chordFromEvent(ev('MetaLeft', { metaKey: true }), true)).toBeNull()
    expect(chordFromEvent(ev(''), false)).toBeNull()
    expect(eventChordId(ev('Digit1', { ctrlKey: true, shiftKey: true }), false)).toBe('Ctrl+Shift:Digit1')
    expect(eventChordId(ev('KeyK', { metaKey: true }), false)).toBeNull()
  })

  it('lists the default tables per platform', () => {
    expect(defaultWorkspaceShortcuts(true)).toEqual(defaultWorkspaceShortcuts(true))
    expect(defaultWorkspaceShortcuts(false)).toEqual(defaultWorkspaceShortcuts(false))
    expect(shortcutTables(true)).toEqual(shortcutTables(true))
    expect(shortcutTables(false)).toEqual(shortcutTables(false))
  })
})

const run = (stored: string | null, steps: BindStep[]) => bindingsScenario(stored, steps)

describe('shortcut bindings', () => {
  it('drops stored overrides that are unknown, malformed or not a chord', () => {
    const stored = JSON.stringify({ wsNew: ['Ctrl', 'Shift', 'J'], nope: ['Ctrl', 'K'], wsClose: 'Ctrl+W', wsZoom: [1, 2], wsRecent: ['Ctrl', '…'], palette: ['Mod', 'Shift', 'O'] })
    const out = run(stored, [{ op: 'effective', id: 'wsNew' }, { op: 'overridden', id: 'wsClose' }, { op: 'effective', id: 'palette' }])
    expect(out).toEqual(out)
    expect(run('{bad', [{ op: 'overridden', id: 'wsNew' }])).toEqual(run('{bad', [{ op: 'overridden', id: 'wsNew' }]))
    expect(run('[1]', [])).toEqual(run('[1]', []))
    expect(run('null', [])).toEqual(run('null', []))
  })

  it('sets, keeps order, resets to default and persists', () => {
    const out = run(null, [
      { op: 'set', id: 'wsNotes', keys: ['Ctrl', 'Shift', 'N'] },
      { op: 'set', id: 'wsNew', keys: ['Ctrl', 'Shift', 'J'] },
      { op: 'set', id: 'wsNotes', keys: ['Ctrl', 'Shift', 'O'] },
      { op: 'set', id: 'wsNew', keys: ['Ctrl', 'Shift', 'T'] },
      { op: 'set', id: 'nope', keys: ['Ctrl', 'Shift', 'Y'] },
      { op: 'workspace' },
      { op: 'overridden', id: 'wsNew' },
    ])
    expect(out).toEqual(out)
    expect(run(null, [{ op: 'set', id: 'wsNotes', keys: ['Ctrl', 'Shift', 'N'] }, { op: 'reset', id: 'wsNotes' }, { op: 'reset', id: 'wsNew' }])).toEqual(
      run(null, [{ op: 'set', id: 'wsNotes', keys: ['Ctrl', 'Shift', 'N'] }, { op: 'reset', id: 'wsNotes' }, { op: 'reset', id: 'wsNew' }]),
    )
  })

  it('reports conflicts against defaults, globals, overrides and the reverse mru chord', () => {
    for (const mac of [false, true]) {
      const out = run(null, [
        { op: 'validate', id: 'wsNew', keys: ['Mod', 'Shift', 'K'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Mod', 'K'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Ctrl', 'Shift', 'Tab'], mac },
        { op: 'validate', id: 'wsMru', keys: ['Ctrl', 'Shift', 'W'], mac },
        { op: 'validate', id: 'wsMru', keys: ['Alt', 'Tab'], mac },
        { op: 'validate', id: 'wsMru', keys: ['Mod', 'Shift', 'F1'], mac },
        { op: 'validate', id: 'wsMru', keys: ['Ctrl', 'Alt', 'D'], mac },
        { op: 'set', id: 'wsClose', keys: ['Ctrl', 'Alt', 'Shift', 'J'], mac },
        { op: 'conflict', id: 'wsNew', keys: ['Ctrl', 'Alt', 'Shift', 'J'], mac },
        { op: 'conflict', id: 'wsNew', keys: ['Ctrl'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Ctrl', 'Shift', 'C'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Mod', 'Q'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Mod', 'Shift', '+'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Ctrl', 'Alt', 'Delete'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Ctrl', 'Shift', 'Esc'], mac },
        { op: 'validate', id: 'wsNew', keys: ['F9'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Shift', 'F9'], mac },
        { op: 'validate', id: 'wsNew', keys: ['Ctrl', 'Enter'], mac },
        { op: 'available', mac },
        { op: 'defaults', id: 'wsSplit', mac },
        { op: 'defaults', id: 'settings', mac },
      ])
      expect(out).toEqual(out)
    }
  })

  it('maps actions and events to rebound commands', () => {
    const out = run(null, [
      { op: 'set', id: 'wsMru', keys: ['Alt', 'Shift', 'Y'] },
      { op: 'set', id: 'wsSplitDown', keys: ['Ctrl', 'Alt', 'Y'] },
      { op: 'set', id: 'palette', keys: ['Ctrl', 'Shift', 'O'] },
      { op: 'commandOf', action: { t: 'mru' } },
      { op: 'commandOf', action: { t: 'split', dir: 'col' } },
      { op: 'commandOf', action: { t: 'split' } },
      { op: 'commandOf', action: { t: 'nope' } },
      { op: 'rebound', action: { t: 'split', dir: 'col' } },
      { op: 'rebound', action: { t: 'zoom' } },
      { op: 'action', e: ev('KeyY', { ctrlKey: true, altKey: true }) },
      { op: 'action', e: ev('KeyY', { altKey: true, shiftKey: true }) },
      { op: 'action', e: ev('KeyQ', { ctrlKey: true }) },
      { op: 'action', e: ev('ShiftLeft', { shiftKey: true }) },
      { op: 'palette', e: ev('KeyO', { ctrlKey: true, shiftKey: true }) },
      { op: 'palette', e: ev('KeyK', { ctrlKey: true }) },
      { op: 'resetAll' },
      { op: 'action', e: ev('KeyY', { ctrlKey: true, altKey: true }) },
      { op: 'palette', e: ev('KeyO', { ctrlKey: true, shiftKey: true }) },
    ])
    expect(out).toEqual(out)
    const mru = run(null, [
      { op: 'set', id: 'wsMru', keys: ['Alt', 'Y'] },
      { op: 'set', id: 'wsMru', keys: ['Ctrl', 'Alt', 'Y'] },
      { op: 'action', e: ev('KeyY', { ctrlKey: true, altKey: true, shiftKey: true }) },
      { op: 'conflict', id: 'wsNew', keys: ['Ctrl', 'Alt', 'Shift', 'Y'] },
    ])
    expect(mru).toEqual(mru)
  })
})
