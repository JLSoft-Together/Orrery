import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { nextTick } from 'vue'
import en from '../../../i18n/en'
import vi from '../../../i18n/vi'
import { boxes, foldedKeys, groupBoxes, groupOf, groupsOf, hasGroups, leaves } from '../lib/splitLayout'
import { captureLayout } from '../lib/layouts'
import { buildRail, railItems } from '../../rail/lib/railModel'
import { PANE_LIVE_MAX, type PaneOpenResult, type PtyPreset, type TerminalSession } from '@ccm/shared'
import { openedLinkId, usePeersStore } from '../../../core/stores/peers'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { agentNow, paneProjectOf, presetOf, primaryPaneKey, reopenAs, sessionLinkPatch, tabProject, useWorkspaceStore, workCwd } from './workspace'

function keysOf(o: unknown, prefix = ''): string[] {
  if (!o || typeof o !== 'object') return [prefix]
  return Object.entries(o as Record<string, unknown>).flatMap(([k, v]) => keysOf(v, prefix ? `${prefix}.${k}` : k))
}

describe('i18n', () => {
  it('en and vi have the same keys', () => {
    expect(keysOf(vi).sort()).toEqual(keysOf(en).sort())
  })
})

describe('workspace viewer panes', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('reuses a tab for the same url / file and jumps to the new line', () => {
    const ws = useWorkspaceStore()
    const a = ws.openBrowser('http://localhost:5173/')
    const b = ws.openBrowser('http://localhost:5173/')
    expect(b.key).toBe(a.key)
    const f = ws.openFile('C:\\repo\\src\\a.ts', 3)
    const g = ws.openFile('c:/repo/src/a.ts', 9)
    expect(g.key).toBe(f.key)
    expect(ws.panes.find((p) => p.key === f.key)?.line).toBe(9)
    expect(ws.tabs).toHaveLength(2)
    expect(ws.activeKey).toBe(f.key)
  })

  it('names a split tab after its first terminal, whichever pane has focus', () => {
    const ws = useWorkspaceStore()
    const browser = ws.openBrowser('http://localhost:5173/')
    const term = ws.split(browser.key, 'row', { kind: 'term', preset: 'claude' })!
    const file = ws.split(term.key, 'col', { kind: 'file', path: 'C:\repo\a.ts' })!
    const tab = ws.tabOf(term.key)!
    const paneOf = (k: string) => ws.panes.find((p) => p.key === k)
    for (const k of [browser.key, term.key, file.key]) {
      ws.activate(k)
      expect(primaryPaneKey(tab.root, paneOf)).toBe(term.key)
    }
    const only = ws.openFile('C:\repo\b.ts')
    const shown = ws.split(only.key, 'row', { kind: 'browser', url: '' })!
    ws.activate(shown.key)
    expect(primaryPaneKey(ws.tabOf(only.key)!.root, paneOf)).toBe(only.key)
  })

  it('follows the shell folder without persisting it', async () => {
    const ws = useWorkspaceStore()
    const term = ws.open('shell', 'C:\repo')
    ws.update(term.key, { sessionId: 's1', liveCwd: 'C:\repo\web' })
    expect(workCwd(ws.panes[0]!)).toBe('C:\repo\web')
    expect(ws.split(term.key, 'row')!.cwd).toBe('C:\repo\web')
    await nextTick()
    ws.persistNow()
    const saved = JSON.parse(sessionStorage.getItem('ccm.workspace.panes')!)
    expect(saved.panes[0].cwd).toBe('C:\repo')
    expect(saved.panes[0].liveCwd).toBeUndefined()
  })

  it('splits a viewer next to a pane and keeps one Changes pane per repo', () => {
    const ws = useWorkspaceStore()
    const term = ws.open('shell', 'C:\\repo')
    const browser = ws.split(term.key, 'row', { kind: 'browser', url: '' })!
    expect(leaves(ws.tabOf(term.key)!.root)).toEqual([term.key, browser.key])
    const c1 = ws.openChanges('C:\\repo')
    ws.update(c1.key, { root: 'C:\\repo' })
    expect(ws.openChanges('c:\\repo').key).toBe(c1.key)
  })

  it('persists viewer panes and restores them from the last workspace', async () => {
    const ws = useWorkspaceStore()
    ws.openBrowser('C:\\repo\\index.html', { cwd: 'C:\\repo' })
    ws.openFile('C:\\repo\\a.ts', 4)
    ws.openChanges('C:\\repo')
    await nextTick()
    ws.persistNow()
    const saved = JSON.parse(sessionStorage.getItem('ccm.workspace.panes')!)
    expect(saved.panes.map((p: { kind: string }) => p.kind)).toEqual(['browser', 'file', 'changes'])

    sessionStorage.clear()
    setActivePinia(createPinia())
    const next = useWorkspaceStore()
    expect(next.last?.panes).toHaveLength(3)
    next.restoreLast()
    expect(next.panes.map((p) => [p.kind, p.url ?? p.path ?? p.cwd, p.line])).toEqual([
      ['browser', 'C:\\repo\\index.html', undefined],
      ['file', 'C:\\repo\\a.ts', 4],
      ['changes', 'C:\\repo', undefined],
    ])
  })

  it('drops stored viewer panes with unusable fields', () => {
    localStorage.setItem(
      'ccm.workspace.last',
      JSON.stringify({
        at: '',
        panes: [
          { key: 'a', preset: 'shell', kind: 'browser', url: 'javascript:alert(1)' },
          { key: 'b', preset: 'shell', kind: 'file', path: 'relative/x.ts' },
          { key: 'c', preset: 'shell', kind: 'file', path: '/abs/x.ts', line: 2 },
        ],
        tabs: [{ key: 't', root: { pane: 'c' }, focus: 'c' }],
      }),
    )
    const ws = useWorkspaceStore()
    expect(ws.last?.panes.map((p) => p.key)).toEqual(['c'])
  })

  it('sends to the agent pane in the same tab, else the most recently focused one', () => {
    const ws = useWorkspaceStore()
    const claude = ws.open('claude', 'C:\\repo')
    ws.update(claude.key, { state: 'running' })
    const browser = ws.split(claude.key, 'row', { kind: 'browser', url: '' })!
    expect(ws.resolveAgentPane(browser.key)).toEqual({ pane: expect.objectContaining({ key: claude.key }) })

    const lone = ws.openBrowser('http://localhost:3000/')
    expect('pane' in ws.resolveAgentPane(lone.key)).toBe(true)

    ws.insertInto(claude.key, 'hello')
    expect(ws.insertRequest).toMatchObject({ paneKey: claude.key, text: 'hello' })
    expect(ws.activeKey).toBe(claude.key)
  })

  it('treats a shell running claude / codex as that agent until it ends', () => {
    const ws = useWorkspaceStore()
    const shell = ws.open('shell', 'C:\\repo')
    ws.update(shell.key, { state: 'running' })
    const browser = ws.split(shell.key, 'row', { kind: 'browser', url: '' })!
    expect(presetOf(shell)).toBe('shell')
    expect(ws.resolveAgentPane(browser.key)).toEqual({ choices: [] })

    ws.update(shell.key, { agent: 'codex' })
    expect(presetOf(shell)).toBe('codex')
    expect(ws.resolveAgentPane(browser.key)).toEqual({ pane: expect.objectContaining({ key: shell.key }) })

    ws.update(shell.key, { agent: undefined })
    expect(presetOf(shell)).toBe('shell')
    expect(presetOf({ preset: 'claude', agent: 'shell' })).toBe('shell')
    expect(presetOf({ preset: 'claude', agent: 'codex' })).toBe('codex')
  })

  it('agentNow: follows the linked session, and an agent pane falls back to its shell once it ends', () => {
    const live = { status: 'idle' as const, provider: 'claude' as const }
    const stale = { status: 'stale' as const, provider: 'claude' as const }
    // Shell pane: the typed agent while it lives, nothing after.
    expect(agentNow({ preset: 'shell', terminalId: 't1' }, live)).toBe('claude')
    expect(agentNow({ preset: 'shell', terminalId: 't1' }, { status: 'working', provider: 'codex' })).toBe('codex')
    expect(agentNow({ preset: 'shell', terminalId: 't1' }, { status: 'idle', provider: 'deepseek' })).toBe('deepseek')
    expect(agentNow({ preset: 'deepseek', terminalId: 't1' }, { status: 'idle', provider: 'deepseek' })).toBeUndefined()
    expect(agentNow({ preset: 'shell', terminalId: 't1', agent: 'claude' }, stale)).toBeUndefined()
    expect(agentNow({ preset: 'shell' }, undefined)).toBeUndefined()
    // Agent pane: its own agent needs no override; not linked yet is still the agent.
    expect(agentNow({ preset: 'claude', terminalId: 't1' }, live)).toBeUndefined()
    expect(agentNow({ preset: 'claude' }, undefined)).toBeUndefined()
    // Ctrl+C ×2 / /exit: the session goes stale, then is dropped with the link; the pane stays a shell.
    expect(agentNow({ preset: 'claude', terminalId: 't1' }, stale)).toBe('shell')
    expect(agentNow({ preset: 'claude', agent: 'shell' }, undefined)).toBe('shell')
    // Another agent typed in that shell shows as itself, the preset again as no override.
    expect(agentNow({ preset: 'claude', terminalId: 't2', agent: 'shell' }, { status: 'idle', provider: 'codex' })).toBe('codex')
    expect(agentNow({ preset: 'claude', terminalId: 't3', agent: 'shell' }, live)).toBeUndefined()
  })
})

describe('file viewers', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('every file gets its own viewer; reopening one jumps to it', () => {
    const ws = useWorkspaceStore()
    const a = ws.openFile('C:\repo\a.ts')
    const b = ws.openFile('C:\repo\b.ts')
    const c = ws.openFile('C:\repo\c.ts')
    expect(new Set([a.key, b.key, c.key]).size).toBe(3)
    expect(ws.panes.filter((p) => p.kind === 'file').map((p) => p.path)).toEqual(['C:\repo\a.ts', 'C:\repo\b.ts', 'C:\repo\c.ts'])
    expect(ws.openFile('C:\repo\a.ts', 3).key).toBe(a.key)
    expect(a.line).toBe(3)
    expect(ws.activeKey).toBe(a.key)
  })
})

describe('log panes', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('opens one Log pane per repo and selects a commit', () => {
    const ws = useWorkspaceStore()
    const a = ws.openLog('/repo', { select: 'abcd1234' })
    expect(a.kind).toBe('log')
    expect(a.select).toBe('abcd1234')
    const b = ws.openLog('/repo')
    expect(b.key).toBe(a.key)
    ws.update(a.key, { root: '/repo' })
    expect(ws.openLog('/repo', { select: 'ffff' }).select).toBe('ffff')
    expect(ws.panes.filter((p) => p.kind === 'log')).toHaveLength(1)
  })

  it('persists and restores a Log pane', async () => {
    const ws = useWorkspaceStore()
    ws.openLog('/repo')
    await nextTick()
    ws.persistNow()
    sessionStorage.clear()
    setActivePinia(createPinia())
    const next = useWorkspaceStore()
    next.restoreLast()
    expect(next.panes.map((p) => [p.kind, p.cwd])).toEqual([['log', '/repo']])
  })
})

describe('tab project', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('is the folder a tab was opened for and never follows a cd', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/app')
    ws.update(a.key, { liveCwd: 'C:/work/other' })
    const b = ws.split(a.key, 'row')!
    expect(ws.tabOf(b.key)!.project).toBe('C:/work/app')
    expect(ws.tabs).toHaveLength(1)
  })

  it('new viewer and script tabs take their folder; layouts take the layout project', () => {
    const ws = useWorkspaceStore()
    const s = ws.runScript('C:/work/api', 'npm test')
    expect(ws.tabOf(s.key)!.project).toBe('C:/work/api')
    ws.openLayout({ project: 'C:/work/web', panes: { x: { kind: 'term', preset: 'shell', cwd: 'C:/work/web/src' } }, tabs: [{ root: { pane: 'x' } }] })
    expect(ws.tabs.at(-1)!.project).toBe('C:/work/web')
  })

  it('a type-only script pane keeps the command for typing without Enter', () => {
    const ws = useWorkspaceStore()
    const typed = ws.runScript(undefined, 'claude update', { typeOnly: true })
    expect(typed.pendingCommand).toBe('claude update')
    expect(typed.pendingTypeOnly).toBe(true)
    expect(ws.runScript(undefined, 'npm test').pendingTypeOnly).toBeUndefined()
  })

  it('falls back to the primary pane folder for tabs saved before v38', () => {
    const ws = useWorkspaceStore()
    const p = ws.open('shell', 'D:/notes')
    const tab = { ...ws.tabOf(p.key)!, project: undefined }
    expect(tabProject(tab, (k) => ws.panes.find((x) => x.key === k))).toBe('D:/notes')
  })

  it('cycles only inside the given scope', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/a', undefined, { tab: true })
    ws.open('claude', 'C:/b', undefined, { tab: true })
    const c = ws.open('claude', 'C:/a', undefined, { tab: true })
    const scope = [ws.tabOf(a.key)!.key, ws.tabOf(c.key)!.key]
    ws.cycleTab(1, scope)
    expect(ws.activeKey).toBe(a.key)
  })

  it('enters the scope at its first tab going forward and its last going back', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/a', undefined, { tab: true })
    const c = ws.open('claude', 'C:/a', undefined, { tab: true })
    const b = ws.open('claude', 'C:/b', undefined, { tab: true })
    const scope = [ws.tabOf(a.key)!.key, ws.tabOf(c.key)!.key]
    ws.cycleTab(-1, scope)
    expect(ws.activeKey).toBe(c.key)
    ws.activate(b.key)
    ws.cycleTab(1, scope)
    expect(ws.activeKey).toBe(a.key)
  })

})

describe('pane drag', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('moves a pane into another tab and drops the tab it left empty', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/app')
    const b = ws.open('claude', 'C:/app')
    ws.movePane(b.key, a.key, 'right')
    expect(ws.tabs).toHaveLength(1)
    expect(leaves(ws.tabs[0]!.root)).toEqual([a.key, b.key])
    expect(ws.activeKey).toBe(b.key)
  })

  it('merges a whole tab and keeps the target project', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/app')
    const b = ws.open('claude', 'C:/other')
    const c = ws.split(b.key, 'col')!
    ws.mergeTab(ws.tabOf(b.key)!.key, a.key, 'left')
    expect(ws.tabs).toHaveLength(1)
    expect(leaves(ws.tabs[0]!.root)).toEqual([b.key, c.key, a.key])
    expect(ws.tabs[0]!.project).toBe('C:/app')
    expect(ws.activeKey).toBe(c.key)
  })

  it('swaps panes of one tab only', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/app')
    const b = ws.split(a.key, 'row')!
    const other = ws.open('shell', 'C:/app', undefined, { tab: true })
    ws.swapPanes(a.key, b.key)
    expect(leaves(ws.tabOf(a.key)!.root)).toEqual([b.key, a.key])
    ws.swapPanes(a.key, other.key)
    expect(ws.tabs).toHaveLength(2)
  })

  it('detaches a pane into a tab of its own after its old tab', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/app')
    const b = ws.split(a.key, 'row')!
    ws.open('shell', 'C:/x')
    ws.detachPane(b.key)
    expect(ws.tabs).toHaveLength(3)
    expect(ws.tabs[1]!.root).toEqual({ pane: b.key })
    expect(ws.tabs[1]!.project).toBe('C:/app')
    ws.detachPane(b.key)
    expect(ws.tabs).toHaveLength(3)
  })
})

describe('new terminals join their project tab', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('splits the project tab beside the focused pane, also from a sub-folder', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 1600, h: 900 }
    const a = ws.open('claude', 'C:/work/app')
    const b = ws.open('claude', 'C:/work/app/')
    const c = ws.open('shell', 'C:/work/app/src')
    expect(ws.tabs).toHaveLength(1)
    expect(leaves(ws.tabs[0]!.root)).toEqual([a.key, b.key, c.key])
    // a | b on a wide canvas, then b (800 × 900) halves downward: the layout of two columns, right one stacked.
    expect(ws.tabs[0]!.root).toMatchObject({ dir: 'row', b: { dir: 'col' } })
    expect(ws.activeKey).toBe(c.key)
  })

  it('three terminals of one project: one column on the left, two stacked on the right', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 1600, h: 900 }
    const [a, b, c] = [1, 2, 3].map(() => ws.open('claude', 'C:/work/app'))
    expect(ws.tabs).toHaveLength(1)
    expect(ws.tabs[0]!.root).toEqual({ dir: 'row', ratio: 0.5, a: { pane: a!.key }, b: { dir: 'col', ratio: 0.5, a: { pane: b!.key }, b: { pane: c!.key } } })
  })

  it('four terminals of one project fill a 2 × 2 grid', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 1600, h: 900 }
    const keys = [1, 2, 3, 4].map(() => ws.open('shell', 'C:/work/app').key)
    const [a, b, c, d] = keys
    expect(ws.tabs).toHaveLength(1)
    expect(ws.tabs[0]!.root).toEqual({
      dir: 'row',
      ratio: 0.5,
      a: { dir: 'col', ratio: 0.5, a: { pane: a }, b: { pane: d } },
      b: { dir: 'col', ratio: 0.5, a: { pane: b }, b: { pane: c } },
    })
    expect(ws.activeKey).toBe(d)
    const all = boxes(ws.tabs[0]!.root)
    for (const k of keys) expect(all.get(k)).toMatchObject({ w: 0.5, h: 0.5 })
  })

  it('keeps adding to the group until panes would get too small, then starts a tab', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 600, h: 400 }
    // 600 × 400 halves once each way (300 × 200 ≥ 220 × 140): a 2 × 2 grid is full, the 5th starts a tab.
    for (let i = 0; i < 5; i++) ws.open('shell', 'C:/work/app')
    expect(ws.tabs.map((t) => leaves(t.root).length)).toEqual([4, 1])
    ws.open('shell', 'C:/work/app')
    expect(ws.tabs.map((t) => leaves(t.root).length)).toEqual([4, 2])
  })

  it('opens another project in its own tab and goes back to the right tab later', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/app')
    const o = ws.open('claude', 'C:/work/app-wt/feat')
    expect(ws.tabs).toHaveLength(2)
    const b = ws.open('claude', 'C:/work/app')
    expect(ws.tabOf(b.key)).toBe(ws.tabOf(a.key))
    expect(ws.tabOf(o.key)!.root).toEqual({ pane: o.key })
    expect(ws.activeKey).toBe(b.key)
  })

  it('takes a tab of its own when no pane has room or one is asked for', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 400, h: 250 }
    ws.open('claude', 'C:/work/app')
    ws.open('claude', 'C:/work/app')
    expect(ws.tabs).toHaveLength(2)
    ws.canvasSize = { w: 1600, h: 900 }
    ws.open('shell', 'C:/work/app', undefined, { tab: true })
    expect(ws.tabs).toHaveLength(3)
  })
})

describe('panes opened by an agent', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const keyOf = (r: PaneOpenResult): string => (r.ok ? r.paneKey : '')

  function caller(ws: ReturnType<typeof useWorkspaceStore>, cwd = 'C:/work/app') {
    const a = ws.open('claude', cwd)
    ws.update(a.key, { sessionId: 'host-a', state: 'running' })
    return a
  }

  it('resumes a session: reuses its open pane, refuses one live elsewhere, else opens a resumed pane', () => {
    const ws = useWorkspaceStore()
    const id = '0d6f6a52-1b2c-4d3e-8f90-123456789abc'
    const other = ws.open('shell', 'C:/work/other')
    const res = ws.openFromAgent({ id: 't1', preset: 'claude', cwd: 'C:/work/app', resume: id })
    const pane = ws.panes.find((p) => p.key === keyOf(res))!
    expect(pane).toMatchObject({ preset: 'claude', resume: id, agentSessionId: id, openTicket: 't1' })
    expect(ws.activeKey).toBe(pane.key)
    ws.activate(other.key)
    const again = ws.openFromAgent({ id: 't2', preset: 'claude', cwd: 'C:/work/app', resume: id })
    expect(keyOf(again)).toBe(pane.key)
    expect(ws.activeKey).toBe(pane.key)
    expect(ws.panes).toHaveLength(2)
    const live = '1d6f6a52-1b2c-4d3e-8f90-123456789abc'
    expect(ws.openFromAgent({ id: 't3', preset: 'codex', cwd: 'C:/work/app', resume: live }, { liveElsewhere: (s) => s === live })).toEqual({ ok: false, error: 'live' })
    expect(ws.openFromAgent({ id: 't4', preset: 'shell', cwd: 'C:/work/app', resume: id })).toEqual({ ok: false, error: 'resume' })
    expect(ws.openFromAgent({ id: 't5', preset: 'claude', cwd: 'C:/work/app', resume: '--dangerously-skip-permissions' })).toEqual({ ok: false, error: 'resume' })
    expect(ws.panes).toHaveLength(2)
  })

  it('splits beside the calling pane without taking focus', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 1600, h: 900 }
    const a = caller(ws)
    const other = ws.open('shell', 'C:/work/other')
    const res = ws.openFromAgent({ id: 'ticket-1', from: 'host-a', preset: 'claude', cwd: 'C:/work/app', prompt: 'fix the build' })
    expect(res.ok).toBe(true)
    const key = keyOf(res)
    expect(leaves(ws.tabOf(a.key)!.root)).toEqual([a.key, key])
    expect(ws.tabOf(a.key)!.focus).toBe(a.key)
    expect(ws.activeKey).toBe(other.key)
    expect(ws.panes.find((p) => p.key === key)).toMatchObject({ preset: 'claude', cwd: 'C:/work/app', state: 'starting', openTicket: 'ticket-1', prefill: 'fix the build' })

    ws.activate(a.key)
    const next = keyOf(ws.openFromAgent({ id: 'ticket-2', from: 'host-a', preset: 'codex', cwd: 'C:/work/app' }))
    expect(ws.tabOf(next)).toBe(ws.tabOf(a.key))
    expect(ws.activeKey).toBe(a.key)
    expect(ws.tabOf(a.key)!.focus).toBe(a.key)
  })

  it('submits the prompt only when a calling pane asks for it', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 1600, h: 900 }
    caller(ws)
    const paneOf = (key: string) => ws.panes.find((p) => p.key === key)!
    const sent = keyOf(ws.openFromAgent({ id: 's1', from: 'host-a', preset: 'codex', cwd: 'C:/work/app', prompt: 'go on', submit: true }))
    expect(paneOf(sent)).toMatchObject({ prefill: 'go on', prefillSubmit: true })
    const typed = keyOf(ws.openFromAgent({ id: 's2', from: 'host-a', preset: 'codex', cwd: 'C:/work/app', prompt: 'go on' }))
    expect(paneOf(typed).prefillSubmit).toBeUndefined()
    const link = keyOf(ws.openFromAgent({ id: 's3', preset: 'codex', cwd: 'C:/work/app', prompt: 'go on', submit: true }))
    expect(paneOf(link).prefillSubmit).toBeUndefined()
  })

  it('opens a background tab of the caller project when there is no room', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 400, h: 250 }
    const a = caller(ws)
    const key = keyOf(ws.openFromAgent({ id: 't', from: 'host-a', preset: 'claude', cwd: 'C:/work/app/sub' }))
    expect(ws.tabs).toHaveLength(2)
    expect(ws.tabOf(key)!.root).toEqual({ pane: key })
    expect(ws.tabOf(key)!.project).toBe('C:/work/app')
    expect(ws.activeKey).toBe(a.key)

    ws.canvasSize = { w: 0, h: 0 }
    const hidden = keyOf(ws.openFromAgent({ id: 't2', from: 'host-a', preset: 'shell', cwd: 'C:/work/app' }))
    expect(ws.tabs).toHaveLength(3)
    expect(ws.tabOf(hidden)!.root).toEqual({ pane: hidden })
    expect(ws.activeKey).toBe(a.key)
  })

  it('without a calling pane joins the project tab and becomes active', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 1600, h: 900 }
    const a = caller(ws)
    ws.open('shell', 'C:/work/other')
    const key = keyOf(ws.openFromAgent({ id: 't', preset: 'codex', cwd: 'C:/work/app' }))
    expect(ws.tabOf(key)).toBe(ws.tabOf(a.key))
    expect(ws.activeKey).toBe(key)
    const gone = keyOf(ws.openFromAgent({ id: 't2', from: 'host-gone', preset: 'claude', cwd: 'D:/elsewhere' }))
    expect(ws.tabOf(gone)!.root).toEqual({ pane: gone })
    expect(ws.tabOf(gone)!.project).toBe('D:/elsewhere')
    expect(ws.activeKey).toBe(gone)
  })

  it('never prefills a shell and cleans the prompt', () => {
    const ws = useWorkspaceStore()
    const shell = keyOf(ws.openFromAgent({ id: 't', preset: 'shell', cwd: 'C:/work/app', prompt: 'rm -rf /' }))
    expect(ws.panes.find((p) => p.key === shell)).toMatchObject({ preset: 'shell', openTicket: 't' })
    expect(ws.panes.find((p) => p.key === shell)!.prefill).toBeUndefined()
    const blank = keyOf(ws.openFromAgent({ id: 't2', preset: 'claude', cwd: 'C:/work/app', prompt: ' \u0007 ' }))
    expect(ws.panes.find((p) => p.key === blank)!.prefill).toBeUndefined()
    const dirty = keyOf(ws.openFromAgent({ id: 't3', preset: 'claude', cwd: 'C:/work/app', prompt: 'a\u001b[2Jb\r\nc' }))
    expect(ws.panes.find((p) => p.key === dirty)!.prefill).toBe('a[2Jb\nc')
  })

  it('refuses an unknown preset or an empty folder', () => {
    const ws = useWorkspaceStore()
    expect(ws.openFromAgent({ id: 't', preset: 'bash' as PtyPreset, cwd: 'C:/work/app' })).toEqual({ ok: false, error: 'preset' })
    expect(ws.openFromAgent({ id: 't', preset: 'claude', cwd: '  ' })).toEqual({ ok: false, error: 'cwd' })
    expect(ws.openFromAgent({ id: 't', preset: 'claude', cwd: 42 as unknown as string })).toEqual({ ok: false, error: 'cwd' })
    expect(ws.panes).toHaveLength(0)
    expect(ws.tabs).toHaveLength(0)
  })

  it('keeps the ticket and the prompt out of storage', async () => {
    const ws = useWorkspaceStore()
    caller(ws)
    const key = keyOf(ws.openFromAgent({ id: 'secret-ticket', from: 'host-a', preset: 'claude', cwd: 'C:/work/app', prompt: 'secret prompt' }))
    ws.update(key, { sessionId: 'host-b', state: 'running' })
    await nextTick()
    ws.persistNow()
    const session = sessionStorage.getItem('ccm.workspace.panes')!
    const last = localStorage.getItem('ccm.workspace.last')!
    expect(JSON.parse(session).panes.map((p: { key: string }) => p.key)).toContain(key)
    for (const raw of [session, last]) {
      expect(raw).not.toContain('secret-ticket')
      expect(raw).not.toContain('secret prompt')
      expect(raw).not.toContain('openTicket')
      expect(raw).not.toContain('prefill')
    }

    setActivePinia(createPinia())
    const next = useWorkspaceStore()
    const restored = next.panes.find((p) => p.key === key)!
    expect(restored.sessionId).toBe('host-b')
    expect(restored.openTicket).toBeUndefined()
    expect(restored.prefill).toBeUndefined()
  })
})

describe('pane zoom', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  function pair(ws: ReturnType<typeof useWorkspaceStore>) {
    const a = ws.open('shell', 'C:/app')
    const b = ws.split(a.key, 'row')!
    return { a, b, tab: ws.tabOf(a.key)! }
  }

  it('zooms only a pane of a split tab and toggles back', () => {
    const ws = useWorkspaceStore()
    const lone = ws.open('shell', 'C:/lone', undefined, { tab: true })
    expect(ws.toggleZoom(lone.key)).toBe(false)
    expect(ws.tabOf(lone.key)!.zoom).toBeUndefined()
    const { a, tab } = pair(ws)
    expect(ws.toggleZoom(a.key)).toBe(true)
    expect(tab.zoom).toBe(a.key)
    expect(tab.focus).toBe(a.key)
    expect(ws.activeKey).toBe(a.key)
    expect(ws.toggleZoom(a.key)).toBe(false)
    expect(tab.zoom).toBeUndefined()
    ws.toggleZoom(a.key)
    ws.clearZoom(tab.key)
    expect(tab.zoom).toBeUndefined()
  })

  it('unzooms when another pane of that tab takes focus, not for other tabs', () => {
    const ws = useWorkspaceStore()
    const { a, b, tab } = pair(ws)
    const other = ws.open('shell', 'C:/other', undefined, { tab: true })
    ws.toggleZoom(a.key)
    ws.activate(a.key)
    expect(tab.zoom).toBe(a.key)
    ws.activate(other.key)
    expect(tab.zoom).toBe(a.key)
    ws.activateTab(tab.key)
    expect(ws.activeKey).toBe(a.key)
    ws.activate(b.key)
    expect(tab.zoom).toBeUndefined()
  })

  it('unzooms when the layout of the tab changes', () => {
    const ws = useWorkspaceStore()
    const { a, b, tab } = pair(ws)
    const steps: Array<() => void> = [
      () => ws.split(a.key, 'col'),
      () => ws.swapPanes(a.key, b.key),
      () => ws.movePane(b.key, a.key, 'left'),
      () => ws.remove(ws.panes.at(-1)!.key),
    ]
    for (const step of steps) {
      ws.toggleZoom(a.key)
      expect(tab.zoom).toBe(a.key)
      step()
      expect(tab.zoom).toBeUndefined()
    }
    ws.toggleZoom(a.key)
    ws.detachPane(b.key)
    expect(ws.tabOf(a.key)!.zoom).toBeUndefined()
  })

  it('keeps a saved zoom only when it is one of the tab panes', () => {
    const tabs = [
      { key: 't1', root: { dir: 'row', ratio: 0.5, a: { pane: 'p1' }, b: { pane: 'p2' } }, focus: 'p2', zoom: 'p1' },
      { key: 't2', root: { dir: 'row', ratio: 0.5, a: { pane: 'p3' }, b: { pane: 'p4' } }, focus: 'p3', zoom: 'gone' },
    ]
    const panes = ['p1', 'p2', 'p3', 'p4'].map((key) => ({ key, preset: 'shell', kind: 'browser', url: '' }))
    sessionStorage.setItem('ccm.workspace.panes', JSON.stringify({ panes, tabs, active: 'p1' }))
    const ws = useWorkspaceStore()
    expect(ws.tabs[0]!.zoom).toBe('p1')
    expect(ws.tabs[0]!.focus).toBe('p1')
    expect(ws.tabs[1]!.zoom).toBeUndefined()
  })
})

describe('reopen closed panes', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const id = '0d6f6a52-1b2c-4d3e-8f90-123456789abc'
  const never = (): boolean => false

  it('brings a whole tab back where it was, with its layout, name and agent session', () => {
    const ws = useWorkspaceStore()
    const claude = ws.open('claude', 'C:/app')
    ws.update(claude.key, { agentSessionId: id, state: 'running' })
    const shell = ws.split(claude.key, 'col', { kind: 'term', preset: 'shell' })!
    ws.update(shell.key, { liveCwd: 'C:/app/web' })
    const tab = ws.tabOf(claude.key)!
    ws.renameTab(tab.key, 'Build')
    ws.open('shell', 'C:/other', undefined, { tab: true })
    ws.setClosedNamer((p) => `name:${p.preset}`)
    ws.requestClose([claude.key, shell.key], never)
    expect(ws.tabs).toHaveLength(1)
    expect(ws.closedStack).toHaveLength(1)
    expect(ws.closedStack[0]!.tabs[0]!.panes.map((p) => p.name)).toEqual(['name:claude', 'name:shell'])

    const res = ws.reopenClosed()!
    expect(res.from).toEqual([claude.key, shell.key])
    expect(ws.tabs).toHaveLength(2)
    const back = ws.tabs[0]!
    expect(back.name).toBe('Build')
    expect(back.project).toBe('C:/app')
    expect(back.root).toEqual({ dir: 'col', ratio: 0.5, a: { pane: res.keys[0] }, b: { pane: res.keys[1] } })
    expect(ws.panes.find((p) => p.key === res.keys[0])).toMatchObject({ preset: 'claude', cwd: 'C:/app', resume: id, agentSessionId: id, state: 'starting' })
    const fresh = ws.panes.find((p) => p.key === res.keys[1])!
    expect(fresh).toMatchObject({ preset: 'shell', cwd: 'C:/app/web' })
    expect(fresh.resume).toBeUndefined()
    expect(ws.activeKey).toBe(res.keys[1])
    expect(ws.closedStack).toHaveLength(0)
    expect(ws.reopenClosed()).toBeNull()
  })

  it('puts a pane back beside its sibling, on the same side', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('shell', 'C:/app')
    const b = ws.split(a.key, 'row')!
    ws.setRatio(ws.tabOf(a.key)!.key, '', 0.3)
    ws.requestClose([a.key], never)
    expect(ws.closedStack[0]!.loose[0]!.anchor).toMatchObject({ siblingKey: b.key, dir: 'row', side: 'a', ratio: 0.3 })
    const first = ws.reopenClosed()!
    expect(ws.tabs).toHaveLength(1)
    expect(ws.tabs[0]!.root).toEqual({ dir: 'row', ratio: 0.3, a: { pane: first.keys[0] }, b: { pane: b.key } })

    const c = ws.split(b.key, 'col')!
    ws.requestClose([c.key], never)
    const second = ws.reopenClosed()!
    expect(leaves(ws.tabs[0]!.root)).toEqual([first.keys[0], b.key, second.keys[0]])
    expect(ws.tabs[0]!.root).toMatchObject({ b: { dir: 'col', a: { pane: b.key }, b: { pane: second.keys[0] } } })
    expect(ws.activeKey).toBe(second.keys[0])
  })

  it('rebuilds several panes closed together from one tab exactly', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('shell', 'C:/app')
    const b = ws.split(a.key, 'row')!
    const c = ws.split(b.key, 'col')!
    const before = JSON.parse(JSON.stringify(ws.tabs[0]!.root))
    ws.requestClose([b.key, c.key], never)
    expect(ws.tabs[0]!.root).toEqual({ pane: a.key })
    const res = ws.reopenClosed()!
    const map = new Map(res.from.map((k, i) => [k, res.keys[i]!]))
    const remap = (n: { pane?: string; a?: unknown; b?: unknown }): unknown =>
      n.pane ? { pane: map.get(n.pane) ?? n.pane } : { ...n, a: remap(n.a as object), b: remap(n.b as object) }
    expect(ws.tabs[0]!.root).toEqual(remap(before))
  })

  it('opens a tab of its own when the sibling is gone', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('shell', 'C:/app')
    const b = ws.split(a.key, 'row')!
    ws.requestClose([a.key], never)
    ws.remove(b.key)
    const res = ws.reopenClosed()!
    expect(ws.tabs).toHaveLength(1)
    expect(ws.tabs[0]!.root).toEqual({ pane: res.keys[0] })
    expect(ws.tabs[0]!.project).toBe('C:/app')
  })

  it('reopens viewers with their url, file and line', () => {
    const ws = useWorkspaceStore()
    const page = ws.openBrowser('http://localhost:5173/')
    const file = ws.split(page.key, 'row', { kind: 'file', path: 'C:/app/a.ts', line: 7 })!
    ws.requestClose([page.key, file.key], never)
    const res = ws.reopenClosed()!
    expect(res.keys.map((k) => ws.panes.find((p) => p.key === k)).map((p) => [p?.kind, p?.url ?? p?.path, p?.line])).toEqual([
      ['browser', 'http://localhost:5173/', undefined],
      ['file', 'C:/app/a.ts', 7],
    ])
  })

  it('a claude / codex typed in a shell comes back as that agent with --resume, from the shell folder', () => {
    const ws = useWorkspaceStore()
    const sid = '0b3d9a7e-1111-4222-8333-444455556666'
    const sh = ws.open('shell', 'C:/app')
    ws.update(sh.key, { agent: 'claude', agentSessionId: sid, liveCwd: 'C:/app/web' })
    const ended = ws.split(sh.key, 'row', { kind: 'term', preset: 'shell' })!
    ws.update(ended.key, { agentSessionId: sid })
    ws.requestClose([sh.key, ended.key], never)
    const res = ws.reopenClosed()!
    const back = res.keys.map((k) => ws.panes.find((p) => p.key === k)!)
    expect(back.map((p) => [p.preset, p.resume])).toEqual([
      ['claude', sid],
      ['shell', undefined],
    ])
    expect(back[0]!.cwd).toBe('C:/app/web')
  })

  it('reopenAs: typed agent only while it runs, never a deepseek / bad id', () => {
    const sid = '0b3d9a7e-1111-4222-8333-444455556666'
    expect(reopenAs({ preset: 'shell', agent: 'codex', agentSessionId: sid, cwd: '/a' })).toEqual({ preset: 'codex', cwd: '/a', resume: sid })
    expect(reopenAs({ preset: 'shell', agent: undefined, agentSessionId: sid, cwd: '/a' })).toEqual({ preset: 'shell', cwd: '/a' })
    expect(reopenAs({ preset: 'shell', agent: 'deepseek', agentSessionId: sid, cwd: '/a' })).toEqual({ preset: 'shell', cwd: '/a' })
    expect(reopenAs({ preset: 'shell', agent: 'claude', agentSessionId: 'x; rm -rf /', cwd: '/a' })).toEqual({ preset: 'shell', cwd: '/a' })
    expect(reopenAs({ preset: 'claude', agentSessionId: sid, cwd: '/a', liveCwd: '/a/b' })).toEqual({ preset: 'claude', cwd: '/a', resume: sid })
  })

  it('last workspace keeps a typed agent as a resumable agent pane', async () => {
    const ws = useWorkspaceStore()
    const sid = '0b3d9a7e-1111-4222-8333-444455556666'
    const sh = ws.open('shell', 'C:/app')
    ws.update(sh.key, { agent: 'claude', agentSessionId: sid })
    await nextTick()
    ws.persistNow()
    sessionStorage.clear()
    setActivePinia(createPinia())
    const next = useWorkspaceStore()
    next.restoreLast()
    expect(next.panes.map((p) => [p.preset, p.resume, p.cwd])).toEqual([['claude', sid, 'C:/app']])
  })

  it('records user closes only, after a confirm, never on cancel or for dropped panes', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('shell', 'C:/app', undefined, { tab: true })
    const b = ws.open('shell', 'C:/b', undefined, { tab: true })
    const c = ws.open('shell', 'C:/c', undefined, { tab: true })
    ws.remove(a.key)
    ws.requestClose([b.key], never, { record: false })
    expect(ws.closedStack).toHaveLength(0)
    ws.requestClose([c.key], () => true)
    expect(ws.pendingClose).toEqual([c.key])
    ws.cancelClose()
    expect(ws.closedStack).toHaveLength(0)
    ws.requestClose([c.key], () => true)
    ws.confirmClose()
    expect(ws.closedStack).toHaveLength(1)
    expect(ws.panes).toHaveLength(0)
  })

  it('keeps the last ten closes', () => {
    const ws = useWorkspaceStore()
    const keys = Array.from({ length: 12 }, (_, i) => ws.open('shell', `C:/p${i}`, undefined, { tab: true }).key)
    for (const k of keys) ws.requestClose([k], never)
    expect(ws.closedStack).toHaveLength(10)
    expect(ws.closedStack[0]!.tabs[0]!.panes[0]!.cwd).toBe('C:/p2')
    expect(ws.reopenClosed()!.from).toEqual([keys[11]])
  })

  it('does not start a second pane for an agent session that is open again', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/app')
    ws.update(a.key, { agentSessionId: id, state: 'running' })
    ws.requestClose([a.key], never)
    const again = ws.resumeSession('claude', 'C:/app', id)
    ws.update(again.key, { state: 'running' })
    expect(ws.reopenClosed()).toEqual({ keys: [], from: [] })
    expect(ws.panes).toHaveLength(1)
  })
})

describe('opened by another pane', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const keyOf = (r: PaneOpenResult): string => (r.ok ? r.paneKey : '')

  function opened(ws: ReturnType<typeof useWorkspaceStore>) {
    ws.canvasSize = { w: 1600, h: 900 }
    const a = ws.open('claude', 'C:/work/app')
    ws.update(a.key, { sessionId: 'host-a', state: 'running' })
    const b = keyOf(ws.openFromAgent({ id: 't1', from: 'host-a', preset: 'claude', cwd: 'C:/work/app' }))
    ws.update(b, { sessionId: 'host-b', state: 'running' })
    return { a: a.key, b }
  }

  it('remembers the calling pane, never for a deeplink', () => {
    const ws = useWorkspaceStore()
    const { a, b } = opened(ws)
    expect(ws.panes.find((p) => p.key === b)!.openedBy).toBe(a)
    const deeplink = keyOf(ws.openFromAgent({ id: 't2', preset: 'claude', cwd: 'C:/work/app' }))
    expect(ws.panes.find((p) => p.key === deeplink)!.openedBy).toBeUndefined()
    const lost = keyOf(ws.openFromAgent({ id: 't3', from: 'host-gone', preset: 'claude', cwd: 'C:/work/app' }))
    expect(ws.panes.find((p) => p.key === lost)!.openedBy).toBeUndefined()
  })

  it('links the two sessions once both are known and tells the opened pane once', async () => {
    const ws = useWorkspaceStore()
    const peers = usePeersStore()
    const { a, b } = opened(ws)
    await nextTick()
    expect(peers.list).toHaveLength(0)
    ws.update(a, { terminalId: 'ta' })
    await nextTick()
    expect(peers.list).toHaveLength(0)
    ws.update(b, { terminalId: 'tb' })
    await nextTick()
    expect(peers.list).toEqual([expect.objectContaining({ id: openedLinkId('ta', 'tb'), kind: 'opened', a: 'ta', b: 'tb', ab: 1, ba: 0, lastDir: 'ab' })])
    expect(peers.recentOf('tb')).toMatchObject({ dir: 'in', kind: 'opened', others: ['ta'] })
    expect(peers.roleOf('ta').opened).toEqual(['tb'])
    expect(peers.pulses).toHaveLength(1)
    ws.update(a, { focusedAt: 1 })
    ws.update(b, { terminalId: 'tb' })
    await nextTick()
    expect(peers.pulses).toHaveLength(1)
  })

  it('keeps the link quiet after a reload', async () => {
    const ws = useWorkspaceStore()
    const { a, b } = opened(ws)
    await nextTick()
    ws.persistNow()
    expect(JSON.parse(sessionStorage.getItem('ccm.workspace.panes')!).panes.find((p: { key: string }) => p.key === b).openedBy).toBe(a)
    expect(localStorage.getItem('ccm.workspace.last')).not.toContain('openedBy')

    setActivePinia(createPinia())
    const next = useWorkspaceStore()
    const peers = usePeersStore()
    expect(next.panes.find((p) => p.key === b)!.openedBy).toBe(a)
    next.update(a, { terminalId: 'ta' })
    next.update(b, { terminalId: 'tb' })
    await nextTick()
    expect(peers.list.map((l) => l.id)).toEqual([openedLinkId('ta', 'tb')])
    expect(peers.recentOf('tb')).toBeNull()
    expect(peers.pulses).toHaveLength(0)
  })

  it('drops the link with a closed pane and brings it back, quietly, on undo', async () => {
    const ws = useWorkspaceStore()
    const peers = usePeersStore()
    const { a, b } = opened(ws)
    ws.update(a, { terminalId: 'ta' })
    ws.update(b, { terminalId: 'tb' })
    await nextTick()
    const pulses = peers.pulses.length
    ws.requestClose([a], () => false)
    await nextTick()
    expect(peers.list).toHaveLength(0)
    expect(ws.panes.find((p) => p.key === b)!.openedBy).toBe(a)
    const back = ws.reopenClosed()!
    const opener = back.keys[0]!
    expect(ws.panes.find((p) => p.key === b)!.openedBy).toBe(opener)
    ws.update(opener, { terminalId: 'ta2' })
    await nextTick()
    expect(peers.list.map((l) => l.id)).toEqual([openedLinkId('ta2', 'tb')])
    expect(peers.pulses).toHaveLength(pulses)

    ws.requestClose([b], () => false)
    const again = ws.reopenClosed()!
    expect(ws.panes.find((p) => p.key === again.keys[0])!.openedBy).toBe(opener)
  })
})

describe('DeepSeek feature flag off (no desktop bridge)', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('falls back from a remembered deepseek default to claude', () => {
    localStorage.setItem('ccm.workspace.preset', 'deepseek')
    expect(useWorkspaceStore().preset).toBe('claude')
  })

  it('refuses DeepSeek from the owner and from agents', () => {
    const ws = useWorkspaceStore()
    expect(ws.launch('deepseek', 'C:\repo')).toBeNull()
    const claude = ws.launch('claude', 'C:\repo')!
    expect(ws.split(claude.key, 'row', { kind: 'term', preset: 'deepseek' })).toBeNull()
    expect(ws.openFromAgent({ id: 't', preset: 'deepseek', cwd: 'C:\repo' })).toEqual({ ok: false, error: 'preset' })
    expect(ws.panes).toHaveLength(1)
  })
})

describe('openSession', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/
  const id = '2d6f6a52-1b2c-4d3e-8f90-123456789abc'
  const paneOf = (ws: ReturnType<typeof useWorkspaceStore>, r: PaneOpenResult) => ws.panes.find((p) => r.ok && p.key === r.paneKey)!
  const terminal = (over: Partial<TerminalSession>): TerminalSession => ({ id: 't1', title: 'x', status: 'idle', startedAt: new Date().toISOString(), ...over }) as TerminalSession

  it('mints a session id for a new claude pane only', () => {
    const ws = useWorkspaceStore()
    for (const source of ['menu', 'palette', 'telegram', 'url', 'restore'] as const) {
      const pane = paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app' }, { source }))
      expect(pane.agentSessionId).toMatch(UUID)
      expect(pane.mintedSession).toBe(pane.agentSessionId)
    }
    expect(new Set(ws.panes.map((p) => p.mintedSession)).size).toBe(5)
    expect(paneOf(ws, ws.openSession({ preset: 'codex', cwd: 'C:/work/app' }, { source: 'menu' })).mintedSession).toBeUndefined()
    expect(paneOf(ws, ws.openSession({ preset: 'shell', cwd: 'C:/work/app' }, { source: 'menu' })).agentSessionId).toBeUndefined()
    const resumed = paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app', resume: id }, { source: 'menu' }))
    expect(resumed).toMatchObject({ resume: id, agentSessionId: id })
    expect(resumed.mintedSession).toBeUndefined()
    const ticketed = paneOf(ws, ws.openSession({ id: 'ticket', preset: 'claude', cwd: 'C:/work/app' }, { source: 'url' }))
    expect(ticketed.agentSessionId).toBeUndefined()
    expect(ticketed.mintedSession).toBeUndefined()
    expect(ws.split(resumed.key, 'row', { kind: 'term', preset: 'claude' })!.mintedSession).toMatch(UUID)
  })

  it('submits the prompt only for telegram', () => {
    const ws = useWorkspaceStore()
    expect(paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app', prompt: 'fix it' }, { source: 'telegram' }))).toMatchObject({ prefill: 'fix it', prefillSubmit: true })
    for (const source of ['mcp', 'url', 'menu'] as const) {
      const pane = paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app', prompt: 'fix it' }, { source }))
      expect(pane.prefill).toBe('fix it')
      expect(pane.prefillSubmit).toBeUndefined()
    }
    expect(paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app' }, { source: 'telegram' })).prefillSubmit).toBeUndefined()
  })

  it('refuses mcp / url / telegram at the live pane limit, never the menu', () => {
    const ws = useWorkspaceStore()
    for (let i = 0; i < PANE_LIVE_MAX; i++) ws.openSession({ preset: 'shell', cwd: 'C:/work/app' }, { source: 'menu' })
    for (const source of ['mcp', 'url', 'telegram'] as const) expect(ws.openSession({ preset: 'claude', cwd: 'C:/work/app' }, { source })).toEqual({ ok: false, error: 'limit' })
    expect(ws.openSession({ preset: 'claude', cwd: 'C:/work/app' }, { source: 'menu' }).ok).toBe(true)
    ws.update(ws.panes[0]!.key, { state: 'exited' })
    ws.update(ws.panes[1]!.key, { state: 'exited' })
    expect(ws.openSession({ preset: 'claude', cwd: 'C:/work/app' }, { source: 'url' }).ok).toBe(true)
  })

  it('external sources must name a folder', () => {
    const ws = useWorkspaceStore()
    for (const source of ['mcp', 'url', 'telegram'] as const) expect(ws.openSession({ preset: 'claude' }, { source })).toEqual({ ok: false, error: 'cwd' })
    expect(ws.openSession({ preset: 'shell' }, { source: 'menu' }).ok).toBe(true)
  })

  it('docks beside the calling pane only for mcp', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 1600, h: 900 }
    const a = ws.open('claude', 'C:/work/app')
    ws.update(a.key, { sessionId: 'host-a', state: 'running' })
    const other = ws.open('shell', 'C:/work/other')
    const mcp = ws.openSession({ preset: 'claude', cwd: 'C:/work/app', from: 'host-a' }, { source: 'mcp' })
    expect(paneOf(ws, mcp).openedBy).toBe(a.key)
    expect(leaves(ws.tabOf(a.key)!.root)).toContain(paneOf(ws, mcp).key)
    expect(ws.activeKey).toBe(other.key)
    const tg = ws.openSession({ preset: 'claude', cwd: 'C:/work/app', from: 'host-a' }, { source: 'telegram' })
    expect(paneOf(ws, tg).openedBy).toBeUndefined()
    expect(ws.activeKey).toBe(paneOf(ws, tg).key)
  })

  it('focuses the pane already running a session, refuses one live elsewhere', () => {
    const ws = useWorkspaceStore()
    const running = paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app', resume: id }, { source: 'menu' }))
    ws.open('shell', 'C:/work/other')
    expect(ws.openSession({ preset: 'claude', cwd: 'C:/work/app', resume: id }, { source: 'telegram' })).toEqual({ ok: true, paneKey: running.key })
    expect(ws.activeKey).toBe(running.key)
    expect(ws.sessionLive(id)).toBe(true)
    // The agent quit (a shell again): its session is over and may be resumed in a new pane.
    ws.update(running.key, { agent: 'shell' })
    expect(ws.sessionLive(id)).toBe(false)
    const elsewhere = '3d6f6a52-1b2c-4d3e-8f90-123456789abc'
    useTerminalsStore().replaceAll([terminal({ claudeSessionId: elsewhere })])
    expect(ws.sessionLive(elsewhere)).toBe(true)
    expect(ws.openSession({ preset: 'claude', cwd: 'C:/work/app', resume: elsewhere }, { source: 'url' })).toEqual({ ok: false, error: 'live' })
    useTerminalsStore().replaceAll([terminal({ claudeSessionId: elsewhere, endedAt: new Date().toISOString() })])
    expect(ws.sessionLive(elsewhere)).toBe(false)
    useTerminalsStore().replaceAll([terminal({ claudeSessionId: elsewhere, status: 'stale' })])
    expect(ws.openSession({ preset: 'claude', cwd: 'C:/work/app', resume: elsewhere }, { source: 'url' }).ok).toBe(true)
  })

  it('refuses a disabled preset from every source', () => {
    const ws = useWorkspaceStore()
    for (const source of ['menu', 'mcp', 'url'] as const) expect(ws.openSession({ preset: 'deepseek', cwd: 'C:/work/app' }, { source })).toEqual({ ok: false, error: 'preset' })
    expect(ws.launch('deepseek', 'C:/work/app')).toBeNull()
  })

  it('never resumes a minted id the agent has not run', async () => {
    const ws = useWorkspaceStore()
    const pane = paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app' }, { source: 'menu' }))
    ws.update(pane.key, { sessionId: 'host-a', state: 'running' })
    await nextTick()
    ws.persistNow()
    const lastResume = (key: string): string | undefined =>
      (JSON.parse(localStorage.getItem('ccm.workspace.last')!) as { panes: Array<{ key: string; resume?: string }> }).panes.find((p) => p.key === key)!.resume
    expect(lastResume(pane.key)).toBeUndefined()
    expect(ws.recordClosed([pane.key])!.tabs[0]!.panes[0]!.resume).toBeUndefined()

    setActivePinia(createPinia())
    const reloaded = useWorkspaceStore()
    const kept = reloaded.panes.find((p) => p.key === pane.key)!
    expect(kept.mintedSession).toBe(pane.mintedSession)
    reloaded.update(kept.key, { mintedSession: undefined })
    await nextTick()
    reloaded.persistNow()
    expect(lastResume(pane.key)).toBe(pane.agentSessionId)
    expect(reloaded.recordClosed([kept.key])!.tabs[0]!.panes[0]!.resume).toBe(pane.agentSessionId)
  })

  it('a session with no turn yet is never resumed, a session that took one is', async () => {
    const sid = '0b3d9a7e-1111-4222-8333-444455556666'
    expect(reopenAs({ preset: 'claude', agentSessionId: sid, untouchedSession: sid, cwd: '/a', liveCwd: '/a/b' })).toEqual({ preset: 'claude', cwd: '/a/b', resume: undefined })
    expect(reopenAs({ preset: 'shell', agent: 'claude', agentSessionId: sid, untouchedSession: sid, cwd: '/a' })).toEqual({ preset: 'claude', cwd: '/a', resume: undefined })
    expect(reopenAs({ preset: 'shell', agent: 'claude', agentSessionId: sid, cwd: '/a' })).toEqual({ preset: 'claude', cwd: '/a', resume: sid })

    const ws = useWorkspaceStore()
    const pane = paneOf(ws, ws.openSession({ preset: 'claude', cwd: 'C:/work/app' }, { source: 'menu' }))
    ws.update(pane.key, { sessionId: 'host-a', state: 'running' })
    const id = pane.agentSessionId!
    const lastResume = (): string | undefined =>
      (JSON.parse(localStorage.getItem('ccm.workspace.last')!) as { panes: Array<{ key: string; resume?: string }> }).panes.find((p) => p.key === pane.key)!.resume
    // idle: seen by the monitor, no turn yet
    expect(sessionLinkPatch(pane, id, false)).toBeNull()
    await nextTick()
    ws.persistNow()
    expect(lastResume()).toBeUndefined()
    expect(ws.recordClosed([pane.key])!.tabs[0]!.panes[0]!.resume).toBeUndefined()
    // /clear: a new id, still no turn
    const cleared = '1c4e8b0f-2222-4333-8444-555566667777'
    expect(sessionLinkPatch(pane, cleared, false)).toEqual({ agentSessionId: cleared, mintedSession: undefined, untouchedSession: cleared })
    // first turn
    expect(sessionLinkPatch(pane, id, true)).toEqual({ mintedSession: undefined, untouchedSession: undefined })
    expect(sessionLinkPatch(pane, cleared, true)).toEqual({ agentSessionId: cleared, mintedSession: undefined, untouchedSession: undefined })
    ws.update(pane.key, sessionLinkPatch(pane, id, true)!)
    await nextTick()
    ws.persistNow()
    expect(lastResume()).toBe(id)
    expect(sessionLinkPatch(pane, id, true)).toBeNull()
  })
})

describe('split with another project', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const paneOfIn = (ws: ReturnType<typeof useWorkspaceStore>) => (k: string) => ws.panes.find((p) => p.key === k)

  it('opens the picked folder beside the target and marks it as its own project', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'claude' }, { cwd: 'D:/code/beta' })!
    const tab = ws.tabOf(a.key)!
    expect(ws.tabOf(b.key)).toBe(tab)
    expect(leaves(tab.root)).toEqual([a.key, b.key])
    expect(b.cwd).toBe('D:/code/beta')
    expect(b.project).toBe('D:/code/beta')
    expect(ws.panes.find((p) => p.key === a.key)!.project).toBeUndefined()
    expect(tabProject(tab, paneOfIn(ws))).toBe('C:/work/alpha')
    expect(paneProjectOf(tab, b, paneOfIn(ws))).toBe('D:/code/beta')
    expect(paneProjectOf(tab, ws.panes.find((p) => p.key === a.key)!, paneOfIn(ws))).toBe('C:/work/alpha')
    expect(ws.activeKey).toBe(b.key)
    expect(ws.recentDirs[0]).toBe('D:/code/beta')
  })

  it('keeps a folder of the same project unmarked and a split of a foreign pane in its project', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const sub = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: 'C:/work/alpha/web' })!
    expect(sub.project).toBeUndefined()
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'claude' }, { cwd: 'D:/code/beta' })!
    const twin = ws.split(b.key, 'col')!
    expect(twin.cwd).toBe('D:/code/beta')
    expect(twin.project).toBe('D:/code/beta')
    const inner = ws.split(a.key, 'col', { kind: 'term', preset: 'shell' }, { cwd: 'D:/code/beta/app' })!
    expect(inner.project).toBe('D:/code/beta')
  })

  it('resumes a session in the split and focuses a pane that already runs it', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const id = '11111111-2222-4333-8444-555555555555'
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'claude' }, { cwd: 'D:/code/beta', resume: id })!
    expect(b.resume).toBe(id)
    expect(b.project).toBe('D:/code/beta')
  })

  it('persists each pane project through reload and the last workspace', async () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: 'D:/code/beta' })!
    ws.update(a.key, { sessionId: 's1' })
    ws.update(b.key, { sessionId: 's2' })
    await nextTick()
    ws.persistNow()
    const saved = JSON.parse(sessionStorage.getItem('ccm.workspace.panes')!)
    expect(saved.panes.map((p: { project?: string }) => p.project)).toEqual([undefined, 'D:/code/beta'])

    setActivePinia(createPinia())
    const reloaded = useWorkspaceStore()
    expect(reloaded.panes.map((p) => p.project)).toEqual([undefined, 'D:/code/beta'])

    sessionStorage.clear()
    setActivePinia(createPinia())
    const next = useWorkspaceStore()
    next.restoreLast()
    expect(next.tabs).toHaveLength(1)
    expect(next.tabs[0]!.project).toBe('C:/work/alpha')
    expect(next.panes.map((p) => [p.cwd, p.project])).toEqual([
      ['C:/work/alpha', undefined],
      ['D:/code/beta', 'D:/code/beta'],
    ])
  })

  it('brings a closed foreign pane back with its project', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: 'D:/code/beta' })!
    ws.requestClose([b.key], () => false)
    ws.reopenClosed()
    const back = ws.panes.find((p) => p.cwd === 'D:/code/beta')!
    expect(back.project).toBe('D:/code/beta')
    expect(ws.tabOf(back.key)).toBe(ws.tabOf(a.key))
  })

  it('hands the tab to the other project once its own panes are gone', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: 'D:/code/beta' })!
    ws.remove(a.key)
    const tab = ws.tabOf(b.key)!
    expect(tab.project).toBe('D:/code/beta')
    expect(ws.panes.find((p) => p.key === b.key)!.project).toBeUndefined()
  })

  it('moves and merges across projects, and a detached pane takes its project as the tab', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.open('claude', 'D:/code/beta', undefined, { tab: true })
    expect(ws.tabOf(b.key)).not.toBe(ws.tabOf(a.key))
    ws.movePaneToTab(b.key, ws.tabOf(a.key)!.key)
    expect(ws.tabOf(b.key)).toBe(ws.tabOf(a.key))
    expect(ws.panes.find((p) => p.key === b.key)!.project).toBe('D:/code/beta')
    ws.detachPane(b.key)
    const own = ws.tabOf(b.key)!
    expect(own.project).toBe('D:/code/beta')
    expect(ws.panes.find((p) => p.key === b.key)!.project).toBeUndefined()
    ws.mergeTab(own.key, a.key, 'right')
    expect(ws.tabOf(b.key)).toBe(ws.tabOf(a.key))
    expect(ws.panes.find((p) => p.key === b.key)!.project).toBe('D:/code/beta')
  })

  it('leaves single-project splits unmarked', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.split(a.key, 'row')!
    const v = ws.split(a.key, 'col', { kind: 'browser', url: '' })!
    expect([b.project, v.project]).toEqual([undefined, undefined])
  })
})

describe('rail multi-select and project drop', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const projectOf = (ws: ReturnType<typeof useWorkspaceStore>, key: string) => ws.panes.find((p) => p.key === key)!.project

  it('groups selected panes of several tabs and projects into the tab holding most of them', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const a2 = ws.split(a.key, 'row')!
    const b = ws.open('claude', 'D:/code/beta', undefined, { tab: true })
    const c = ws.open('shell', 'C:/work/alpha', undefined, { tab: true })
    const into = ws.groupPanes([b.key, a.key, a2.key, c.key])
    const tab = ws.tabOf(a.key)!
    expect(into).toBe(tab.key)
    expect(leaves(tab.root).sort()).toEqual([a.key, a2.key, b.key, c.key].sort())
    expect(ws.tabs).toHaveLength(1)
    expect(projectOf(ws, b.key)).toBe('D:/code/beta')
    expect(projectOf(ws, c.key)).toBeUndefined()
    expect(ws.activeKey).toBe(b.key)
  })

  it('does nothing when the selection already shares one tab', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const a2 = ws.split(a.key, 'row')!
    expect(ws.groupPanes([a.key, a2.key])).toBeNull()
    expect(ws.groupPanes([a.key])).toBeNull()
  })

  it('ungroups selected panes into tabs of their own in order, keeping focus', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.split(a.key, 'row')!
    const c = ws.split(b.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: 'D:/code/beta' })!
    ws.activate(a.key)
    expect(ws.ungroupPanes([a.key, b.key, c.key])).toBe(2)
    expect(ws.tabs.map((t) => leaves(t.root))).toEqual([[a.key], [b.key], [c.key]])
    expect(ws.tabs[2]!.project).toBe('D:/code/beta')
    expect(ws.activeKey).toBe(a.key)
    expect(ws.ungroupPanes([a.key])).toBe(0)
  })

  it('brings a project tab beside the target pane, keeping each pane project', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.open('claude', 'D:/code/beta', undefined, { tab: true })
    const bTab = ws.tabOf(b.key)!.key
    expect(ws.bringProject([bTab], 'D:/code/beta', a.key, 'left')).toBe('merged')
    const tab = ws.tabOf(a.key)!
    expect(leaves(tab.root)).toEqual([b.key, a.key])
    expect(projectOf(ws, b.key)).toBe('D:/code/beta')
    expect(ws.tabs).toHaveLength(1)
  })

  it('opens a new agent pane in a project without open panes, on the dropped edge', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    expect(ws.bringProject([], 'D:/code/beta', a.key, 'top')).toBe('opened')
    const tab = ws.tabOf(a.key)!
    const keys = leaves(tab.root)
    expect(keys).toHaveLength(2)
    expect(keys[1]).toBe(a.key)
    const fresh = ws.panes.find((p) => p.key === keys[0])!
    expect(fresh.cwd).toBe('D:/code/beta')
    expect(fresh.project).toBe('D:/code/beta')
    expect(ws.bringProject([], null, a.key, 'right')).toBeNull()
  })

  it('opens beside when the only project tab is the target tab', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    expect(ws.bringProject([ws.tabOf(a.key)!.key], 'C:/work/alpha', a.key, 'right')).toBe('opened')
    expect(leaves(ws.tabOf(a.key)!.root)).toHaveLength(2)
  })
})

describe('project groups in one tab', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const A = 'C:/work/alpha'
  const B = 'D:/code/beta'
  const groups = (ws: ReturnType<typeof useWorkspaceStore>, key: string) => groupsOf(ws.tabOf(key)!.root).map((g) => [g.project, g.keys.length])

  it('adds another project as a group beside the current group and keeps splits inside their group', () => {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 3440, h: 1300 }
    const a = ws.open('claude', A)
    const a2 = ws.split(a.key, 'col')!
    expect(hasGroups(ws.tabOf(a.key)!.root)).toBe(false)
    const b = ws.split(a2.key, 'row', { kind: 'term', preset: 'claude' }, { cwd: B })!
    const tab = ws.tabOf(a.key)!
    expect(groups(ws, a.key)).toEqual([
      [A, 2],
      [B, 1],
    ])
    expect(groupBoxes(tab.root).get(A)).toEqual({ x: 0, y: 0, w: 0.5, h: 1 })
    const b2 = ws.split(b.key, 'col')!
    expect(groupOf(tab.root, b2.key)).toBe(B)
    expect(b2.cwd).toBe(B)
    const b3 = ws.open('shell', B + '/app')
    expect(groupOf(ws.tabOf(b3.key)!.root, b3.key)).toBe(B)
    expect(ws.tabOf(b3.key)).toBe(tab)
    const a3 = ws.open('shell', A)
    expect(groupOf(tab.root, a3.key)).toBe(A)
    expect(groups(ws, a.key)).toEqual([
      [A, 3],
      [B, 3],
    ])
    expect(paneProjectOf(tab, ws.panes.find((p) => p.key === b3.key)!, (k) => ws.panes.find((p) => p.key === k))).toBe(B)
  })

  it('keeps panes from leaking into another group: a drop into another project joins its own group, swaps are refused', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    const a2 = ws.split(a.key, 'col')!
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })!
    expect(ws.canDock(a2.key, b.key)).toBe(true)
    ws.movePane(a2.key, b.key, 'left')
    expect(groupOf(ws.tabOf(a.key)!.root, a2.key)).toBe(A)
    expect(groups(ws, a.key)).toEqual([
      [A, 2],
      [B, 1],
    ])
    const x = ws.open('shell', A, undefined, { tab: true })
    ws.movePane(x.key, b.key, 'right')
    expect(ws.tabOf(x.key)).toBe(ws.tabOf(a.key))
    expect(groupOf(ws.tabOf(a.key)!.root, x.key)).toBe(A)
    ws.remove(x.key)
    ws.swapPanes(a.key, b.key)
    expect(groupOf(ws.tabOf(a.key)!.root, a.key)).toBe(A)
    expect(ws.canDock(b.key, a.key)).toBe(true)
    ws.movePane(b.key, a.key, 'left')
    expect(groups(ws, a.key)).toEqual([
      [B, 1],
      [A, 2],
    ])
  })

  it('reorders groups, moves one to its own tab and back to a plain tab when one project is left', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })!
    const tabKey = ws.tabOf(a.key)!.key
    ws.moveGroup(tabKey, B, A, 'left')
    expect(groups(ws, a.key).map((g) => g[0])).toEqual([B, A])
    expect(ws.groupKeys(tabKey, B)).toEqual([b.key])
    const made = ws.groupToTab(tabKey, B)!
    const own = ws.tabs.find((t) => t.key === made)!
    expect(own.project).toBe(B)
    expect(ws.tabs.indexOf(own)).toBe(1)
    expect(hasGroups(ws.tabOf(a.key)!.root)).toBe(false)
    expect(ws.panes.find((p) => p.key === b.key)!.project).toBeUndefined()
    expect(ws.groupToTab(made, B)).toBeNull()
  })

  it('closing a group with undo brings it back as a group', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })!
    const b2 = ws.split(b.key, 'col')!
    ws.requestClose(ws.groupKeys(ws.tabOf(a.key)!.key, B), () => false)
    expect(hasGroups(ws.tabOf(a.key)!.root)).toBe(false)
    expect(ws.tabOf(a.key)!.project).toBe(A)
    ws.reopenClosed()
    const tab = ws.tabOf(a.key)!
    expect(groups(ws, a.key)).toEqual([
      [A, 1],
      [B, 2],
    ])
    expect(leaves(tab.root)).not.toContain(b2.key)
  })

  it('a tab left with only another project group becomes that project tab', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })!
    ws.remove(a.key)
    const tab = ws.tabOf(b.key)!
    expect(hasGroups(tab.root)).toBe(false)
    expect(tab.project).toBe(B)
  })

  it('groups a multi-project selection into one tab with one group per project', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    const b = ws.open('claude', B, undefined, { tab: true })
    const c = ws.open('codex', 'E:/gamma', undefined, { tab: true })
    const b2 = ws.open('shell', B, undefined, { tab: true })
    ws.groupPanes([a.key, b.key, c.key, b2.key])
    expect(ws.tabs).toHaveLength(1)
    expect(groups(ws, a.key).map((g) => g[0]).sort()).toEqual([A, B, 'E:/gamma'].sort())
    expect(groups(ws, a.key).find((g) => g[0] === B)![1]).toBe(2)
  })

  it('merging a grouped tab keeps each project in its group, matching groups join', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })!
    const x = ws.open('claude', B, undefined, { tab: true })
    const y = ws.split(x.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: 'E:/gamma' })!
    ws.mergeTab(ws.tabOf(x.key)!.key, b.key, 'right')
    expect(ws.tabOf(y.key)).toBe(ws.tabOf(a.key))
    expect(groups(ws, a.key).map((g) => g[0])).toEqual([A, B, 'E:/gamma'])
    expect(groupOf(ws.tabOf(a.key)!.root, x.key)).toBe(B)
  })

  it('persists groups through reload and loads scattered v97 panes as groups', async () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })!
    ws.update(a.key, { sessionId: 's1' })
    ws.update(b.key, { sessionId: 's2' })
    await nextTick()
    ws.persistNow()
    setActivePinia(createPinia())
    const back = useWorkspaceStore()
    expect(groupsOf(back.tabs[0]!.root).map((g) => g.project)).toEqual([A, B])

    sessionStorage.setItem(
      'ccm.workspace.panes',
      JSON.stringify({
        panes: [
          { key: 'p1', preset: 'claude', cwd: A, sessionId: 's1' },
          { key: 'p2', preset: 'shell', cwd: B, project: B, sessionId: 's2' },
          { key: 'p3', preset: 'shell', cwd: A, sessionId: 's3' },
        ],
        tabs: [{ key: 't1', root: { dir: 'row', ratio: 0.5, a: { dir: 'col', ratio: 0.5, a: { pane: 'p1' }, b: { pane: 'p2' } }, b: { pane: 'p3' } }, focus: 'p1', project: A }],
        active: 'p1',
      }),
    )
    setActivePinia(createPinia())
    const old = useWorkspaceStore()
    expect(groupsOf(old.tabs[0]!.root)).toEqual([
      { project: A, keys: ['p1', 'p3'] },
      { project: B, keys: ['p2'] },
    ])

    sessionStorage.clear()
    setActivePinia(createPinia())
    const next = useWorkspaceStore()
    next.restoreLast()
    expect(groupsOf(next.tabs[0]!.root).map((g) => g.project)).toEqual([A, B])
  })
})

describe('project group options', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  const A = 'C:/work/alpha'
  const B = 'D:/code/beta'
  const C = 'E:/gamma'

  function three() {
    const ws = useWorkspaceStore()
    ws.canvasSize = { w: 3440, h: 1300 }
    const a = ws.open('claude', A)
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })!
    const c = ws.split(b.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: C })!
    return { ws, a, b, c, tabKey: ws.tabOf(a.key)!.key }
  }

  it('renames, recolours and collapses a group; the colour and name survive a reload', async () => {
    const { ws, a, b, tabKey } = three()
    expect(ws.setGroupMeta(tabKey, B, { name: 'API', tone: 5 })).toBe(true)
    let g = groupsOf(ws.tabOf(a.key)!.root).find((x) => x.project === B)!
    expect([g.name, g.tone]).toEqual(['API', 5])
    ws.setGroupMeta(tabKey, B, { tone: undefined })
    g = groupsOf(ws.tabOf(a.key)!.root).find((x) => x.project === B)!
    expect([g.name, g.tone]).toEqual(['API', undefined])
    ws.activate(b.key)
    expect(ws.setGroupMeta(tabKey, B, { folded: true })).toBe(true)
    expect(ws.activeKey).not.toBe(b.key)
    expect(foldedKeys(ws.tabOf(a.key)!.root).has(b.key)).toBe(true)
    ws.activate(b.key)
    expect(foldedKeys(ws.tabOf(a.key)!.root).has(b.key)).toBe(false)
    ws.update(a.key, { sessionId: 's1' })
    ws.update(b.key, { sessionId: 's2' })
    await nextTick()
    ws.persistNow()
    setActivePinia(createPinia())
    const back = useWorkspaceStore()
    expect(groupsOf(back.tabs[0]!.root).find((x) => x.project === B)?.name).toBe('API')
  })

  it('never collapses the last open group', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', A)
    ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: B })
    const tabKey = ws.tabOf(a.key)!.key
    expect(ws.setGroupMeta(tabKey, A, { folded: true })).toBe(true)
    expect(ws.setGroupMeta(tabKey, B, { folded: true })).toBe(false)
  })

  it('focuses and reorders the neighbour group from the keyboard actions', () => {
    const { ws, a, b, c, tabKey } = three()
    ws.activate(b.key)
    expect(ws.focusGroup('right')).toBe(true)
    expect(ws.activeKey).toBe(c.key)
    expect(ws.focusGroup('right')).toBe(false)
    ws.activate(a.key)
    expect(ws.shiftGroup('right')).toBe(true)
    expect(groupsOf(ws.tabs.find((t) => t.key === tabKey)!.root).map((g) => g.project)).toEqual([B, A, C])
  })

  it('a new session for the focused group project lands in that group', () => {
    const { ws, b, tabKey } = three()
    ws.activate(b.key)
    const fresh = ws.launch('shell', B)!
    expect(ws.tabOf(fresh.key)!.key).toBe(tabKey)
    expect(groupOf(ws.tabOf(fresh.key)!.root, fresh.key)).toBe(B)
  })

  it('saves a multi-group tab as a layout and reopens every project as its group', () => {
    const { ws, a, tabKey } = three()
    ws.setGroupMeta(tabKey, C, { name: 'Docs', folded: true })
    const draft = captureLayout(ws.tabs, ws.panes, (p) => (p.cwd ?? '') === B, { project: B, name: 'A + B dual', resume: false })!
    expect(draft.tabs).toHaveLength(1)
    expect(draft.tabs[0]!.groups?.map((g) => g.project)).toEqual([A, B, C])
    expect(hasGroups(draft.tabs[0]!.root)).toBe(false)
    ws.closeTab(ws.tabOf(a.key)!.key)
    ws.openLayout({ ...draft, project: A })
    const tab = ws.tabs.at(-1)!
    const back = groupsOf(tab.root)
    expect(back.map((g) => g.project)).toEqual([A, B, C])
    expect(back.find((g) => g.project === C)).toMatchObject({ name: 'Docs', folded: true })
  })
})

describe('rail entry for a multi-project tab', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('shows one group named A + B with a subgroup per project, not one entry per project', () => {
    const ws = useWorkspaceStore()
    const a = ws.open('claude', 'C:/work/alpha')
    const b = ws.split(a.key, 'row', { kind: 'term', preset: 'shell' }, { cwd: 'D:/code/beta' })!
    ws.split(b.key, 'col')
    const clusters = buildRail({
      tabs: ws.tabs,
      panes: ws.panes,
      activeKey: ws.activeKey,
      sessionOf: () => undefined,
      factsOf: () => undefined,
      labelOf: (p) => p.preset,
      agentLabel: (p) => p,
      history: [],
      order: [],
    })
    expect(clusters).toHaveLength(1)
    const k = clusters[0]!.checkouts[0]!
    expect(k.groups).toHaveLength(1)
    expect(k.groups[0]!.title).toBe('alpha + beta')
    expect(k.groups[0]!.projects?.map((p) => [p.name, p.count])).toEqual([
      ['alpha', 1],
      ['beta', 2],
    ])
    const items = railItems(k)
    expect(items.map((i) => i.kind)).toEqual(['group', 'sub', 'row', 'sub', 'row', 'row'])
    expect(k.rows.every((r) => r.project === undefined)).toBe(true)
  })
})

describe('workspace launch template', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('gives the next menu launch the template options and a prefilled prompt, once', () => {
    const ws = useWorkspaceStore()
    ws.pendingLaunch = { agent: 'claude', options: { model: 'opus', permission: 'plan' }, prompt: 'read the code' }
    const a = ws.launch('claude', 'C:/work/app')!
    expect(a.launch).toEqual({ model: 'opus', permission: 'plan' })
    expect(a.prefill).toBe('read the code')
    expect(a.prefillSubmit).toBeUndefined()
    expect(ws.pendingLaunch).toBeNull()
    const b = ws.launch('claude', 'C:/work/app')!
    expect(b.launch).toBeUndefined()
    expect(b.prefill).toBeUndefined()
  })

  it('ignores a template made for another agent, for shell and for resume', () => {
    const ws = useWorkspaceStore()
    ws.pendingLaunch = { agent: 'claude', options: { model: 'opus' }, prompt: 'x' }
    expect(ws.launch('codex', 'C:/work/app')!.launch).toBeUndefined()
    ws.pendingLaunch = { agent: 'claude', options: { model: 'opus' } }
    expect(ws.launch('shell', 'C:/work/app')!.launch).toBeUndefined()
    ws.pendingLaunch = { agent: 'claude', options: { model: 'opus' } }
    expect(ws.launch('claude', 'C:/work/app', '0f8fad5b-d9cb-469f-a165-70867728950e')!.launch).toBeUndefined()
  })
})

describe('workspace pane account', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('a pane has no account by default and shells never get one', () => {
    const ws = useWorkspaceStore()
    expect(ws.launch('claude', 'C:/work/app')!.account).toBeUndefined()
    expect(ws.launch('shell', 'C:/work/app')!.account).toBeUndefined()
  })

  it('the picker choice lands on the next claude / codex launch, once', () => {
    const ws = useWorkspaceStore()
    ws.pendingAccount = { agent: 'claude', account: 'acc2' }
    expect(ws.launch('claude', 'C:/work/app')!.account).toBe('acc2')
    expect(ws.pendingAccount).toBeNull()
    expect(ws.launch('claude', 'C:/work/app')!.account).toBeUndefined()
  })

  it('ignores the choice for another agent, for shell and for resume', () => {
    const ws = useWorkspaceStore()
    ws.pendingAccount = { agent: 'claude', account: 'acc2' }
    expect(ws.launch('codex', 'C:/work/app')!.account).toBeUndefined()
    ws.pendingAccount = { agent: 'claude', account: 'acc2' }
    expect(ws.launch('claude', 'C:/work/app', '0f8fad5b-d9cb-469f-a165-70867728950e')!.account).toBeUndefined()
  })

  it('is saved with the layout and cleaned on load', async () => {
    const ws = useWorkspaceStore()
    ws.pendingAccount = { agent: 'claude', account: 'acc2' }
    const pane = ws.launch('claude', 'C:/work/app')!
    ws.update(pane.key, { sessionId: 'host-a', state: 'running' })
    await nextTick()
    ws.persistNow()
    expect(sessionStorage.getItem('ccm.workspace.panes')).toContain('"account":"acc2"')
    setActivePinia(createPinia())
    const again = useWorkspaceStore()
    expect(again.panes.find((p) => p.sessionId === 'host-a')?.account).toBe('acc2')
  })

  it('an old saved layout without account still loads', () => {
    sessionStorage.setItem('ccm.workspace.panes', JSON.stringify({ panes: [{ key: 'p1', preset: 'claude', cwd: 'C:/work/app', sessionId: 's1' }], tabs: [{ key: 't1', root: { pane: 'p1' }, focus: 'p1' }], active: 'p1' }))
    const ws = useWorkspaceStore()
    expect(ws.panes).toHaveLength(1)
    expect(ws.panes[0]!.account).toBeUndefined()
  })
})
