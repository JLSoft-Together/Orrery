import { describe, expect, it } from 'vitest'
import { workspaceAction } from '../../workspace/lib/workspaceKeys'
import { inboxKeyAction } from './useInboxGlobal'

const key = (code: string, mods: Partial<KeyboardEvent> = {}): KeyboardEvent =>
  ({ type: 'keydown', isComposing: false, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, code, getModifierState: () => false, ...mods }) as unknown as KeyboardEvent

describe('oldest wait chord', () => {
  it('is Cmd+J on macOS and Ctrl+Alt+J elsewhere, never plain Ctrl+J (newline in terminals)', () => {
    expect(workspaceAction(key('KeyJ', { metaKey: true }), true, false)).toEqual({ t: 'oldestWait' })
    expect(workspaceAction(key('KeyJ', { ctrlKey: true, altKey: true }), false, false)).toEqual({ t: 'oldestWait' })
    expect(workspaceAction(key('KeyJ', { ctrlKey: true }), false, false)).toBeNull()
    expect(workspaceAction(key('KeyJ', { ctrlKey: true }), true, false)).toBeNull()
    expect(workspaceAction(key('KeyJ', { metaKey: true, shiftKey: true }), true, false)).toBeNull()
  })

  it('routes to the global inbox handler', () => {
    expect(inboxKeyAction(key('KeyJ', { metaKey: true }), true)).toBe('oldest')
    expect(inboxKeyAction(key('KeyQ', { ctrlKey: true, altKey: true }), false)).toBe('next')
  })
})
