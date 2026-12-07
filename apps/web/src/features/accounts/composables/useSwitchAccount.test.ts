import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import type { TerminalSession } from '@ccm/shared'
import type { Pane } from '../../workspace/stores/workspace'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useToastsStore } from '../../../core/stores/toasts'
import { useAccountsStore } from '../stores/accounts'

const fake = vi.hoisted(() => ({ panes: [] as unknown[], activeKey: 'p1' as string | null, update: vi.fn(), requestRestart: vi.fn(), insertInto: vi.fn() }))

vi.mock('../lib/bridge', () => ({
  hasAccounts: true,
  accountsList: vi.fn(async () => null),
  onAccountsLogin: () => () => {},
  onAccountsChanged: () => () => {},
}))

vi.mock('../../workspace/stores/workspace', async (orig) => ({ ...(await orig<object>()), useWorkspaceStore: () => fake }))

const { useSwitchAccount } = await import('./useSwitchAccount')

const pane = (over: Partial<Pane> = {}): Pane => ({ key: 'p1', kind: 'term', preset: 'claude', state: 'running', terminalId: 't1', agentSessionId: 's1', ...over }) as Pane

function term(over: Partial<TerminalSession> = {}): TerminalSession {
  return { id: 't1', title: 't', status: 'idle', processId: 11, claudeSessionId: 's1', ...over } as TerminalSession
}

function setup(p: Pane, t: TerminalSession | null = term()): ReturnType<typeof useSwitchAccount> {
  setActivePinia(createPinia())
  fake.panes = [p]
  fake.update.mockReset()
  fake.requestRestart.mockReset()
  const accounts = useAccountsStore()
  accounts.groups = {
    claude: { pick: 'system', list: [{ id: 'system', email: null, plan: null, loggedIn: true, homeKey: 'system' }, { id: 'a1', email: 'a@x.io', plan: null, loggedIn: true, homeKey: 'a1' }] },
    codex: { pick: 'system', list: [{ id: 'system', email: null, plan: null, loggedIn: true, homeKey: 'system' }] },
  }
  const terminals = useTerminalsStore()
  if (t) terminals.upsert(t)
  return useSwitchAccount()
}

describe('useSwitchAccount', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('switches an idle pane once: update with the account then one restart', () => {
    const sw = setup(pane())
    expect(sw.switchPane('p1', 'a1')).toBe(true)
    expect(fake.update).toHaveBeenCalledTimes(1)
    expect(fake.update).toHaveBeenCalledWith('p1', { account: 'a1' })
    expect(fake.requestRestart).toHaveBeenCalledTimes(1)
    expect(fake.requestRestart).toHaveBeenCalledWith('p1')
  })

  it('does not restart while the agent works, and says why', () => {
    const sw = setup(pane(), term({ status: 'working' }))
    expect(sw.switchPane('p1', 'a1')).toBe(false)
    expect(fake.update).not.toHaveBeenCalled()
    expect(fake.requestRestart).not.toHaveBeenCalled()
    expect(useToastsStore().list).toHaveLength(1)
  })

  it('blocks a session that another live process holds', () => {
    const sw = setup(pane())
    useTerminalsStore().upsert(term({ id: 't2', processId: 22 }))
    expect(sw.blockFor(pane(), 'a1')).toBe('elsewhere')
    expect(sw.switchPane('p1', 'a1')).toBe(false)
    expect(fake.requestRestart).not.toHaveBeenCalled()
  })

  it('a second click after the first does not restart again', () => {
    const p = pane()
    const sw = setup(p)
    fake.update.mockImplementation((_k: string, patch: Partial<Pane>) => Object.assign(p, patch))
    expect(sw.switchPane('p1', 'a1')).toBe(true)
    expect(sw.switchPane('p1', 'a1')).toBe(false)
    expect(fake.requestRestart).toHaveBeenCalledTimes(1)
  })

  it('refuses a shell pane and the account it already uses', () => {
    const sw = setup(pane({ preset: 'shell' }))
    expect(sw.switchPane('p1', 'a1')).toBe(false)
    const sw2 = setup(pane({ account: 'a1' } as Partial<Pane>))
    expect(sw2.switchPane('p1', 'a1')).toBe(false)
    expect(fake.requestRestart).not.toHaveBeenCalled()
  })

  it('needs a session to resume', () => {
    const sw = setup(pane({ agentSessionId: undefined }))
    expect(sw.switchPane('p1', 'a1')).toBe(false)
  })

  it('continueWith cancels the schedule, sets the prefill and never submits', () => {
    const sw = setup(pane(), term({ status: 'working', limitHit: { at: '2026-01-01T00:00:00Z' } }))
    const cancel = vi.fn()
    expect(sw.continueWith('p1', 'a1', { text: ' tiếp tục ', onReady: cancel })).toBe(true)
    expect(cancel).toHaveBeenCalledTimes(1)
    expect(fake.update).toHaveBeenCalledWith('p1', { account: 'a1', prefill: 'tiếp tục' })
    expect(fake.requestRestart).toHaveBeenCalledTimes(1)
    expect(fake.insertInto).not.toHaveBeenCalled()
  })

  it('continueWith keeps the schedule when the switch is refused', () => {
    const sw = setup(pane(), term({ status: 'working' }))
    const cancel = vi.fn()
    expect(sw.continueWith('p1', 'a1', { text: 'x', onReady: cancel })).toBe(false)
    expect(cancel).not.toHaveBeenCalled()
  })

  it('next picks the target by quota, and warns when none is left', () => {
    const sw = setup(pane())
    expect(sw.next('p1')).toBe(true)
    expect(fake.update).toHaveBeenCalledWith('p1', { account: 'a1' })
    const sw2 = setup(pane(), term({ limitHit: { at: 'x', resetsAt: new Date(Date.now() + 60_000).toISOString() } }))
    useAccountsStore().setLimits('claude', { a1: { usedPct: 100, resetsAt: Date.now() + 60_000 } })
    expect(sw2.next('p1')).toBe(false)
    expect(fake.requestRestart).toHaveBeenCalledTimes(0)
  })
})
