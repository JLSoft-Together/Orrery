import { describe, expect, it } from 'vitest'
import type { RemoteTab } from '@ccm/shared'
import { canCreate, GUEST_MAX_PANES, GUEST_TTLS, linkPaneNames, linkState, parseCreateReply, parseListReply, pickRows, shareable, timeLeft, toggleKey, ttlLabelKey } from './remoteGuest'

const pane = (key: string, title: string, agent?: string) => ({ key, kind: 'term', title, state: 'x', rail: 'idle', subagents: 0, dirty: false, busy: false, ...(agent ? { agent } : {}) })

describe('remoteGuest', () => {
  it('has ttl choices from 30 min to 24 h', () => {
    expect(GUEST_TTLS[0]).toBe(1800)
    expect(GUEST_TTLS[GUEST_TTLS.length - 1]).toBe(86_400)
    expect(ttlLabelKey(1800)).toEqual({ unit: 'm', n: 30 })
    expect(ttlLabelKey(28_800)).toEqual({ unit: 'h', n: 8 })
  })

  it('parses list replies and drops bad links', () => {
    const r = parseListReply({ ok: true, links: [{ id: 'a', panes: ['p', 3], exp: 10, created: 1, used: true, live: false }, { nope: 1 }, null] })
    expect(r.ok).toBe(true)
    expect(r.links).toEqual([{ id: 'a', panes: ['p'], exp: 10, created: 1, used: true, live: false }])
    expect(parseListReply(null)).toEqual({ ok: false, links: [], error: 'internal' })
    expect(parseListReply({ ok: false, error: 'no_relay', links: [] }).error).toBe('no_relay')
    expect(parseListReply({ ok: false, error: 'weird' }).error).toBe('internal')
  })

  it('parses create replies and requires an https url', () => {
    expect(parseCreateReply({ ok: true, id: 'a', url: 'https://r.example/app/g#s', exp: 5, links: [] })).toMatchObject({ ok: true, id: 'a', url: 'https://r.example/app/g#s', exp: 5 })
    expect(parseCreateReply({ ok: true, id: 'a', url: 'http://x', links: [] }).ok).toBe(false)
    expect(parseCreateReply({ ok: false, error: 'rate', links: [] }).error).toBe('rate')
  })

  it('maps link state', () => {
    expect(linkState({ used: false, live: false })).toBe('unused')
    expect(linkState({ used: true, live: true })).toBe('live')
    expect(linkState({ used: true, live: false })).toBe('closed')
  })

  it('formats time left', () => {
    const now = 1_000_000_000
    expect(timeLeft(now / 1000 + 90 * 60, now)).toEqual({ h: 1, m: 30, expired: false })
    expect(timeLeft(now / 1000 + 20, now)).toEqual({ h: 0, m: 1, expired: false })
    expect(timeLeft(now / 1000 - 1, now).expired).toBe(true)
  })

  it('builds picker rows with agents first', () => {
    const tabs = [{ key: 't', name: 'Web', tree: { pane: 'a' }, panes: [pane('a', 'shell', 'shell'), pane('b', 'Claude', 'claude'), pane('a', 'dup', 'shell')] }] as unknown as RemoteTab[]
    expect(pickRows(tabs).map((r) => [r.key, r.group])).toEqual([['b', 'Web'], ['a', 'Web']])
  })

  it('offers only Claude, Codex and shell terminals', () => {
    const panes = [
      pane('c', 'Claude', 'claude'),
      pane('x', 'Codex', 'codex'),
      pane('s', 'zsh', 'shell'),
      pane('d', 'DeepSeek', 'deepseek'),
      pane('n', 'no preset'),
      { ...pane('w', 'Docs'), kind: 'browser' },
      { ...pane('f', 'a.rs'), kind: 'file' },
      { ...pane('r', 'run', 'claude'), kind: 'run' },
    ]
    const tabs = [{ key: 't', name: 'Web', tree: { pane: 'c' }, panes }] as unknown as RemoteTab[]
    expect(pickRows(tabs).map((r) => r.key)).toEqual(['c', 'x', 's'])
    expect(shareable({ preset: 'codex' })).toBe(true)
    expect(shareable({ kind: 'term', agent: 'deepseek', preset: 'shell' })).toBe(false)
    expect(parseCreateReply({ ok: false, error: 'kind', links: [] }).error).toBe('kind')
  })

  it('caps the picked panes', () => {
    let picked: string[] = []
    for (let i = 0; i < 20; i++) picked = toggleKey(picked, `k${i}`)
    expect(picked).toHaveLength(GUEST_MAX_PANES)
    expect(toggleKey(picked, 'k0')).toHaveLength(GUEST_MAX_PANES - 1)
  })

  it('gates create', () => {
    const ok = { enabled: true, relayReady: true, picked: 1, links: 0 }
    expect(canCreate(ok)).toBe(true)
    expect(canCreate({ ...ok, enabled: false })).toBe(false)
    expect(canCreate({ ...ok, relayReady: false })).toBe(false)
    expect(canCreate({ ...ok, picked: 0 })).toBe(false)
    expect(canCreate({ ...ok, links: 5 })).toBe(false)
  })

  it('names link panes with overflow', () => {
    expect(linkPaneNames({ panes: ['a', 'b', 'c', 'd'] }, new Map([['a', 'Alpha']]))).toEqual({ names: ['Alpha', 'b', 'c'], more: 1 })
  })
})
