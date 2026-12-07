import { describe, expect, it } from 'vitest'
import { COMMANDS, REBINDABLE } from '../../shortcuts/bindings'
import { defaultWorkspaceShortcuts } from '../../shortcuts/defaults'
import { workspaceAction } from './workspaceKeys'

const key = (code: string, mods: Partial<KeyboardEvent> = {}): KeyboardEvent =>
  ({ type: 'keydown', isComposing: false, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, code, getModifierState: () => false, ...mods }) as unknown as KeyboardEvent

describe('accountNext shortcut', () => {
  it('Ctrl+Alt+A on Windows and Cmd+Alt+A on macOS', () => {
    expect(workspaceAction(key('KeyA', { ctrlKey: true, altKey: true }), false, false)).toEqual({ t: 'accountNext' })
    expect(workspaceAction(key('KeyA', { metaKey: true, altKey: true }), true, false)).toEqual({ t: 'accountNext' })
  })

  it('leaves the neighbouring chords alone', () => {
    expect(workspaceAction(key('KeyA', { ctrlKey: true, shiftKey: true }), false, false)).toEqual({ t: 'attention' })
    expect(workspaceAction(key('KeyA', { metaKey: true, shiftKey: true }), true, false)).toEqual({ t: 'attention' })
    expect(workspaceAction(key('KeyA', { ctrlKey: true, altKey: true }), true, false)).toBeNull()
    expect(workspaceAction(key('KeyA', { altKey: true }), false, false)).toBeNull()
  })

  it('is a rebindable command with a default on both platforms', () => {
    expect(COMMANDS.wsAccountNext).toEqual({ t: 'accountNext' })
    expect(REBINDABLE).toContain('wsAccountNext')
    expect(defaultWorkspaceShortcuts(false).find((d) => d.id === 'wsAccountNext')?.keys).toEqual(['Ctrl', 'Alt', 'A'])
    expect(defaultWorkspaceShortcuts(true).find((d) => d.id === 'wsAccountNext')?.keys).toEqual(['Alt', 'Mod', 'A'])
  })

  it('does not reuse another default chord', () => {
    for (const mac of [false, true]) {
      const same = defaultWorkspaceShortcuts(mac).filter((d) => d.keys.join('+') === defaultWorkspaceShortcuts(mac).find((x) => x.id === 'wsAccountNext')!.keys.join('+'))
      expect(same).toHaveLength(1)
    }
  })
})
