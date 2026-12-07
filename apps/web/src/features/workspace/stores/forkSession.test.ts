import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useWorkspaceStore } from './workspace'

const SOURCE = '0f8fad5b-d9cb-469f-a165-70867728950e'

describe('forkSession', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('opens a claude pane that forks the source with its own session id and name', () => {
    const ws = useWorkspaceStore()
    const pane = ws.forkSession('claude', 'F:/work/x', SOURCE, 'orrery')!
    expect(pane.fork).toBe(true)
    expect(pane.resume).toBe(SOURCE)
    expect(pane.agentSessionId).toBe(pane.mintedSession)
    expect(pane.agentSessionId).not.toBe(SOURCE)
    expect(pane.sessionName).toBe('orrery (fork)')
    expect(ws.panes.map((p) => p.key)).toContain(pane.key)
  })

  it('codex forks without a minted id or a name', () => {
    const ws = useWorkspaceStore()
    const pane = ws.forkSession('codex', 'F:/work/x', SOURCE, 'launcher')!
    expect(pane.fork).toBe(true)
    expect(pane.agentSessionId).toBeUndefined()
    expect(pane.mintedSession).toBeUndefined()
    expect(pane.sessionName).toBeUndefined()
  })

  it('refuses a missing or invalid session id and non-agent presets', () => {
    const ws = useWorkspaceStore()
    expect(ws.forkSession('claude', 'F:/work/x', 'nope')).toBeNull()
    expect(ws.forkSession('shell', 'F:/work/x', SOURCE)).toBeNull()
    expect(ws.forkSession('deepseek', 'F:/work/x', SOURCE)).toBeNull()
    expect(ws.panes).toHaveLength(0)
  })

  it('launch passes the picked name to a new claude pane only once', () => {
    const ws = useWorkspaceStore()
    ws.pendingName = 'quota-fix'
    const a = ws.launch('claude', 'F:/work/x')!
    expect(a.sessionName).toBe('quota-fix')
    expect(ws.pendingName).toBeNull()
    const b = ws.launch('claude', 'F:/work/y')!
    expect(b.sessionName).toBeUndefined()
    ws.pendingName = 'x'
    expect(ws.launch('codex', 'F:/work/z')!.sessionName).toBeUndefined()
  })
})
