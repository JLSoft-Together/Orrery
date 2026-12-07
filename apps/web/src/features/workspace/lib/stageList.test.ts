import { describe, expect, it } from 'vitest'
import type { RailCluster, RailRow, RailState } from '../../rail/lib/railModel'
import type { Pane } from '../stores/workspace'
import { stageList } from './stageList'

function row(paneKey: string, state: RailState, since = 0, kind: RailRow['kind'] = 'agent'): RailRow {
  const pane = { key: paneKey, preset: kind === 'shell' ? 'shell' : 'claude' } as Pane
  return { key: paneKey, paneKey, tabKey: `t-${paneKey}`, kind, pane, preset: pane.preset, agent: 'Claude', task: null, ordinal: 'Claude', state, subagents: 0, run: null, since, focused: false, tabActive: false, group: null }
}

function cluster(key: string, rows: RailRow[], extra: Partial<RailCluster> = {}): RailCluster {
  return {
    key, aliases: [], name: key, root: `F:/work/${key}`, live: true, active: false, needs: 0, failed: 0,
    checkouts: [{ key, path: `F:/work/${key}`, branch: null, tag: null, primary: true, active: false, rows, groups: [] }],
    tabKeys: rows.map((r) => r.tabKey), history: [], ...extra,
  }
}

const panesOf = (map: Record<string, string[]>) => (tab: string) => map[tab] ?? [tab.slice(2)]

describe('stageList', () => {
  it('pins rows that need you on top, out of their project', () => {
    const list = stageList(
      [cluster('poker', [row('a', 'working'), row('b', 'done')]), cluster('ios', [row('c', 'idle'), row('d', 'asked', 50)]), cluster('ads', [row('e', 'asked', 10)])],
      panesOf({}),
    )
    expect(list.needs.map((n) => [n.row.paneKey, n.project])).toEqual([['e', 'ads'], ['d', 'ios']])
    expect(list.projects.map((p) => [p.name, p.rows.map((r) => r.paneKey)])).toEqual([['poker', ['a', 'b']], ['ios', ['c']], ['ads', []]])
  })

  it('puts waiting before failed, then oldest first', () => {
    const list = stageList([cluster('x', [row('f', 'failed', 1), row('w2', 'asked', 9), row('w1', 'asked', 3)])], panesOf({}))
    expect(list.needs.map((n) => n.row.paneKey)).toEqual(['w1', 'w2', 'f'])
  })

  it('has no needs group when nobody waits', () => {
    expect(stageList([cluster('x', [row('a', 'working')])], panesOf({})).needs).toEqual([])
  })

  it('skips remembered projects and keeps the rail order', () => {
    const list = stageList([cluster('b', [row('b1', 'idle')]), cluster('old', [], { live: false }), cluster('a', [row('a1', 'idle')])], panesOf({}))
    expect(list.projects.map((p) => p.key)).toEqual(['b', 'a'])
  })

  it('turns shell and viewer panes into chips', () => {
    const c = cluster('p', [row('a', 'working'), row('s', 'idle', 0, 'shell')])
    const list = stageList([c], panesOf({ 't-a': ['a', 'web'], 't-s': ['s'] }))
    expect(list.projects[0]!.rows.map((r) => r.paneKey)).toEqual(['a'])
    expect(list.projects[0]!.chips).toEqual(['web', 's'])
    expect(list.projects[0]!.dir).toBe('F:/work/p')
  })

  it('returns nothing for no clusters', () => {
    expect(stageList([], panesOf({}))).toEqual({ needs: [], projects: [] })
  })
})
