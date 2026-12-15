import { describe, expect, it } from 'vitest'
import { PANE_LIVE_MAX } from '@ccm/shared'
import { foldedKeys, groupOf, groupsOf, hasGroups, leaves, type LayoutNode } from '../features/workspace/lib/splitLayout'
import { primaryPaneKey, type Pane } from '../features/workspace/stores/workspace'
import { wsScenario, type WsScenarioInput, type WsStep } from './workspaceScenario'

interface TabJ {
  key: string
  root: LayoutNode
  focus: string
  project?: string
  name?: string
  zoom?: string
  folded?: boolean
}

interface St {
  panes: Pane[]
  tabs: TabJ[]
  activeKey: string | null
  pendingClose: string[] | null
  closedStack: Array<{ tabs: Array<{ panes: Array<{ name: string; cwd?: string; resume?: string }> }>; loose: Array<{ anchor: unknown }> }>
  recentDirs: string[]
  preset: string
  last: { panes: Array<{ key: string }> } | null
  pendingLaunch: unknown
  pendingAccount: unknown
  pendingName: unknown
}

interface Run {
  r: unknown[]
  s: St
  key: (n: number) => string
  pane: (k: string) => Pane
  tabOf: (k: string) => TabJ
}

const S = (op: string, ...args: unknown[]): WsStep => ({ op, args })

async function run(steps: WsStep[], opts: Omit<WsScenarioInput, 'steps'> = {}): Promise<Run> {
  const out = await wsScenario({ ...opts, steps })
  const s = out.state as unknown as St
  const r = out.results
  const key = (n: number): string => {
    const v = r[n] as unknown
    if (typeof v === 'string') return v
    const o = v as { paneKey?: string; pane?: string }
    return o.paneKey ?? o.pane ?? ''
  }
  return {
    r,
    s,
    key,
    pane: (k) => s.panes.find((p) => p.key === k)!,
    tabOf: (k) => s.tabs.find((t) => leaves(t.root).includes(k))!,
  }
}

const A = 'C:/work/alpha'
const B = 'D:/code/beta'
const C = 'E:/gamma'
const ID = '0d6f6a52-1b2c-4d3e-8f90-123456789abc'
const SID = '0b3d9a7e-1111-4222-8333-444455556666'
const WIDE = { canvas: { w: 1600, h: 900 } }

describe('workspace scenarios: viewers', () => {
  it('reuses a tab for the same url / file and jumps to the new line', async () => {
    const x = await run([S('openBrowser', 'http://localhost:5173/'), S('openBrowser', 'http://localhost:5173/'), S('openFile', 'C:\\repo\\src\\a.ts', 3), S('openFile', 'c:/repo/src/a.ts', 9)])
    expect(x.key(1)).toBe(x.key(0))
    expect(x.key(3)).toBe(x.key(2))
    expect(x.pane(x.key(2)).line).toBe(9)
    expect(x.s.tabs).toHaveLength(2)
    expect(x.s.activeKey).toBe(x.key(2))
  })

  it('names a split tab after its first terminal, whichever pane has focus', async () => {
    const x = await run([
      S('openBrowser', 'http://localhost:5173/'),
      S('split', '$0', 'row', { kind: 'term', preset: 'claude' }),
      S('split', '$1', 'col', { kind: 'file', path: 'C:\\repo\\a.ts' }),
      S('activate', '$2'),
    ])
    const tab = x.tabOf(x.key(1))
    expect(primaryPaneKey(tab.root, (k) => x.s.panes.find((p) => p.key === k))).toBe(x.key(1))
    expect(tab.focus).toBe(x.key(2))
  })

  it('follows the shell folder without persisting it', async () => {
    const x = await run([S('open', 'shell', 'C:\\repo'), S('update', '$0', { sessionId: 's1', liveCwd: 'C:\\repo\\web' }), S('split', '$0', 'row'), S('persist')])
    expect(x.pane(x.key(2)).cwd).toBe('C:\\repo\\web')
    const saved = (x.r[3] as { saved: { panes: Array<{ cwd?: string; liveCwd?: string }> } }).saved
    expect(saved.panes[0]!.cwd).toBe('C:\\repo')
    expect(saved.panes[0]!.liveCwd).toBeUndefined()
  })

  it('splits a viewer next to a pane and keeps one Changes pane per repo', async () => {
    const x = await run([S('open', 'shell', 'C:\\repo'), S('split', '$0', 'row', { kind: 'browser', url: '' }), S('openChanges', 'C:\\repo'), S('update', '$2', { root: 'C:\\repo' }), S('openChanges', 'c:\\repo')])
    expect(leaves(x.tabOf(x.key(0)).root)).toEqual([x.key(0), x.key(1)])
    expect(x.key(4)).toBe(x.key(2))
  })

  it('persists viewer panes and restores them from the last workspace', async () => {
    const x = await run([
      S('openBrowser', 'C:\\repo\\index.html', { cwd: 'C:\\repo' }),
      S('openFile', 'C:\\repo\\a.ts', 4),
      S('openChanges', 'C:\\repo'),
      S('persist'),
      S('clearSession'),
      S('reload'),
      S('restoreLast'),
    ])
    const saved = (x.r[3] as { saved: { panes: Array<{ kind: string }> } }).saved
    expect(saved.panes.map((p) => p.kind)).toEqual(['browser', 'file', 'changes'])
    expect(x.s.panes.map((p) => [p.kind, p.url ?? p.path ?? p.cwd, p.line])).toEqual([
      ['browser', 'C:\\repo\\index.html', undefined],
      ['file', 'C:\\repo\\a.ts', 4],
      ['changes', 'C:\\repo', undefined],
    ])
  })

  it('drops stored viewer panes with unusable fields', async () => {
    const last = {
      at: '',
      panes: [
        { key: 'a', preset: 'shell', kind: 'browser', url: 'javascript:alert(1)' },
        { key: 'b', preset: 'shell', kind: 'file', path: 'relative/x.ts' },
        { key: 'c', preset: 'shell', kind: 'file', path: '/abs/x.ts', line: 2 },
      ],
      tabs: [{ key: 't', root: { pane: 'c' }, focus: 'c' }],
    }
    const x = await run([], { last })
    expect(x.s.last?.panes.map((p) => p.key)).toEqual(['c'])
  })

  it('sends to the agent pane in the same tab, else the most recently focused one', async () => {
    const x = await run([
      S('open', 'claude', 'C:\\repo'),
      S('update', '$0', { state: 'running' }),
      S('split', '$0', 'row', { kind: 'browser', url: '' }),
      S('resolveAgentPane', '$2'),
      S('openBrowser', 'http://localhost:3000/'),
      S('resolveAgentPane', '$4'),
    ])
    expect(x.r[3]).toEqual({ pane: x.key(0) })
    expect('pane' in (x.r[5] as object)).toBe(true)
  })

  it('treats a shell running claude / codex as that agent until it ends', async () => {
    const x = await run([
      S('open', 'shell', 'C:\\repo'),
      S('update', '$0', { state: 'running' }),
      S('split', '$0', 'row', { kind: 'browser', url: '' }),
      S('resolveAgentPane', '$2'),
      S('update', '$0', { agent: 'codex' }),
      S('resolveAgentPane', '$2'),
      S('update', '$0', { agent: undefined }),
      S('resolveAgentPane', '$2'),
    ])
    expect(x.r[3]).toEqual({ choices: [] })
    expect(x.r[5]).toEqual({ pane: x.key(0) })
    expect(x.r[7]).toEqual({ choices: [] })
  })

  it('every file gets its own viewer; reopening one jumps to it', async () => {
    const x = await run([S('openFile', 'C:\\repo\\a.ts'), S('openFile', 'C:\\repo\\b.ts'), S('openFile', 'C:\\repo\\c.ts'), S('openFile', 'C:\\repo\\a.ts', 3)])
    expect(new Set([x.key(0), x.key(1), x.key(2)]).size).toBe(3)
    expect(x.key(3)).toBe(x.key(0))
    expect(x.pane(x.key(0)).line).toBe(3)
    expect(x.s.activeKey).toBe(x.key(0))
  })

  it('opens one Log pane per repo and selects a commit', async () => {
    const x = await run([S('openLog', '/repo', { select: 'abcd1234' }), S('openLog', '/repo'), S('update', '$0', { root: '/repo' }), S('openLog', '/repo', { select: 'ffff' })])
    expect(x.key(1)).toBe(x.key(0))
    expect(x.pane(x.key(0)).select).toBe('ffff')
    expect(x.s.panes.filter((p) => p.kind === 'log')).toHaveLength(1)
  })

  it('persists and restores a Log pane', async () => {
    const x = await run([S('openLog', '/repo'), S('persist'), S('clearSession'), S('reload'), S('restoreLast')])
    expect(x.s.panes.map((p) => [p.kind, p.cwd])).toEqual([['log', '/repo']])
  })

  it('opens a Run pane once per project and reuses it', async () => {
    const x = await run([S('openRun', 'C:/work/app'), S('openRun', 'c:\\work\\app'), S('openRun', 'C:/work/other')])
    expect(x.key(1)).toBe(x.key(0))
    expect(x.s.tabs).toHaveLength(2)
  })
})

describe('workspace scenarios: tabs', () => {
  it('is the folder a tab was opened for and never follows a cd', async () => {
    const x = await run([S('open', 'claude', 'C:/work/app'), S('update', '$0', { liveCwd: 'C:/work/other' }), S('split', '$0', 'row')])
    expect(x.tabOf(x.key(2)).project).toBe('C:/work/app')
    expect(x.s.tabs).toHaveLength(1)
  })

  it('new viewer and script tabs take their folder; layouts take the layout project', async () => {
    const x = await run([
      S('runScript', 'C:/work/api', 'npm test'),
      S('openLayout', { project: 'C:/work/web', panes: { x: { kind: 'term', preset: 'shell', cwd: 'C:/work/web/src' } }, tabs: [{ root: { pane: 'x' } }] }),
    ])
    expect(x.tabOf(x.key(0)).project).toBe('C:/work/api')
    expect(x.s.tabs.at(-1)!.project).toBe('C:/work/web')
    expect(x.r[1]).toBe(2)
  })

  it('a type-only script pane keeps the command for typing without Enter', async () => {
    const x = await run([S('runScript', undefined, 'claude update', { typeOnly: true }), S('runScript', undefined, 'npm test')])
    expect(x.pane(x.key(0)).pendingCommand).toBe('claude update')
    expect(x.pane(x.key(0)).pendingTypeOnly).toBe(true)
    expect(x.pane(x.key(1)).pendingTypeOnly).toBeUndefined()
  })

  it('cycles only inside the given scope', async () => {
    const x = await run([
      S('open', 'claude', 'C:/a', undefined, { tab: true }),
      S('open', 'claude', 'C:/b', undefined, { tab: true }),
      S('open', 'claude', 'C:/a', undefined, { tab: true }),
      S('cycleTab', 1, ['$0.tab', '$2.tab']),
    ])
    expect(x.s.activeKey).toBe(x.key(0))
  })

  it('enters the scope at its first tab going forward and its last going back', async () => {
    const x = await run([
      S('open', 'claude', 'C:/a', undefined, { tab: true }),
      S('open', 'claude', 'C:/a', undefined, { tab: true }),
      S('open', 'claude', 'C:/b', undefined, { tab: true }),
      S('cycleTab', -1, ['$0.tab', '$1.tab']),
      S('activate', '$2'),
      S('cycleTab', 1, ['$0.tab', '$1.tab']),
      S('cycleTab', 1),
    ])
    expect(x.s.activeKey).toBe(x.key(1))
  })

  it('renames, moves and folds tabs', async () => {
    const x = await run([
      S('open', 'shell', 'C:/a', undefined, { tab: true }),
      S('open', 'shell', 'C:/b', undefined, { tab: true }),
      S('open', 'shell', 'C:/c', undefined, { tab: true }),
      S('renameTab', '$0.tab', '  Build\u0007 me  '),
      S('moveTab', '$0.tab', 9),
      S('setFolded', '$1.tab', true),
      S('setFolded', '$2.tab', false),
      S('renameTab', '$2.tab', '   '),
    ])
    expect(x.s.tabs.map((t) => t.name)).toEqual([undefined, undefined, 'Build  me'])
    expect(x.s.tabs[0]!.folded).toBe(true)
  })

  it('moves focus and swaps with the neighbour', async () => {
    const x = await run([S('open', 'shell', 'C:/a'), S('split', '$0', 'row'), S('split', '$1', 'col'), S('moveFocus', 'left'), S('moveFocus', 'right'), S('swapWith', 'left'), S('moveFocus', 'up')])
    expect(leaves(x.tabOf(x.key(0)).root)).toEqual([x.key(1), x.key(0), x.key(2)])
    expect(x.s.activeKey).toBe(x.key(1))
  })

  it('jumps to the next pane needing attention, waiting before done', async () => {
    const x = await run([
      S('open', 'shell', 'C:/a', undefined, { tab: true }),
      S('open', 'shell', 'C:/b', undefined, { tab: true }),
      S('open', 'shell', 'C:/c', undefined, { tab: true }),
      S('update', '$0', { attention: 'done' }),
      S('update', '$1', { attention: 'waiting' }),
      S('nextAttention'),
      S('nextAttention'),
      S('nextAttention'),
    ])
    expect([x.r[5], x.r[6], x.r[7]]).toEqual([x.key(1), x.key(0), null])
    expect(x.s.panes.every((p) => !p.attention)).toBe(true)
  })

  it('sets a job label and marks dirty editors', async () => {
    const x = await run([
      S('openFile', 'C:/repo/a.ts'),
      S('setJob', '$0', 'https://github.com/acme/app/pull/42'),
      S('setDirty', '$0', true),
      S('setDirty', '$0', true),
      S('open', 'shell', 'C:/repo'),
      S('setJob', '$4', '  long   text  '),
      S('setJob', 'nope', 'x'),
    ])
    expect(x.r[1]).toBe('acme/app#42')
    expect(x.pane(x.key(0)).dirty).toBe(true)
    expect(x.pane(x.key(4)).job).toBe('long text')
  })

  it('closes a whole tab and wakes parked panes', async () => {
    const x = await run([S('open', 'shell', 'C:/a'), S('split', '$0', 'row'), S('open', 'shell', 'C:/b'), S('update', '$2', { state: 'parked' }), S('wake', ['$2', 'gone']), S('closeTab', '$0.tab')])
    expect(x.s.tabs).toHaveLength(1)
    expect(x.pane(x.key(2)).state).toBe('starting')
    expect(x.s.activeKey).toBe(x.key(2))
  })

  it('remembers recent folders and forgets one', async () => {
    const x = await run([S('remember', 'C:/a'), S('remember', 'C:/b'), S('remember', 'c:\\a\\'), S('forget', 'C:/B')], { recent: ['D:/old', 7] })
    expect(x.s.recentDirs).toEqual(['c:\\a\\', 'D:/old'])
  })
})

describe('workspace scenarios: drag', () => {
  it('moves a pane into another tab and drops the tab it left empty', async () => {
    const x = await run([S('open', 'claude', 'C:/app', undefined, { tab: true }), S('open', 'claude', 'C:/app', undefined, { tab: true }), S('movePane', '$1', '$0', 'right')])
    expect(x.s.tabs).toHaveLength(1)
    expect(leaves(x.s.tabs[0]!.root)).toEqual([x.key(0), x.key(1)])
    expect(x.s.activeKey).toBe(x.key(1))
  })

  it('merges a whole tab and keeps the target project', async () => {
    const x = await run([S('open', 'claude', 'C:/app'), S('open', 'claude', 'C:/other'), S('split', '$1', 'col'), S('mergeTab', '$1.tab', '$0', 'left')])
    expect(x.s.tabs).toHaveLength(1)
    expect(leaves(x.s.tabs[0]!.root)).toEqual([x.key(1), x.key(2), x.key(0)])
    expect(x.s.tabs[0]!.project).toBe('C:/app')
    expect(x.s.activeKey).toBe(x.key(2))
  })

  it('swaps panes of one tab only', async () => {
    const x = await run([S('open', 'claude', 'C:/app'), S('split', '$0', 'row'), S('open', 'shell', 'C:/app', undefined, { tab: true }), S('swapPanes', '$0', '$1'), S('swapPanes', '$0', '$2')])
    expect(leaves(x.tabOf(x.key(0)).root)).toEqual([x.key(1), x.key(0)])
    expect(x.s.tabs).toHaveLength(2)
  })

  it('detaches a pane into a tab of its own after its old tab', async () => {
    const x = await run([S('open', 'claude', 'C:/app'), S('split', '$0', 'row'), S('open', 'shell', 'C:/x'), S('detachPane', '$1'), S('detachPane', '$1')])
    expect(x.s.tabs).toHaveLength(3)
    expect(x.s.tabs[1]!.root).toEqual({ pane: x.key(1) })
    expect(x.s.tabs[1]!.project).toBe('C:/app')
  })

  it('ungroups a tab keeping the focused pane active', async () => {
    const x = await run([S('open', 'shell', 'C:/app'), S('split', '$0', 'row'), S('split', '$1', 'col'), S('activate', '$1'), S('ungroup', '$0.tab')])
    expect(x.s.tabs.map((t) => leaves(t.root))).toEqual([[x.key(0)], [x.key(1)], [x.key(2)]])
    expect(x.s.activeKey).toBe(x.key(1))
  })
})

describe('workspace scenarios: join project tab', () => {
  it('splits the project tab beside the focused pane, also from a sub-folder', async () => {
    const x = await run([S('open', 'claude', 'C:/work/app'), S('open', 'claude', 'C:/work/app/'), S('open', 'shell', 'C:/work/app/src')], WIDE)
    expect(x.s.tabs).toHaveLength(1)
    expect(leaves(x.s.tabs[0]!.root)).toEqual([x.key(0), x.key(1), x.key(2)])
    expect(x.s.tabs[0]!.root).toMatchObject({ dir: 'row', b: { dir: 'col' } })
    expect(x.s.activeKey).toBe(x.key(2))
  })

  it('four terminals of one project fill a 2 × 2 grid', async () => {
    const x = await run([S('open', 'shell', 'C:/work/app'), S('open', 'shell', 'C:/work/app'), S('open', 'shell', 'C:/work/app'), S('open', 'shell', 'C:/work/app')], WIDE)
    const [a, b, c, d] = [0, 1, 2, 3].map(x.key)
    expect(x.s.tabs[0]!.root).toEqual({
      dir: 'row',
      ratio: 0.5,
      a: { dir: 'col', ratio: 0.5, a: { pane: a }, b: { pane: d } },
      b: { dir: 'col', ratio: 0.5, a: { pane: b }, b: { pane: c } },
    })
  })

  it('keeps adding to the group until panes would get too small, then starts a tab', async () => {
    const x = await run(Array.from({ length: 6 }, () => S('open', 'shell', 'C:/work/app')), { canvas: { w: 600, h: 400 } })
    expect(x.s.tabs.map((t) => leaves(t.root).length)).toEqual([4, 2])
  })

  it('opens another project in its own tab and goes back to the right tab later', async () => {
    const x = await run([S('open', 'claude', 'C:/work/app'), S('open', 'claude', 'C:/work/app-wt/feat'), S('open', 'claude', 'C:/work/app')])
    expect(x.s.tabs).toHaveLength(2)
    expect(x.tabOf(x.key(2)).key).toBe(x.tabOf(x.key(0)).key)
    expect(x.tabOf(x.key(1)).root).toEqual({ pane: x.key(1) })
  })

  it('takes a tab of its own when no pane has room or one is asked for', async () => {
    const x = await run([S('open', 'claude', 'C:/work/app'), S('open', 'claude', 'C:/work/app'), S('canvas', 1600, 900), S('open', 'shell', 'C:/work/app', undefined, { tab: true })], { canvas: { w: 400, h: 250 } })
    expect(x.s.tabs).toHaveLength(3)
  })
})

describe('workspace scenarios: opened by an agent', () => {
  const caller = [S('open', 'claude', 'C:/work/app'), S('update', '$0', { sessionId: 'host-a', state: 'running' })]

  it('resumes a session: reuses its open pane, refuses one live elsewhere, else opens a resumed pane', async () => {
    const live = '1d6f6a52-1b2c-4d3e-8f90-123456789abc'
    const x = await run([
      S('open', 'shell', 'C:/work/other'),
      S('openFromAgent', { id: 't1', preset: 'claude', cwd: 'C:/work/app', resume: ID }),
      S('activate', '$0'),
      S('openFromAgent', { id: 't2', preset: 'claude', cwd: 'C:/work/app', resume: ID }),
      S('openFromAgent', { id: 't3', preset: 'codex', cwd: 'C:/work/app', resume: live }, { live: [live] }),
      S('openFromAgent', { id: 't4', preset: 'shell', cwd: 'C:/work/app', resume: ID }),
      S('openFromAgent', { id: 't5', preset: 'claude', cwd: 'C:/work/app', resume: '--dangerously-skip-permissions' }),
    ])
    expect(x.pane(x.key(1))).toMatchObject({ preset: 'claude', resume: ID, agentSessionId: ID, openTicket: 't1' })
    expect(x.key(3)).toBe(x.key(1))
    expect(x.r[4]).toEqual({ ok: false, error: 'live' })
    expect(x.r[5]).toEqual({ ok: false, error: 'resume' })
    expect(x.r[6]).toEqual({ ok: false, error: 'resume' })
    expect(x.s.panes).toHaveLength(2)
  })

  it('splits beside the calling pane without taking focus', async () => {
    const x = await run(
      [
        ...caller,
        S('open', 'shell', 'C:/work/other'),
        S('openFromAgent', { id: 'ticket-1', from: 'host-a', preset: 'claude', cwd: 'C:/work/app', prompt: 'fix the build' }),
        S('activate', '$0'),
        S('openFromAgent', { id: 'ticket-2', from: 'host-a', preset: 'codex', cwd: 'C:/work/app' }),
      ],
      WIDE,
    )
    expect(leaves(x.tabOf(x.key(0)).root)).toEqual([x.key(0), x.key(5), x.key(3)])
    expect(x.pane(x.key(3))).toMatchObject({ state: 'starting', openTicket: 'ticket-1', prefill: 'fix the build', openedBy: x.key(0) })
    expect(x.s.activeKey).toBe(x.key(0))
  })

  it('submits the prompt only when a calling pane asks for it', async () => {
    const x = await run(
      [
        ...caller,
        S('openFromAgent', { id: 's1', from: 'host-a', preset: 'codex', cwd: 'C:/work/app', prompt: 'go on', submit: true }),
        S('openFromAgent', { id: 's2', from: 'host-a', preset: 'codex', cwd: 'C:/work/app', prompt: 'go on' }),
        S('openFromAgent', { id: 's3', preset: 'codex', cwd: 'C:/work/app', prompt: 'go on', submit: true }),
      ],
      WIDE,
    )
    expect(x.pane(x.key(2)).prefillSubmit).toBe(true)
    expect(x.pane(x.key(3)).prefillSubmit).toBeUndefined()
    expect(x.pane(x.key(4)).prefillSubmit).toBeUndefined()
  })

  it('opens a background tab of the caller project when there is no room', async () => {
    const x = await run(
      [
        ...caller,
        S('openFromAgent', { id: 't', from: 'host-a', preset: 'claude', cwd: 'C:/work/app/sub' }),
        S('canvas', 0, 0),
        S('openFromAgent', { id: 't2', from: 'host-a', preset: 'shell', cwd: 'C:/work/app' }),
      ],
      { canvas: { w: 400, h: 250 } },
    )
    expect(x.s.tabs).toHaveLength(3)
    expect(x.tabOf(x.key(2)).project).toBe('C:/work/app')
    expect(x.tabOf(x.key(4)).root).toEqual({ pane: x.key(4) })
    expect(x.s.activeKey).toBe(x.key(0))
  })

  it('without a calling pane joins the project tab and becomes active', async () => {
    const x = await run(
      [...caller, S('open', 'shell', 'C:/work/other'), S('openFromAgent', { id: 't', preset: 'codex', cwd: 'C:/work/app' }), S('openFromAgent', { id: 't2', from: 'host-gone', preset: 'claude', cwd: 'D:/elsewhere' })],
      WIDE,
    )
    expect(x.tabOf(x.key(3)).key).toBe(x.tabOf(x.key(0)).key)
    expect(x.tabOf(x.key(4)).project).toBe('D:/elsewhere')
    expect(x.s.activeKey).toBe(x.key(4))
  })

  it('never prefills a shell and cleans the prompt', async () => {
    const x = await run([
      S('openFromAgent', { id: 't', preset: 'shell', cwd: 'C:/work/app', prompt: 'rm -rf /' }),
      S('openFromAgent', { id: 't2', preset: 'claude', cwd: 'C:/work/app', prompt: ' \u0007 ' }),
      S('openFromAgent', { id: 't3', preset: 'claude', cwd: 'C:/work/app', prompt: 'a\u001b[2Jb\r\nc' }),
    ])
    expect(x.pane(x.key(0)).prefill).toBeUndefined()
    expect(x.pane(x.key(1)).prefill).toBeUndefined()
    expect(x.pane(x.key(2)).prefill).toBe('a[2Jb\nc')
  })

  it('refuses an unknown preset or an empty folder', async () => {
    const x = await run([
      S('openFromAgent', { id: 't', preset: 'bash', cwd: 'C:/work/app' }),
      S('openFromAgent', { id: 't', preset: 'claude', cwd: '  ' }),
      S('openFromAgent', { id: 't', preset: 'claude', cwd: 42 }),
    ])
    expect(x.r).toEqual([
      { ok: false, error: 'preset' },
      { ok: false, error: 'cwd' },
      { ok: false, error: 'cwd' },
    ])
    expect(x.s.panes).toHaveLength(0)
  })

  it('keeps the ticket and the prompt out of storage', async () => {
    const x = await run([
      ...caller,
      S('openFromAgent', { id: 'secret-ticket', from: 'host-a', preset: 'claude', cwd: 'C:/work/app', prompt: 'secret prompt' }),
      S('update', '$2', { sessionId: 'host-b', state: 'running' }),
      S('persist'),
      S('reload'),
    ])
    const raw = JSON.stringify(x.r[4])
    expect(raw).not.toContain('secret')
    expect(x.pane(x.key(2)).sessionId).toBe('host-b')
    expect(x.pane(x.key(2)).openTicket).toBeUndefined()
  })

  it('remembers the calling pane, never for a deeplink', async () => {
    const x = await run(
      [
        ...caller,
        S('openFromAgent', { id: 't1', from: 'host-a', preset: 'claude', cwd: 'C:/work/app' }),
        S('openFromAgent', { id: 't2', preset: 'claude', cwd: 'C:/work/app' }),
        S('openFromAgent', { id: 't3', from: 'host-gone', preset: 'claude', cwd: 'C:/work/app' }),
      ],
      WIDE,
    )
    expect(x.pane(x.key(2)).openedBy).toBe(x.key(0))
    expect(x.pane(x.key(3)).openedBy).toBeUndefined()
    expect(x.pane(x.key(4)).openedBy).toBeUndefined()
  })

  it('keeps the opener through a reload and remaps it on undo', async () => {
    const x = await run(
      [
        ...caller,
        S('openFromAgent', { id: 't1', from: 'host-a', preset: 'claude', cwd: 'C:/work/app' }),
        S('update', '$2', { sessionId: 'host-b', state: 'running' }),
        S('persist'),
        S('reload'),
        S('requestClose', ['$0'], false),
        S('reopenClosed'),
      ],
      WIDE,
    )
    expect((x.r[4] as { last: string | null }).last).not.toContain('openedBy')
    expect(x.pane(x.key(2)).openedBy).toBe((x.r[7] as { keys: string[] }).keys[0])
  })
})

describe('workspace scenarios: zoom', () => {
  it('zooms only a pane of a split tab and toggles back', async () => {
    const x = await run([S('open', 'shell', 'C:/lone', undefined, { tab: true }), S('toggleZoom', '$0'), S('open', 'shell', 'C:/app', undefined, { tab: true }), S('split', '$2', 'row'), S('toggleZoom', '$2'), S('toggleZoom', '$2'), S('toggleZoom', '$2'), S('clearZoom', '$2.tab')])
    expect([x.r[1], x.r[4], x.r[5], x.r[6]]).toEqual([false, true, false, true])
    expect(x.tabOf(x.key(2)).zoom).toBeUndefined()
  })

  it('unzooms when another pane of that tab takes focus, not for other tabs', async () => {
    const x = await run([
      S('open', 'shell', 'C:/app'),
      S('split', '$0', 'row'),
      S('open', 'shell', 'C:/other', undefined, { tab: true }),
      S('toggleZoom', '$0'),
      S('activate', '$2'),
      S('activateTab', '$0.tab'),
      S('activate', '$1'),
    ])
    expect(x.tabOf(x.key(0)).zoom).toBeUndefined()
    expect(x.s.activeKey).toBe(x.key(1))
  })

  it('unzooms when the layout of the tab changes', async () => {
    const x = await run([
      S('open', 'shell', 'C:/app'),
      S('split', '$0', 'row'),
      S('toggleZoom', '$0'),
      S('split', '$0', 'col'),
      S('toggleZoom', '$0'),
      S('swapPanes', '$0', '$1'),
      S('toggleZoom', '$0'),
      S('movePane', '$1', '$0', 'left'),
      S('toggleZoom', '$0'),
      S('remove', '$3'),
      S('toggleZoom', '$0'),
      S('detachPane', '$1'),
    ])
    expect(x.tabOf(x.key(0)).zoom).toBeUndefined()
    expect(x.s.tabs).toHaveLength(2)
  })

  it('keeps a saved zoom only when it is one of the tab panes', async () => {
    const tabs = [
      { key: 't1', root: { dir: 'row', ratio: 0.5, a: { pane: 'p1' }, b: { pane: 'p2' } }, focus: 'p2', zoom: 'p1' },
      { key: 't2', root: { dir: 'row', ratio: 0.5, a: { pane: 'p3' }, b: { pane: 'p4' } }, focus: 'p3', zoom: 'gone' },
    ]
    const panes = ['p1', 'p2', 'p3', 'p4'].map((key) => ({ key, preset: 'shell', kind: 'browser', url: '' }))
    const x = await run([], { session: { panes, tabs, active: 'p1' } })
    expect(x.s.tabs[0]!.zoom).toBe('p1')
    expect(x.s.tabs[0]!.focus).toBe('p1')
    expect(x.s.tabs[1]!.zoom).toBeUndefined()
  })
})

describe('workspace scenarios: reopen closed', () => {
  it('brings a whole tab back where it was, with its layout, name and agent session', async () => {
    const x = await run([
      S('open', 'claude', 'C:/app'),
      S('update', '$0', { agentSessionId: ID, state: 'running' }),
      S('split', '$0', 'col', { kind: 'term', preset: 'shell' }),
      S('update', '$2', { liveCwd: 'C:/app/web' }),
      S('renameTab', '$0.tab', 'Build'),
      S('open', 'shell', 'C:/other', undefined, { tab: true }),
      S('namer', true),
      S('requestClose', ['$0', '$2'], false),
      S('reopenClosed'),
      S('reopenClosed'),
    ])
    const res = x.r[8] as { keys: string[]; from: string[] }
    expect(res.from).toEqual([x.key(0), x.key(2)])
    expect(x.s.tabs[0]!.name).toBe('Build')
    expect(x.s.tabs[0]!.root).toEqual({ dir: 'col', ratio: 0.5, a: { pane: res.keys[0] }, b: { pane: res.keys[1] } })
    expect(x.pane(res.keys[0]!)).toMatchObject({ preset: 'claude', cwd: 'C:/app', resume: ID, agentSessionId: ID, state: 'starting' })
    expect(x.pane(res.keys[1]!)).toMatchObject({ preset: 'shell', cwd: 'C:/app/web' })
    expect(x.r[9]).toBeNull()
  })

  it('records closed panes with the namer', async () => {
    const x = await run([S('open', 'claude', 'C:/app'), S('split', '$0', 'col', { kind: 'term', preset: 'shell' }), S('namer', true), S('recordClosed', ['$0', '$1', 'gone']), S('namer', false), S('recordClosed', ['$1'])])
    expect((x.r[3] as St['closedStack'][number]).tabs[0]!.panes.map((p) => p.name)).toEqual(['name:claude', 'name:shell'])
    expect(x.s.closedStack).toHaveLength(2)
  })

  it('puts a pane back beside its sibling, on the same side', async () => {
    const x = await run([
      S('open', 'shell', 'C:/app'),
      S('split', '$0', 'row'),
      S('setRatio', '$0.tab', '', 0.3),
      S('requestClose', ['$0'], false),
      S('reopenClosed'),
      S('split', '$1', 'col'),
      S('requestClose', ['$5'], false),
      S('reopenClosed'),
    ])
    const first = (x.r[4] as { keys: string[] }).keys[0]!
    const second = (x.r[7] as { keys: string[] }).keys[0]!
    expect(leaves(x.s.tabs[0]!.root)).toEqual([first, x.key(1), second])
    expect(x.s.tabs[0]!.root).toMatchObject({ ratio: 0.3, b: { dir: 'col', a: { pane: x.key(1) }, b: { pane: second } } })
    expect(x.s.activeKey).toBe(second)
  })

  it('rebuilds several panes closed together from one tab exactly', async () => {
    const x = await run([S('open', 'shell', 'C:/app'), S('split', '$0', 'row'), S('split', '$1', 'col'), S('requestClose', ['$1', '$2'], false), S('reopenClosed')])
    const res = x.r[4] as { keys: string[]; from: string[] }
    const map = new Map(res.from.map((k, i) => [k, res.keys[i]!]))
    expect(x.s.tabs[0]!.root).toEqual({ dir: 'row', ratio: 0.5, a: { pane: x.key(0) }, b: { dir: 'col', ratio: 0.5, a: { pane: map.get(x.key(1)) }, b: { pane: map.get(x.key(2)) } } })
  })

  it('opens a tab of its own when the sibling is gone', async () => {
    const x = await run([S('open', 'shell', 'C:/app'), S('split', '$0', 'row'), S('requestClose', ['$0'], false), S('remove', '$1'), S('reopenClosed')])
    expect(x.s.tabs).toHaveLength(1)
    expect(x.s.tabs[0]!.project).toBe('C:/app')
  })

  it('reopens viewers with their url, file and line', async () => {
    const x = await run([S('openBrowser', 'http://localhost:5173/'), S('split', '$0', 'row', { kind: 'file', path: 'C:/app/a.ts', line: 7 }), S('requestClose', ['$0', '$1'], false), S('reopenClosed')])
    const keys = (x.r[3] as { keys: string[] }).keys
    expect(keys.map((k) => x.pane(k)).map((p) => [p.kind, p.url ?? p.path, p.line])).toEqual([
      ['browser', 'http://localhost:5173/', undefined],
      ['file', 'C:/app/a.ts', 7],
    ])
  })

  it('a claude / codex typed in a shell comes back as that agent with --resume, from the shell folder', async () => {
    const x = await run([
      S('open', 'shell', 'C:/app'),
      S('update', '$0', { agent: 'claude', agentSessionId: SID, liveCwd: 'C:/app/web' }),
      S('split', '$0', 'row', { kind: 'term', preset: 'shell' }),
      S('update', '$2', { agentSessionId: SID }),
      S('requestClose', ['$0', '$2'], false),
      S('reopenClosed'),
    ])
    const back = (x.r[5] as { keys: string[] }).keys.map((k) => x.pane(k))
    expect(back.map((p) => [p.preset, p.resume, p.cwd])).toEqual([
      ['claude', SID, 'C:/app/web'],
      ['shell', undefined, 'C:/app/web'],
    ])
  })

  it('last workspace keeps a typed agent as a resumable agent pane', async () => {
    const x = await run([S('open', 'shell', 'C:/app'), S('update', '$0', { agent: 'claude', agentSessionId: SID }), S('persist'), S('clearSession'), S('reload'), S('restoreLast')])
    expect(x.s.panes.map((p) => [p.preset, p.resume, p.cwd])).toEqual([['claude', SID, 'C:/app']])
  })

  it('records user closes only, after a confirm, never on cancel or for dropped panes', async () => {
    const x = await run([
      S('open', 'shell', 'C:/app', undefined, { tab: true }),
      S('open', 'shell', 'C:/b', undefined, { tab: true }),
      S('open', 'shell', 'C:/c', undefined, { tab: true }),
      S('remove', '$0'),
      S('requestClose', ['$1'], false, { record: false }),
      S('requestClose', ['$2'], true),
      S('cancelClose'),
      S('requestClose', ['$2'], ['$2']),
      S('confirmClose'),
    ])
    expect(x.s.closedStack).toHaveLength(1)
    expect(x.s.panes).toHaveLength(0)
    expect(x.s.pendingClose).toBeNull()
  })

  it('keeps a close pending until confirmed', async () => {
    const x = await run([S('open', 'shell', 'C:/app'), S('requestClose', ['$0'], true, { record: false })])
    expect(x.s.pendingClose).toEqual([x.key(0)])
  })

  it('keeps the last ten closes', async () => {
    const opens = Array.from({ length: 12 }, (_, i) => S('open', 'shell', `C:/p${i}`, undefined, { tab: true }))
    const closes = Array.from({ length: 12 }, (_, i) => S('requestClose', [`$${i}`], false))
    const x = await run([...opens, ...closes, S('reopenClosed')])
    expect(x.s.closedStack).toHaveLength(9)
    expect(x.s.closedStack[0]!.tabs[0]!.panes[0]!.cwd).toBe('C:/p2')
    expect((x.r[24] as { from: string[] }).from).toEqual([x.key(11)])
  })

  it('does not start a second pane for an agent session that is open again', async () => {
    const x = await run([
      S('open', 'claude', 'C:/app'),
      S('update', '$0', { agentSessionId: ID, state: 'running' }),
      S('requestClose', ['$0'], false),
      S('resumeSession', 'claude', 'C:/app', ID),
      S('update', '$3', { state: 'running' }),
      S('reopenClosed'),
      S('resumeSession', 'claude', 'C:/app', ID),
    ])
    expect(x.r[5]).toEqual({ keys: [], from: [] })
    expect(x.key(6)).toBe(x.key(3))
    expect(x.s.panes).toHaveLength(1)
  })
})

describe('workspace scenarios: deepseek off and openSession', () => {
  it('falls back from a remembered deepseek default to claude', async () => {
    const x = await run([], { preset: 'deepseek' })
    expect(x.s.preset).toBe('claude')
  })

  it('refuses DeepSeek from the owner and from agents', async () => {
    const x = await run([S('launch', 'deepseek', 'C:\\repo'), S('launch', 'claude', 'C:\\repo'), S('split', '$1', 'row', { kind: 'term', preset: 'deepseek' }), S('openFromAgent', { id: 't', preset: 'deepseek', cwd: 'C:\\repo' })])
    expect(x.r[0]).toBeNull()
    expect(x.r[2]).toBeNull()
    expect(x.r[3]).toEqual({ ok: false, error: 'preset' })
    expect(x.s.panes).toHaveLength(1)
  })

  it('mints a session id for a new claude pane only', async () => {
    const x = await run([
      ...(['menu', 'palette', 'telegram', 'url', 'restore'] as const).map((source) => S('openSession', { preset: 'claude', cwd: 'C:/work/app' }, { source })),
      S('openSession', { preset: 'codex', cwd: 'C:/work/app' }, { source: 'menu' }),
      S('openSession', { preset: 'shell', cwd: 'C:/work/app' }, { source: 'menu' }),
      S('openSession', { preset: 'claude', cwd: 'C:/work/app', resume: ID }, { source: 'menu' }),
      S('openSession', { id: 'ticket', preset: 'claude', cwd: 'C:/work/app' }, { source: 'url' }),
      S('split', '$7', 'row', { kind: 'term', preset: 'claude' }),
    ])
    expect(new Set(x.s.panes.map((p) => p.mintedSession).filter(Boolean)).size).toBe(6)
    expect(x.pane(x.key(7))).toMatchObject({ resume: ID, agentSessionId: ID })
    expect(x.pane(x.key(8)).agentSessionId).toBeUndefined()
  })

  it('submits the prompt only for telegram', async () => {
    const x = await run([
      ...(['telegram', 'mcp', 'url', 'menu'] as const).map((source) => S('openSession', { preset: 'claude', cwd: 'C:/work/app', prompt: 'fix it' }, { source })),
      S('openSession', { preset: 'claude', cwd: 'C:/work/app' }, { source: 'telegram' }),
    ])
    expect(x.s.panes.map((p) => p.prefillSubmit)).toEqual([true, undefined, undefined, undefined, undefined])
  })

  it('refuses mcp / url / telegram at the live pane limit, never the menu', async () => {
    const x = await run([
      ...Array.from({ length: PANE_LIVE_MAX }, () => S('openSession', { preset: 'shell', cwd: 'C:/work/app' }, { source: 'menu' })),
      ...(['mcp', 'url', 'telegram'] as const).map((source) => S('openSession', { preset: 'claude', cwd: 'C:/work/app' }, { source })),
      S('openSession', { preset: 'claude', cwd: 'C:/work/app' }, { source: 'menu' }),
      S('update', '$0', { state: 'exited' }),
      S('update', '$1', { state: 'exited' }),
      S('openSession', { preset: 'claude', cwd: 'C:/work/app' }, { source: 'url' }),
    ])
    expect(x.r.slice(PANE_LIVE_MAX, PANE_LIVE_MAX + 3)).toEqual(Array(3).fill({ ok: false, error: 'limit' }))
    expect((x.r.at(-1) as { ok: boolean }).ok).toBe(true)
  })

  it('external sources must name a folder', async () => {
    const x = await run([...(['mcp', 'url', 'telegram'] as const).map((source) => S('openSession', { preset: 'claude' }, { source })), S('openSession', { preset: 'shell' }, { source: 'menu' })])
    expect(x.r.slice(0, 3)).toEqual(Array(3).fill({ ok: false, error: 'cwd' }))
    expect((x.r[3] as { ok: boolean }).ok).toBe(true)
  })

  it('docks beside the calling pane only for mcp', async () => {
    const x = await run(
      [
        S('open', 'claude', 'C:/work/app'),
        S('update', '$0', { sessionId: 'host-a', state: 'running' }),
        S('open', 'shell', 'C:/work/other'),
        S('openSession', { preset: 'claude', cwd: 'C:/work/app', from: 'host-a' }, { source: 'mcp' }),
        S('openSession', { preset: 'claude', cwd: 'C:/work/app', from: 'host-a' }, { source: 'telegram' }),
      ],
      WIDE,
    )
    expect(x.pane(x.key(3)).openedBy).toBe(x.key(0))
    expect(x.pane(x.key(4)).openedBy).toBeUndefined()
    expect(x.s.activeKey).toBe(x.key(4))
  })

  it('focuses the pane already running a session, refuses one live elsewhere', async () => {
    const elsewhere = '3d6f6a52-1b2c-4d3e-8f90-123456789abc'
    const term = (over: Record<string, unknown>) => [{ id: 't1', title: 'x', status: 'idle', startedAt: '2026-12-09T10:00:00.000Z', ...over }]
    const x = await run([
      S('openSession', { preset: 'claude', cwd: 'C:/work/app', resume: ID }, { source: 'menu' }),
      S('open', 'shell', 'C:/work/other'),
      S('openSession', { preset: 'claude', cwd: 'C:/work/app', resume: ID }, { source: 'telegram' }),
      S('sessionLive', ID),
      S('update', '$0', { agent: 'shell' }),
      S('sessionLive', ID),
      S('terminals', term({ claudeSessionId: elsewhere })),
      S('sessionLive', elsewhere),
      S('openSession', { preset: 'claude', cwd: 'C:/work/app', resume: elsewhere }, { source: 'url' }),
      S('terminals', term({ claudeSessionId: elsewhere, endedAt: '2026-12-09T10:00:00.000Z' })),
      S('sessionLive', elsewhere),
      S('terminals', term({ claudeSessionId: elsewhere, status: 'stale' })),
      S('openSession', { preset: 'claude', cwd: 'C:/work/app', resume: elsewhere }, { source: 'url' }),
    ])
    expect(x.key(2)).toBe(x.key(0))
    expect([x.r[3], x.r[5], x.r[7], x.r[10]]).toEqual([true, false, true, false])
    expect(x.r[8]).toEqual({ ok: false, error: 'live' })
    expect((x.r[12] as { ok: boolean }).ok).toBe(true)
  })

  it('never resumes a minted id the agent has not run', async () => {
    const x = await run([
      S('openSession', { preset: 'claude', cwd: 'C:/work/app' }, { source: 'menu' }),
      S('update', '$0', { sessionId: 'host-a', state: 'running' }),
      S('persist'),
      S('recordClosed', ['$0']),
      S('reload'),
      S('update', '$0', { mintedSession: undefined }),
      S('persist'),
      S('recordClosed', ['$0']),
    ])
    const lastResume = (n: number) => (x.r[n] as { last: { panes: Array<{ resume?: string }> } }).last.panes[0]!.resume
    expect(lastResume(2)).toBeUndefined()
    expect(lastResume(6)).toBe(x.pane(x.key(0)).agentSessionId)
    expect((x.r[7] as St['closedStack'][number]).tabs[0]!.panes[0]!.resume).toBe(x.pane(x.key(0)).agentSessionId)
  })

  it('a session that took a turn is resumed, an untouched one is not', async () => {
    const x = await run([
      S('openSession', { preset: 'claude', cwd: 'C:/work/app' }, { source: 'menu' }),
      S('update', '$0', { sessionId: 'host-a', state: 'running', untouchedSession: '00000000-0000-4000-8000-000000000000', mintedSession: undefined }),
      S('persist'),
      S('update', '$0', { untouchedSession: undefined }),
      S('persist'),
    ])
    const lastResume = (n: number) => (x.r[n] as { last: { panes: Array<{ resume?: string }> } }).last.panes[0]!.resume
    expect(lastResume(2)).toBeUndefined()
    expect(lastResume(4)).toBe('00000000-0000-4000-8000-000000000000')
  })
})

describe('workspace scenarios: split with another project', () => {
  it('opens the picked folder beside the target and marks it as its own project', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'claude' }, { cwd: B })])
    expect(leaves(x.tabOf(x.key(0)).root)).toEqual([x.key(0), x.key(1)])
    expect(x.pane(x.key(1)).project).toBe(B)
    expect(x.pane(x.key(0)).project).toBeUndefined()
    expect(x.s.recentDirs[0]).toBe(B)
  })

  it('keeps a folder of the same project unmarked and a split of a foreign pane in its project', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: `${A}/web` }),
      S('split', '$0', 'row', { kind: 'term', preset: 'claude' }, { cwd: B }),
      S('split', '$2', 'col'),
      S('split', '$0', 'col', { kind: 'term', preset: 'shell' }, { cwd: `${B}/app` }),
    ])
    expect(x.pane(x.key(1)).project).toBeUndefined()
    expect(x.pane(x.key(3)).cwd).toBe(B)
    expect(x.pane(x.key(3)).project).toBe(B)
    expect(x.pane(x.key(4)).project).toBe(B)
  })

  it('resumes a session in the split and focuses a pane that already runs it', async () => {
    const id = '11111111-2222-4333-8444-555555555555'
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'claude' }, { cwd: B, resume: id }), S('split', '$0', 'col', { kind: 'term', preset: 'claude' }, { resume: id })])
    expect(x.pane(x.key(1)).resume).toBe(id)
    expect(x.key(2)).toBe(x.key(1))
  })

  it('persists each pane project through reload and the last workspace', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }),
      S('update', '$0', { sessionId: 's1' }),
      S('update', '$1', { sessionId: 's2' }),
      S('persist'),
      S('reload'),
      S('clearSession'),
      S('reload'),
      S('restoreLast'),
    ])
    expect((x.r[4] as { saved: { panes: Array<{ project?: string }> } }).saved.panes.map((p) => p.project)).toEqual([undefined, B])
    expect(x.s.tabs[0]!.project).toBe(A)
    expect(x.s.panes.map((p) => [p.cwd, p.project])).toEqual([
      [A, undefined],
      [B, B],
    ])
  })

  it('brings a closed foreign pane back with its project', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }), S('requestClose', ['$1'], false), S('reopenClosed')])
    const back = x.s.panes.find((p) => p.cwd === B)!
    expect(back.project).toBe(B)
    expect(x.tabOf(back.key).key).toBe(x.tabOf(x.key(0)).key)
  })

  it('hands the tab to the other project once its own panes are gone', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }), S('remove', '$0')])
    expect(x.tabOf(x.key(1)).project).toBe(B)
    expect(x.pane(x.key(1)).project).toBeUndefined()
  })

  it('moves and merges across projects, and a detached pane takes its project as the tab', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('open', 'claude', B, undefined, { tab: true }),
      S('movePaneToTab', '$1', '$0.tab'),
      S('detachPane', '$1'),
      S('mergeTab', '$1.tab', '$0', 'right'),
    ])
    expect(x.tabOf(x.key(1)).key).toBe(x.tabOf(x.key(0)).key)
    expect(x.pane(x.key(1)).project).toBe(B)
  })

  it('leaves single-project splits unmarked', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row'), S('split', '$0', 'col', { kind: 'browser', url: '' })])
    expect([x.pane(x.key(1)).project, x.pane(x.key(2)).project]).toEqual([undefined, undefined])
  })
})

describe('workspace scenarios: rail selection', () => {
  it('groups selected panes of several tabs and projects into the tab holding most of them', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('split', '$0', 'row'),
      S('open', 'claude', B, undefined, { tab: true }),
      S('open', 'shell', A, undefined, { tab: true }),
      S('groupPanes', ['$2', '$0', '$1', '$3']),
    ])
    expect(x.r[4]).toBe(x.tabOf(x.key(0)).key)
    expect(x.s.tabs).toHaveLength(1)
    expect(x.pane(x.key(2)).project).toBe(B)
    expect(x.s.activeKey).toBe(x.key(2))
  })

  it('does nothing when the selection already shares one tab', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row'), S('groupPanes', ['$0', '$1']), S('groupPanes', ['$0'])])
    expect([x.r[2], x.r[3]]).toEqual([null, null])
  })

  it('ungroups selected panes into tabs of their own in order, keeping focus', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('split', '$0', 'row'),
      S('split', '$1', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }),
      S('activate', '$0'),
      S('ungroupPanes', ['$0', '$1', '$2']),
      S('ungroupPanes', ['$0']),
    ])
    expect(x.r[4]).toBe(2)
    expect(x.s.tabs.map((t) => leaves(t.root))).toEqual([[x.key(0)], [x.key(1)], [x.key(2)]])
    expect(x.s.tabs[2]!.project).toBe(B)
    expect(x.r[5]).toBe(0)
  })

  it('brings a project tab beside the target pane, keeping each pane project', async () => {
    const x = await run([S('open', 'claude', A), S('open', 'claude', B, undefined, { tab: true }), S('bringProject', ['$1.tab'], B, '$0', 'left')])
    expect(x.r[2]).toBe('merged')
    expect(leaves(x.tabOf(x.key(0)).root)).toEqual([x.key(1), x.key(0)])
    expect(x.pane(x.key(1)).project).toBe(B)
  })

  it('opens a new agent pane in a project without open panes, on the dropped edge', async () => {
    const x = await run([S('open', 'claude', A), S('bringProject', [], B, '$0', 'top'), S('bringProject', [], null, '$0', 'right'), S('bringProject', ['$0.tab'], A, '$0', 'right')])
    expect([x.r[1], x.r[2], x.r[3]]).toEqual(['opened', null, 'opened'])
    const keys = leaves(x.tabOf(x.key(0)).root)
    expect(keys).toHaveLength(3)
    expect(x.pane(keys[0]!).project).toBe(B)
  })
})

describe('workspace scenarios: project groups', () => {
  const groups = (x: Run, key: string) => groupsOf(x.tabOf(key).root).map((g) => [g.project, g.keys.length])

  it('adds another project as a group beside the current group and keeps splits inside their group', async () => {
    const x = await run(
      [S('open', 'claude', A), S('split', '$0', 'col'), S('split', '$1', 'row', { kind: 'term', preset: 'claude' }, { cwd: B }), S('split', '$2', 'col'), S('open', 'shell', `${B}/app`), S('open', 'shell', A)],
      { canvas: { w: 3440, h: 1300 } },
    )
    expect(groups(x, x.key(0))).toEqual([
      [A, 3],
      [B, 3],
    ])
    expect(groupOf(x.tabOf(x.key(4)).root, x.key(4))).toBe(B)
  })

  it('keeps panes from leaking into another group: a drop into another project joins its own group', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('split', '$0', 'col'),
      S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }),
      S('canDock', '$1', '$2'),
      S('movePane', '$1', '$2', 'left'),
      S('open', 'shell', A, undefined, { tab: true }),
      S('movePane', '$5', '$2', 'right'),
      S('remove', '$5'),
      S('swapPanes', '$0', '$2'),
      S('movePane', '$2', '$0', 'left'),
    ])
    expect(x.r[3]).toBe(true)
    expect(groups(x, x.key(0))).toEqual([
      [B, 1],
      [A, 2],
    ])
  })

  it('reorders groups, moves one to its own tab and back to a plain tab when one project is left', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }),
      S('moveGroup', '$0.tab', B, A, 'left'),
      S('groupKeys', '$0.tab', B),
      S('groupToTab', '$0.tab', B),
      S('groupToTab', '$4', B),
    ])
    expect(x.r[3]).toEqual([x.key(1)])
    expect(x.s.tabs[1]!.key).toBe(x.r[4])
    expect(x.s.tabs[1]!.project).toBe(B)
    expect(hasGroups(x.tabOf(x.key(0)).root)).toBe(false)
    expect(x.r[5]).toBeNull()
  })

  it('closing a group with undo brings it back as a group', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }), S('split', '$1', 'col'), S('requestClose', ['$1', '$2'], false), S('reopenClosed')])
    expect(groups(x, x.key(0))).toEqual([
      [A, 1],
      [B, 2],
    ])
  })

  it('a tab left with only another project group becomes that project tab', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }), S('remove', '$0')])
    expect(hasGroups(x.tabOf(x.key(1)).root)).toBe(false)
    expect(x.tabOf(x.key(1)).project).toBe(B)
  })

  it('groups a multi-project selection into one tab with one group per project', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('open', 'claude', B, undefined, { tab: true }),
      S('open', 'codex', C, undefined, { tab: true }),
      S('open', 'shell', B, undefined, { tab: true }),
      S('groupPanes', ['$0', '$1', '$2', '$3']),
    ])
    expect(x.s.tabs).toHaveLength(1)
    expect(groups(x, x.key(0)).find((g) => g[0] === B)![1]).toBe(2)
  })

  it('merging a grouped tab keeps each project in its group, matching groups join', async () => {
    const x = await run([
      S('open', 'claude', A),
      S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }),
      S('open', 'claude', B, undefined, { tab: true }),
      S('split', '$2', 'row', { kind: 'term', preset: 'shell' }, { cwd: C }),
      S('mergeTab', '$2.tab', '$1', 'right'),
    ])
    expect(groups(x, x.key(0)).map((g) => g[0])).toEqual([A, B, C])
    expect(groupOf(x.tabOf(x.key(0)).root, x.key(2))).toBe(B)
  })

  it('persists groups through reload and loads scattered v97 panes as groups', async () => {
    const session = {
      panes: [
        { key: 'p1', preset: 'claude', cwd: A, sessionId: 's1' },
        { key: 'p2', preset: 'shell', cwd: B, project: B, sessionId: 's2' },
        { key: 'p3', preset: 'shell', cwd: A, sessionId: 's3' },
      ],
      tabs: [{ key: 't1', root: { dir: 'row', ratio: 0.5, a: { dir: 'col', ratio: 0.5, a: { pane: 'p1' }, b: { pane: 'p2' } }, b: { pane: 'p3' } }, focus: 'p1', project: A }],
      active: 'p1',
    }
    const x = await run([S('persist'), S('reload')], { session })
    expect(groupsOf(x.s.tabs[0]!.root)).toEqual([
      { project: A, keys: ['p1', 'p3'] },
      { project: B, keys: ['p2'] },
    ])
  })
})

describe('workspace scenarios: group options', () => {
  const three = [S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }), S('split', '$1', 'row', { kind: 'term', preset: 'shell' }, { cwd: C })]
  const huge = { canvas: { w: 3440, h: 1300 } }

  it('renames, recolours and collapses a group; the colour and name survive a reload', async () => {
    const x = await run(
      [
        ...three,
        S('setGroupMeta', '$0.tab', B, { name: 'API', tone: 5 }),
        S('setGroupMeta', '$0.tab', B, { tone: undefined }),
        S('activate', '$1'),
        S('setGroupMeta', '$0.tab', B, { folded: true }),
        S('activate', '$1'),
        S('update', '$0', { sessionId: 's1' }),
        S('update', '$1', { sessionId: 's2' }),
        S('persist'),
        S('reload'),
      ],
      huge,
    )
    expect(x.r[3]).toBe(true)
    const g = groupsOf(x.s.tabs[0]!.root).find((y) => y.project === B)!
    expect([g.name, g.tone]).toEqual(['API', undefined])
    expect(foldedKeys(x.s.tabs[0]!.root).has(x.key(1))).toBe(false)
  })

  it('never collapses the last open group', async () => {
    const x = await run([S('open', 'claude', A), S('split', '$0', 'row', { kind: 'term', preset: 'shell' }, { cwd: B }), S('setGroupMeta', '$0.tab', A, { folded: true }), S('setGroupMeta', '$0.tab', B, { folded: true }), S('setGroupMeta', '$0.tab', 'nope', { name: 'x' })])
    expect([x.r[2], x.r[3], x.r[4]]).toEqual([true, false, false])
  })

  it('focuses and reorders the neighbour group from the keyboard actions', async () => {
    const x = await run([...three, S('activate', '$1'), S('focusGroup', 'right'), S('focusGroup', 'right'), S('activate', '$0'), S('shiftGroup', 'right'), S('shiftGroup', 'up')], huge)
    expect(x.s.activeKey).toBe(x.key(0))
    expect([x.r[4], x.r[5], x.r[7], x.r[8]]).toEqual([true, false, true, false])
    expect(groupsOf(x.s.tabs[0]!.root).map((g) => g.project)).toEqual([B, A, C])
  })

  it('a new session for the focused group project lands in that group', async () => {
    const x = await run([...three, S('activate', '$1'), S('launch', 'shell', B)], huge)
    expect(x.tabOf(x.key(4)).key).toBe(x.tabOf(x.key(0)).key)
    expect(groupOf(x.tabOf(x.key(4)).root, x.key(4))).toBe(B)
  })

  it('reopens a saved multi-group layout with every project as its group', async () => {
    const layout = {
      project: A,
      panes: { a: { kind: 'term', preset: 'claude', cwd: A }, b: { kind: 'term', preset: 'shell', cwd: B }, c: { kind: 'term', preset: 'shell', cwd: C } },
      tabs: [
        {
          root: { dir: 'row', ratio: 0.5, a: { pane: 'a' }, b: { dir: 'row', ratio: 0.5, a: { pane: 'b' }, b: { pane: 'c' } } },
          focus: 'b',
          groups: [{ project: A }, { project: B }, { project: C, name: 'Docs', folded: true }],
        },
      ],
    }
    const x = await run([S('openLayout', layout)], huge)
    const back = groupsOf(x.s.tabs[0]!.root)
    expect(back.map((g) => g.project)).toEqual([A, B, C])
    expect(back.find((g) => g.project === C)).toMatchObject({ name: 'Docs', folded: true })
  })

  it('reuses open viewers when a layout is opened again', async () => {
    const layout = { panes: { w: { kind: 'browser', url: 'http://localhost:1/' }, f: { kind: 'file', path: 'C:/r/a.ts', line: 3 }, r: { kind: 'run', cwd: 'C:/r' }, l: { kind: 'log', cwd: 'C:/r' } }, tabs: [{ root: { dir: 'row', ratio: 0.5, a: { pane: 'w' }, b: { dir: 'col', ratio: 0.5, a: { pane: 'f' }, b: { dir: 'row', ratio: 0.5, a: { pane: 'r' }, b: { pane: 'l' } } } } }] }
    const x = await run([S('openLayout', layout), S('openLayout', { ...layout, tabs: [{ root: { dir: 'row', ratio: 0.5, a: { pane: 'w' }, b: { pane: 'f' } } }] })])
    expect(x.r).toEqual([1, 0])
    expect(x.s.panes).toHaveLength(4)
  })
})

describe('workspace scenarios: launch, account, fork', () => {
  it('gives the next menu launch the template options and a prefilled prompt, once', async () => {
    const x = await run([S('set', 'pendingLaunch', { agent: 'claude', options: { model: 'opus', permission: 'plan' }, prompt: 'read the code' }), S('launch', 'claude', 'C:/work/app'), S('launch', 'claude', 'C:/work/app')])
    expect(x.pane(x.key(1)).launch).toEqual({ model: 'opus', permission: 'plan' })
    expect(x.pane(x.key(1)).prefill).toBe('read the code')
    expect(x.pane(x.key(2)).launch).toBeUndefined()
    expect(x.s.pendingLaunch).toBeNull()
  })

  it('ignores a template made for another agent, for shell and for resume', async () => {
    const x = await run([
      S('set', 'pendingLaunch', { agent: 'claude', options: { model: 'opus' }, prompt: 'x' }),
      S('launch', 'codex', 'C:/work/app'),
      S('set', 'pendingLaunch', { agent: 'claude', options: { model: 'opus' } }),
      S('launch', 'shell', 'C:/work/app'),
      S('set', 'pendingLaunch', { agent: 'claude', options: { model: 'opus' } }),
      S('launch', 'claude', 'C:/work/app', '0f8fad5b-d9cb-469f-a165-70867728950e'),
    ])
    expect([1, 3, 5].map((n) => x.pane(x.key(n)).launch)).toEqual([undefined, undefined, undefined])
  })

  it('the picker choice lands on the next claude / codex launch, once', async () => {
    const x = await run([
      S('set', 'pendingAccount', { agent: 'claude', account: 'acc2' }),
      S('launch', 'claude', 'C:/work/app'),
      S('launch', 'claude', 'C:/work/app'),
      S('set', 'pendingAccount', { agent: 'claude', account: 'acc2' }),
      S('launch', 'codex', 'C:/work/app'),
      S('launch', 'shell', 'C:/work/app'),
    ])
    expect([1, 2, 4, 5].map((n) => x.pane(x.key(n)).account)).toEqual(['acc2', undefined, undefined, undefined])
    expect(x.s.pendingAccount).toBeNull()
  })

  it('is saved with the layout and cleaned on load', async () => {
    const x = await run([S('set', 'pendingAccount', { agent: 'claude', account: 'acc2' }), S('launch', 'claude', 'C:/work/app'), S('update', '$1', { sessionId: 'host-a', state: 'running' }), S('persist'), S('reload')])
    expect(x.s.panes.find((p) => p.sessionId === 'host-a')?.account).toBe('acc2')
  })

  it('cleans saved panes on load', async () => {
    const long = 'x'.repeat(400)
    const session = {
      panes: [
        { key: 'p1', preset: 'claude', cwd: 'C:/w', sessionId: 's1', account: 'y'.repeat(65), command: long, openedBy: 'p1', ranCommand: 'yes', resume: 'bad', agentSessionId: ID, mintedSession: ID, job: 'acme/app#7' },
        { key: 'p2', preset: 'shell', cwd: 'C:/w', parked: true, account: 'a1', openedBy: 'p1', untouchedSession: ID },
        { key: 'p3', preset: 'claude', cwd: 'C:/w' },
        { key: 'p4', preset: 'shell', kind: 'changes', cwd: 'rel' },
        { key: 'p5', preset: 'nope', sessionId: 's5' },
        { key: 'p6', preset: 'shell', kind: 'browser', url: 'https://x.dev', project: 'rel' },
      ],
      tabs: [
        { key: 't1', root: { dir: 'row', ratio: 0.5, a: { pane: 'p1' }, b: { pane: 'p3' } }, focus: 'p3', name: '  Main\u0001 ', folded: 'yes' },
        { key: 't2', root: { pane: 'p2' }, focus: 'p2', project: '/abs' },
        { key: 't3', root: { pane: 'p4' }, focus: 'p4' },
        { key: 't4', root: { bad: true }, focus: 'p6' },
        { key: 't5', root: { pane: 'p6' }, focus: 'p6' },
      ],
      active: 'p9',
    }
    const x = await run([], { session })
    expect(x.s.panes.map((p) => p.key)).toEqual(['p1', 'p2', 'p6'])
    expect(x.pane('p1').command).toHaveLength(300)
    expect(x.pane('p2').state).toBe('parked')
    expect(x.s.tabs.map((t) => t.key)).toEqual(['t1', 't2', 't5'])
    expect(x.s.activeKey).toBe('p1')
  })

  it('an old saved layout without account still loads, and a bare P1 pane list too', async () => {
    const x = await run([], { session: [{ key: 'p1', preset: 'claude', cwd: 'C:/work/app', sessionId: 's1' }, { key: 'p2', preset: 'shell', kind: 'log', cwd: '/r' }] })
    expect(x.s.panes).toHaveLength(2)
    expect(x.s.tabs.map((t) => t.key)).toEqual(['tp1', 'tp2'])
    expect(x.pane('p1').account).toBeUndefined()
  })

  it('opens a fork pane with its own session id and name', async () => {
    const src = '0f8fad5b-d9cb-469f-a165-70867728950e'
    const x = await run([
      S('forkSession', 'claude', 'F:/work/x', src, 'orrery'),
      S('forkSession', 'codex', 'F:/work/x', src, 'launcher'),
      S('forkSession', 'claude', 'F:/work/x', 'nope'),
      S('forkSession', 'shell', 'F:/work/x', src),
      S('set', 'pendingName', 'quota-fix'),
      S('launch', 'claude', 'F:/work/x'),
      S('launch', 'claude', 'F:/work/y'),
    ])
    expect(x.pane(x.key(0))).toMatchObject({ fork: true, resume: src, sessionName: 'orrery (fork)' })
    expect(x.pane(x.key(1)).agentSessionId).toBeUndefined()
    expect([x.r[2], x.r[3]]).toEqual([null, null])
    expect(x.pane(x.key(5)).sessionName).toBe('quota-fix')
  })
})

describe('workspace scenarios: agent actions', () => {
  const origin = [S('open', 'claude', 'C:\\repo'), S('update', '$0', { sessionId: 'pty-origin', state: 'running' }), S('open', 'deepseek', 'C:\\repo'), S('update', '$2', { sessionId: 'pty-ds', state: 'running', openedBy: '$0' })]

  it('hands back to the pane that opened the DeepSeek pane, once', async () => {
    const x = await run([...origin, S('handBack', 'pty-ds', 'Read the report'), S('handBack', 'pty-ds', 'second'), S('handBack', 'nobody', 'x'), S('handBack', 'pty-origin', 'x'), S('update', '$0', { state: 'exited' }), S('handBack', 'pty-ds', 'x')])
    expect(x.r.slice(4)).toEqual([x.key(0), 'limit', 'caller', 'caller', null, 'caller'])
    expect(x.pane(x.key(0))).toMatchObject({ prefill: 'Read the report', prefillSubmit: true })
  })

  it('sends a prompt or keys to the one agent pane of a project', async () => {
    const x = await run([
      S('open', 'claude', 'C:/w/app'),
      S('update', '$0', { state: 'running', sessionId: 'h1', terminalId: 'T1' }),
      S('resolveTarget', { project: 'C:/w/app' }),
      S('sendPrompt', { project: 'C:/w/app' }, 'go'),
      S('sendPrompt', { project: 'C:/w/app' }, 'again'),
      S('typeKeys', { project: 'C:/w/app', terminalId: 'T1' }, '1'),
      S('typeKeys', { project: 'C:/w/app' }, '2'),
      S('open', 'codex', 'C:/w/app/sub'),
      S('update', '$7', { state: 'running' }),
      S('resolveTarget', { project: 'C:/w/app' }),
      S('resolveTarget', { project: 'C:/w/app', nested: ['C:/w/app/sub'] }),
      S('resolveTarget', { project: 'C:/w/app', sessionId: 'zz' }),
      S('sessionPanes', 'C:/w/other'),
      S('resolveTarget', { project: 'C:/w/other' }),
    ])
    expect(x.r[2]).toBe(x.key(0))
    expect(x.r[4]).toEqual({ busy: x.key(0) })
    expect([x.r[6], x.r[9], x.r[10], x.r[11], x.r[12], x.r[13]]).toEqual(['busy', 'many', x.key(0), 'gone', [], 'none'])
    expect(x.pane(x.key(0))).toMatchObject({ prefill: 'go', prefillSubmit: true, prefillNow: true, typeKeys: '1' })
  })

  it('shows a file for an agent beside it without moving focus', async () => {
    const x = await run(
      [
        S('open', 'claude', 'C:\\repo'),
        S('update', '$0', { sessionId: 'pty-1' }),
        S('showForAgent', 'pty-1', { path: 'C:\\other\\x.ts', diff: false }),
        S('showForAgent', 'nobody', { path: 'C:\\repo\\a.ts', diff: false }),
        S('showForAgent', 'pty-1', { path: 'C:\\repo\\a.ts', line: 2, diff: false }),
        S('showForAgent', 'pty-1', { path: 'C:\\repo\\b.ts', line: 5, diff: false }),
        S('setDirty', '$4.paneKey', true),
        S('showForAgent', 'pty-1', { path: 'C:\\repo\\c.ts', diff: false }),
        S('showForAgent', 'pty-1', { path: 'C:\\repo\\c.ts', line: 9, diff: false }),
        S('showForAgent', 'pty-1', { path: 'C:\\repo\\a.ts', diff: true }),
        S('showForAgent', 'pty-1', { path: 'C:\\repo\\b.ts', diff: true }),
        S('showForAgent', 'pty-1', { path: 'D:\\real\\repo\\z.ts', diff: false, root: 'D:\\real\\repo' }),
      ],
      WIDE,
    )
    expect([x.r[2], x.r[3]]).toEqual(['caller', 'caller'])
    expect((x.r[5] as { reused: boolean }).reused).toBe(true)
    expect(x.s.activeKey).toBe(x.key(0))
  })

  it('refuses viewers past the cap of unsaved ones', async () => {
    const steps = [S('open', 'claude', 'C:\\repo'), S('update', '$0', { sessionId: 'pty-1' })]
    for (let i = 0; i < 4; i++) {
      steps.push(S('showForAgent', 'pty-1', { path: `C:\\repo\\n${i}.ts`, diff: false }))
      steps.push(S('setDirty', `$${steps.length - 1}.paneKey`, true))
    }
    steps.push(S('showForAgent', 'pty-1', { path: 'C:\\repo\\z.ts', diff: false }))
    const x = await run(steps)
    expect(x.r.at(-1)).toBe('limit')
  })

  it('opens a dev preview beside its pane once per url, keeping focus', async () => {
    const x = await run([S('open', 'shell', 'C:/app'), S('autoOpenDevPreview', '$0', 'http://localhost:5173/', 'C:/app'), S('autoOpenDevPreview', '$0', 'http://localhost:5173/', 'C:/app'), S('autoOpenDevPreview', 'gone', 'http://x/')], WIDE)
    expect(x.r[2]).toBeNull()
    expect(x.s.activeKey).toBe(x.key(0))
    expect(leaves(x.tabOf(x.key(0)).root)).toEqual([x.key(0), x.key(1)])
  })

  it('restores a layout snapshot and refuses another pane set', async () => {
    const x = await run([
      S('openFile', 'C:\\repo\\a.ts'),
      S('openFile', 'C:\\repo\\b.ts', undefined, { split: { key: '$0', dir: 'row' } }),
      S('setLayout', '$0.tab', { dir: 'col', ratio: 0.4, a: { pane: '$1' }, b: { pane: '$0' } }),
      S('setLayout', '$0.tab', { pane: '$0' }),
      S('restoreLayout', { tabs: [{ key: 'tx', root: { dir: 'row', ratio: 0.5, a: { pane: '$0' }, b: { pane: '$1' } }, focus: '$1' }], projects: { $0: 'C:/x' }, active: '$1' }),
      S('restoreLayout', { tabs: [], projects: {}, active: null }),
    ])
    expect([x.r[2], x.r[3], x.r[4], x.r[5]]).toEqual([true, false, true, false])
    expect(x.s.tabs[0]!.key).toBe('tx')
    expect(x.s.activeKey).toBe(x.key(1))
  })

  it('reopens an interrupted workspace with the commands to retype', async () => {
    const snap = {
      at: '',
      panes: [
        { key: 'a', preset: 'claude', cwd: 'C:/w', resume: ID },
        { key: 'b', preset: 'shell', cwd: 'C:/w/sub', home: 'C:/w' },
        { key: 'c', preset: 'shell', kind: 'browser', url: 'http://x/', cwd: 'C:/w', job: '#3' },
      ],
      tabs: [{ key: 'T', root: { dir: 'row', ratio: 0.5, a: { pane: 'a' }, b: { dir: 'col', ratio: 0.5, a: { pane: 'b' }, b: { pane: 'c' } } }, focus: 'b', name: 'Main' }],
    }
    const x = await run([S('reopenInterrupted', snap, { b: 'npm run dev' }, ['C:/w/sub']), S('dismissLast')])
    expect(x.s.panes.map((p) => [p.preset, p.cwd, p.prefill])).toEqual([
      ['claude', 'C:/w', undefined],
      ['shell', 'C:/w', 'npm run dev'],
      ['shell', 'C:/w', undefined],
    ])
    expect(x.s.tabs[0]!.name).toBe('Main')
  })

  it('restores the last workspace parking tabs of projects not picked', async () => {
    const last = {
      at: '',
      panes: [
        { key: 'a', preset: 'claude', cwd: 'C:/a' },
        { key: 'b', preset: 'shell', cwd: 'C:/b' },
      ],
      tabs: [
        { key: 'T1', root: { pane: 'a' }, focus: 'a' },
        { key: 'T2', root: { pane: 'b' }, focus: 'b', zoom: 'b' },
      ],
    }
    const x = await run([S('restoreLast', ['C:/a'])], { last })
    expect(x.s.panes.map((p) => p.state)).toEqual(['starting', 'parked'])
    expect(x.s.last).toBeNull()
  })
})
