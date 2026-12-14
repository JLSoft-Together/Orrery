import { describe, expect, it } from 'vitest'
import { RemoteCommandError } from '../remote/types'
import { deepLinkView } from './deepLink'
import { viewOnlyFrom } from './paneActions'
import { canChat, canFull, deniedByRole, roleOf, withRole } from './role'

describe('device role', () => {
  it('reads the role from hello and treats an old desktop as full', () => {
    expect(roleOf({ role: 'view' })).toBe('view')
    expect(roleOf({ role: 'chat' })).toBe('chat')
    expect(roleOf({ role: 'full' })).toBe('full')
    expect(roleOf({})).toBe('full')
    expect(roleOf({ role: 'root' })).toBe('full')
    expect(roleOf(null)).toBe('full')
  })

  it('chat may send and answer but not edit, view may do neither', () => {
    expect([canChat('full', false), canFull('full', false)]).toEqual([true, true])
    expect([canChat('chat', false), canFull('chat', false)]).toEqual([true, false])
    expect([canChat('view', false), canFull('view', false)]).toEqual([false, false])
    expect([canChat('full', true), canFull('full', true)]).toEqual([false, false])
  })

  it('a view role makes the machine view only', () => {
    expect(viewOnlyFrom({ role: 'view' }, false)).toBe(true)
    expect(viewOnlyFrom({ role: 'chat' }, false)).toBe(false)
  })

  it('a role event updates hello and ignores junk', () => {
    expect(withRole({ name: 'PC', role: 'full' }, 'chat')).toEqual({ name: 'PC', role: 'chat' })
    expect(withRole(null, 'view')).toEqual({ role: 'view' })
    const hello = { role: 'chat' }
    expect(withRole(hello, 'admin')).toBe(hello)
  })

  it('knows a denial caused by the role', () => {
    expect(deniedByRole(new RemoteCommandError('denied', 'role'))).toBe(true)
    expect(deniedByRole(new RemoteCommandError('denied'))).toBe(false)
    expect(deniedByRole(null)).toBe(false)
  })
})

describe('deep link view', () => {
  it('asks to pair an unknown machine', () => {
    expect(deepLinkView({ known: false, found: true, fresh: true, waitedOut: true })).toBe('unpaired')
  })

  it('waits for a fresh summary before calling the pane gone', () => {
    expect(deepLinkView({ known: true, found: false, fresh: false, waitedOut: false })).toBe('waiting')
    expect(deepLinkView({ known: true, found: false, fresh: true, waitedOut: false })).toBe('gone')
    expect(deepLinkView({ known: true, found: false, fresh: false, waitedOut: true })).toBe('gone')
    expect(deepLinkView({ known: true, found: true, fresh: false, waitedOut: false })).toBe('ready')
  })
})
