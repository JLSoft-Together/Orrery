import { describe, expect, it } from 'vitest'
import { acceptSnapshot, canChat, findRow, guestGroups, guestRail, paneCount, parseGuestHello, parseGuestSnapshot } from './guestModel'

const pane = (over: Record<string, unknown> = {}) => ({ key: 'p1', kind: 'agent', agent: 'claude', title: 'Fix bug', state: 'working', rail: 'working', subagents: 2, busy: true, ...over })

const onePane = (over: Record<string, unknown>) => parseGuestSnapshot({ t: 'ws.snapshot', tabs: [{ key: 't', panes: [pane(over)] }] })!.tabs[0]!.panes[0]!

const snap =(tabs: unknown[], rev = 3) => ({ t: 'ws.snapshot', guest: true, rev, exp: 1900, tabs })

describe('parseGuestSnapshot', () => {
  it('parses tabs and panes', () => {
    const s = parseGuestSnapshot(snap([{ key: 't1', name: 'Main', panes: [pane(), pane({ key: 'p2', kind: 'terminal', agent: undefined, rail: 'asked', waitText: 'Allow?', attention: 'waiting', subagents: 0 })] }]))
    expect(s?.rev).toBe(3)
    expect(s?.exp).toBe(1900)
    expect(s?.tabs[0]?.panes).toHaveLength(2)
    expect(s?.tabs[0]?.panes[1]).toMatchObject({ rail: 'asked', waitText: 'Allow?', attention: 'waiting', subagents: 0 })
  })
  it('ignores other events and bad shapes', () => {
    expect(parseGuestSnapshot({ t: 'ws.patch', tabs: [] })).toBeNull()
    expect(parseGuestSnapshot({ t: 'ws.snapshot' })).toBeNull()
    const s = parseGuestSnapshot(snap([null, { name: 'no key', panes: [] }, { key: 't', name: 'T', panes: [{ title: 'no key' }, 5] }]))
    expect(s?.tabs).toHaveLength(1)
    expect(s?.tabs[0]?.panes).toHaveLength(0)
  })
  it('defaults missing fields', () => {
    const s = parseGuestSnapshot({ t: 'ws.snapshot', tabs: [{ key: 't', panes: [{ key: 'p' }] }] })
    expect(s?.rev).toBe(0)
    expect(s?.exp).toBeNull()
    expect(s?.tabs[0]?.panes[0]).toMatchObject({ kind: 'terminal', title: '', state: 'idle', rail: 'idle', subagents: 0, busy: false })
  })
})

describe('guestRail', () => {
  it('uses rail when valid, else derives from state', () => {
    expect(guestRail('asked', 'waiting')).toBe('asked')
    expect(guestRail(undefined, 'waiting')).toBe('asked')
    expect(guestRail('weird', 'error')).toBe('failed')
    expect(guestRail(undefined, undefined)).toBe('idle')
  })
})

describe('guestGroups', () => {
  const s = parseGuestSnapshot(
    snap([
      { key: 't1', name: 'Main', panes: [pane(), pane({ key: 'p2', agent: 'codex', rail: 'asked', waitText: 'Allow?' })] },
      { key: 't2', name: 'Empty', panes: [] },
      { key: 't3', name: 'Shell', panes: [pane({ key: 'p3', kind: 'terminal', agent: undefined, rail: 'idle', waitText: 'x' })] },
    ]),
  )
  const groups = guestGroups(s)
  it('drops empty tabs and keeps order', () => {
    expect(groups.map((g) => g.name)).toEqual(['Main', 'Shell'])
    expect(paneCount(groups)).toBe(3)
  })
  it('maps rows', () => {
    expect(groups[0]?.rows[0]).toMatchObject({ provider: 'claude', rail: 'working', chat: true, waitText: null, subagents: 2 })
    expect(groups[0]?.rows[1]).toMatchObject({ provider: 'codex', rail: 'asked', waitText: 'Allow?' })
    expect(groups[1]?.rows[0]).toMatchObject({ provider: 'shell', chat: false, waitText: null })
  })
  it('finds a row and handles null', () => {
    expect(findRow(groups, 'p3')?.title).toBe('Fix bug')
    expect(findRow(groups, 'nope')).toBeNull()
    expect(guestGroups(null)).toEqual([])
  })
})

describe('misc', () => {
  it('canChat only for agents', () => {
    expect(canChat(onePane({ agent: 'claude' }))).toBe(true)
    expect(canChat(onePane({ agent: undefined }))).toBe(false)
  })
  it('accepts only same or newer revisions', () => {
    const a = parseGuestSnapshot(snap([], 5))!
    expect(acceptSnapshot(null, a)).toBe(true)
    expect(acceptSnapshot(a, parseGuestSnapshot(snap([], 4))!)).toBe(false)
    expect(acceptSnapshot(a, parseGuestSnapshot(snap([], 5))!)).toBe(true)
  })
  it('parses hello', () => {
    expect(parseGuestHello({ ok: true, guest: true, name: 'Mac', exp: 99 })).toEqual({ name: 'Mac', exp: 99 })
    expect(parseGuestHello({ ok: true, name: 'Mac' })).toBeNull()
  })
})
