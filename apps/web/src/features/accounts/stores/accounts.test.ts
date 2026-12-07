import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import type { AccountLoginEvent, AccountOp, AccountsList } from '../lib/bridge'

const api = vi.hoisted(() => ({
  list: vi.fn(),
  add: vi.fn(),
  relogin: vi.fn(),
  cancel: vi.fn(),
  pick: vi.fn(),
  remove: vi.fn(),
  login: null as null | ((e: AccountLoginEvent) => void),
  changed: null as null | (() => void),
}))

vi.mock('../lib/bridge', () => ({
  hasAccounts: true,
  accountsList: () => api.list(),
  accountsAdd: (p: string) => api.add(p),
  accountsRelogin: (p: string, id: string) => api.relogin(p, id),
  accountsCancel: (p: string, id: string) => api.cancel(p, id),
  accountsPick: (p: string, pick: string) => api.pick(p, pick),
  accountsRemove: (p: string, id: string, inUse: string[]) => api.remove(p, id, inUse),
  onAccountsLogin: (h: (e: AccountLoginEvent) => void) => {
    api.login = h
    return () => {
      api.login = null
    }
  },
  onAccountsChanged: (h: () => void) => {
    api.changed = h
    return () => {
      api.changed = null
    }
  },
}))

import { useAccountsStore } from './accounts'
import { useToastsStore } from '../../../core/stores/toasts'

const ok: AccountOp = { ok: true }
const list = (over: Partial<AccountsList> = {}): AccountsList => ({
  claude: {
    pick: 'system',
    list: [
      { id: 'system', email: 'a@x.io', plan: 'max', loggedIn: true, homeKey: 'system' },
      { id: 'b1', email: 'b@x.io', plan: null, loggedIn: true, homeKey: 'b1' },
    ],
  },
  codex: { pick: 'system', list: [{ id: 'system', email: 'a@x.io', plan: null, loggedIn: true, homeKey: 'system' }] },
  ...over,
})

beforeEach(() => {
  setActivePinia(createPinia())
  for (const f of [api.list, api.add, api.relogin, api.cancel, api.pick, api.remove]) f.mockReset()
  api.list.mockResolvedValue(list())
  api.pick.mockResolvedValue(ok)
  api.cancel.mockResolvedValue(ok)
  api.relogin.mockResolvedValue(ok)
  api.login = null
  api.changed = null
})

describe('accounts store', () => {
  it('falls back to this machine when the channel is missing', async () => {
    api.list.mockResolvedValue(null)
    const s = useAccountsStore()
    await s.load()
    expect(s.groups.claude.list.map((a) => a.id)).toEqual(['system'])
    expect(s.switcher).toEqual({ claude: false, codex: false })
    expect(s.anySwitcher).toBe(false)
    expect(s.loaded).toBe(true)
    expect(s.loadFailed).toBe(true)
  })

  it('loads both groups and shows the switcher from two accounts', async () => {
    const s = useAccountsStore()
    await s.load()
    expect(s.switcher).toEqual({ claude: true, codex: false })
    expect(s.loadFailed).toBe(false)
  })

  it('picks optimistically and rolls back when the channel fails', async () => {
    const s = useAccountsStore()
    await s.load()
    await s.pick('claude', 'b1')
    expect(s.groups.claude.pick).toBe('b1')
    expect(api.pick).toHaveBeenCalledWith('claude', 'b1')
    api.pick.mockResolvedValue({ ok: false, error: 'failed' })
    await s.pick('claude', 'system')
    expect(s.groups.claude.pick).toBe('b1')
  })

  it('ignores auto with fewer than two signed in accounts and unknown ids', async () => {
    const s = useAccountsStore()
    await s.load()
    await s.pick('codex', 'auto')
    await s.pick('claude', 'nope')
    expect(api.pick).not.toHaveBeenCalled()
  })

  it('add flow: waiting, then done reloads and clears', async () => {
    api.add.mockResolvedValue({ id: 'n1' })
    const s = useAccountsStore()
    s.startWatching()
    await s.load()
    await s.add('claude')
    expect(s.pending.claude).toEqual({ id: 'n1', state: 'waiting', reason: null, relogin: false })
    api.list.mockResolvedValue(list({ claude: { pick: 'system', list: [...list().claude.list, { id: 'n1', email: 'n@x.io', plan: null, loggedIn: true, homeKey: 'n1' }] } }))
    api.login!({ provider: 'claude', id: 'n1', state: 'done' })
    await vi.waitFor(() => expect(s.groups.claude.list.length).toBe(3))
    expect(s.pending.claude).toBeNull()
    await vi.waitFor(() => expect(useToastsStore().list.some((t) => t.text.includes('n@x.io'))).toBe(true))
  })

  it('add flow: events that land before add resolves are not lost', async () => {
    let resolve!: (v: { id: string }) => void
    api.add.mockReturnValue(new Promise((r) => (resolve = r)))
    const s = useAccountsStore()
    s.startWatching()
    const p = s.add('claude')
    api.login!({ provider: 'claude', id: 'n1', state: 'failed', reason: 'listener' })
    resolve({ id: 'n1' })
    await p
    expect(s.pending.claude).toMatchObject({ state: 'failed', reason: 'listener' })
  })

  it('failed with listener keeps the row, dismiss clears it, login pane request bumps', async () => {
    api.add.mockResolvedValue({ id: 'n1' })
    const s = useAccountsStore()
    s.startWatching()
    await s.add('codex')
    api.login!({ provider: 'codex', id: 'n1', state: 'failed', reason: 'listener' })
    expect(s.pending.codex?.state).toBe('failed')
    s.openLoginPane('codex')
    expect(s.loginPaneRequest).toMatchObject({ provider: 'codex' })
    s.dismiss('codex')
    expect(s.pending.codex).toBeNull()
  })

  it('duplicate toasts the email and clears the row', async () => {
    api.add.mockResolvedValue({ id: 'n1' })
    const s = useAccountsStore()
    s.startWatching()
    await s.add('claude')
    api.login!({ provider: 'claude', id: 'n1', state: 'duplicate', reason: 'b@x.io' })
    expect(s.pending.claude).toBeNull()
    expect(useToastsStore().list.at(-1)?.text).toContain('b@x.io')
  })

  it('cancel while waiting calls the channel and clears; a cancel before the id arrives cancels once it does', async () => {
    api.add.mockResolvedValue({ id: 'n1' })
    const s = useAccountsStore()
    await s.add('claude')
    await s.cancel('claude')
    expect(api.cancel).toHaveBeenCalledWith('claude', 'n1')
    expect(s.pending.claude).toBeNull()

    api.cancel.mockClear()
    let resolve!: (v: { id: string }) => void
    api.add.mockReturnValue(new Promise((r) => (resolve = r)))
    const p = s.add('claude')
    await s.cancel('claude')
    expect(api.cancel).not.toHaveBeenCalled()
    resolve({ id: 'n2' })
    await p
    expect(api.cancel).toHaveBeenCalledWith('claude', 'n2')
    expect(s.pending.claude).toBeNull()
  })

  it('add without a channel fails the row instead of hanging', async () => {
    api.add.mockResolvedValue(null)
    const s = useAccountsStore()
    await s.add('claude')
    expect(s.pending.claude).toMatchObject({ state: 'failed', reason: 'unavailable' })
  })

  it('relogin tracks the existing id and a second start is ignored while waiting', async () => {
    const s = useAccountsStore()
    await s.relogin('claude', 'b1')
    expect(s.pending.claude).toMatchObject({ id: 'b1', state: 'waiting', relogin: true })
    await s.add('claude')
    expect(api.add).not.toHaveBeenCalled()
  })

  it('remove: busy toasts the reason and keeps the list, success reloads', async () => {
    const s = useAccountsStore()
    await s.load()
    api.remove.mockResolvedValue({ ok: false, error: 'busy' })
    expect(await s.remove('claude', 'b1', ['p1', 'p2'])).toBe(false)
    expect(api.remove).toHaveBeenCalledWith('claude', 'b1', ['p1', 'p2'])
    expect(useToastsStore().list.at(-1)?.text).toContain('b@x.io')
    expect(s.groups.claude.list.length).toBe(2)
    api.remove.mockResolvedValue(ok)
    api.list.mockResolvedValue(list({ claude: { pick: 'system', list: [list().claude.list[0]!] } }))
    expect(await s.remove('claude', 'b1')).toBe(true)
    expect(s.groups.claude.list.length).toBe(1)
  })

  it('accounts.changed reloads the list', async () => {
    const s = useAccountsStore()
    s.startWatching()
    await vi.waitFor(() => expect(s.loaded).toBe(true))
    api.list.mockResolvedValue(list({ claude: { pick: 'system', list: [list().claude.list[0]!] } }))
    api.changed!()
    await vi.waitFor(() => expect(s.groups.claude.list.length).toBe(1))
  })

  it('pane counts and limits feed the attention flag; auto change is noticed until acknowledged', async () => {
    api.list.mockResolvedValue(list({ claude: { pick: 'auto', list: list().claude.list } }))
    const s = useAccountsStore()
    await s.load()
    expect(s.attention).toBe(false)
    s.setLimits('claude', { system: { usedPct: 10, resetsAt: null }, b1: { usedPct: 50, resetsAt: null } })
    expect(s.attention).toBe(false)
    s.setLimits('claude', { system: { usedPct: 60, resetsAt: null }, b1: { usedPct: 50, resetsAt: null } })
    expect(s.autoChanged('claude')).toBe(true)
    expect(s.attention).toBe(true)
    s.ackAuto('claude')
    expect(s.attention).toBe(false)
    s.setLimits('claude', { system: { usedPct: 90, resetsAt: null }, b1: { usedPct: 85, resetsAt: null } })
    expect(s.attention).toBe(true)
    s.setPaneCounts('claude', { b1: 2 })
    expect(s.paneCountByAccount.claude.b1).toBe(2)
  })
})
