import { describe, expect, it } from 'vitest'
import { captureLayout, layoutCounts } from './layouts'
import type { Pane, Tab } from '../stores/workspace'

const pane = (key: string, over: Partial<Pane> = {}): Pane => ({ key, preset: 'shell', state: 'running', ...over }) as Pane
const AGENT_ID = '11111111-2222-4333-8444-555555555555'

const panes: Pane[] = [
  pane('a', { preset: 'claude', cwd: 'F:\\work\\orrery', agentSessionId: AGENT_ID, resume: AGENT_ID }),
  pane('b', { cwd: 'F:\\work\\orrery' }),
  pane('c', { kind: 'browser', url: 'http://localhost:5173', cwd: 'F:\\work\\orrery' }),
  pane('d', { kind: 'file', path: 'F:\\work\\orrery\\src\\a.ts', line: 12, cwd: 'F:\\work\\orrery' }),
  pane('e', { kind: 'changes', root: 'F:\\work\\orrery', cwd: 'F:\\work\\orrery\\sub' }),
  pane('f', { kind: 'log', cwd: 'F:\\work\\orrery' }),
  pane('g', { kind: 'run', cwd: 'F:\\work\\orrery' }),
  pane('h', { preset: 'codex', cwd: 'F:\\work\\other' }),
  pane('i', { cwd: 'F:\\work\\orrery', agent: 'claude', agentSessionId: AGENT_ID, liveCwd: 'F:\\work\\orrery\\deep' }),
]

const tabs: Tab[] = [
  { key: 't1', root: { dir: 'row', ratio: 0.4, a: { pane: 'a' }, b: { dir: 'col', ratio: 0.5, a: { pane: 'b' }, b: { pane: 'c' } } }, focus: 'b', project: 'F:\\work\\orrery' },
  { key: 't2', root: { dir: 'row', ratio: 0.5, a: { pane: 'd' }, b: { pane: 'e' } }, focus: 'd' },
  { key: 't3', root: { group: 'F:\\work\\orrery', name: 'Main', tone: 2, node: { dir: 'row', ratio: 0.5, a: { pane: 'f' }, b: { pane: 'g' } } }, focus: 'g' },
  { key: 't4', root: { pane: 'h' }, focus: 'h' },
  { key: 't5', root: { pane: 'i' }, focus: 'i' },
] as Tab[]

const inOrrery = (p: Pane): boolean => !!p.cwd && p.cwd.toLowerCase().startsWith('f:\\work\\orrery')

describe('captureLayout', () => {
  it('keeps the project tabs with split trees and resume ids', () => {
    const draft = captureLayout(tabs, panes, inOrrery, { project: 'F:\\work\\orrery', name: '  Review  ', resume: true })
    expect(draft?.name).toBe('Review')
    expect(draft?.tabs.map((t) => t.focus)).toEqual(['b', 'd', 'g', 'i'])
    expect(Object.keys(draft?.panes ?? {}).sort()).toEqual(['a', 'b', 'c', 'd', 'e', 'f', 'g', 'i'])
    expect(draft?.panes.a).toEqual({ kind: 'term', preset: 'claude', cwd: 'F:\\work\\orrery', resume: AGENT_ID })
    expect(draft?.panes.i).toEqual({ kind: 'term', preset: 'claude', cwd: 'F:\\work\\orrery\\deep', resume: AGENT_ID })
    expect(draft?.panes.c).toEqual({ kind: 'browser', url: 'http://localhost:5173', cwd: 'F:\\work\\orrery' })
    expect(draft?.panes.d).toEqual({ kind: 'file', path: 'F:\\work\\orrery\\src\\a.ts', line: 12, cwd: 'F:\\work\\orrery' })
    expect(draft?.panes.e).toEqual({ kind: 'changes', cwd: 'F:\\work\\orrery' })
    expect(draft?.tabs[2]?.groups).toEqual([{ project: 'F:\\work\\orrery', name: 'Main', tone: 2 }])
  })

  it('drops resume ids when asked and records id and start flag', () => {
    const draft = captureLayout(tabs, panes, inOrrery, { project: 'F:\\work\\orrery', name: 'x', resume: false, id: 'L1', openOnStart: true })
    expect(draft?.id).toBe('L1')
    expect(draft?.openOnStart).toBe(true)
    expect(draft?.panes.a?.resume).toBeUndefined()
    expect(draft?.panes.b).toEqual({ kind: 'term', preset: 'shell', cwd: 'F:\\work\\orrery' })
  })

  it('returns null when no tab belongs to the project', () => {
    expect(captureLayout(tabs, panes, () => false, { project: 'F:\\none', name: 'x', resume: false })).toBeNull()
  })
})

describe('layoutCounts', () => {
  it('counts tabs and agent terminals only', () => {
    const draft = captureLayout(tabs, panes, inOrrery, { project: 'F:\\work\\orrery', name: 'x', resume: false })!
    expect(layoutCounts(draft)).toEqual({ tabs: 4, agents: 2 })
    expect(layoutCounts({ panes: {}, tabs: [] })).toEqual({ tabs: 0, agents: 0 })
  })
})
