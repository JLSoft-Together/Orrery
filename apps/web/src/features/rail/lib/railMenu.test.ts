import { describe, expect, it } from 'vitest'
import { findAction, isSeparator, type MenuEntry } from '../../../core/lib/menu'
import { emptyMenu, groupMenu, isMenuKey, projectKindOf, projectMenu, rowMenu, type ProjectMenuCtx, type RowMenuCtx } from './railMenu'

const t = (k: string) => k.split('.').pop()!
const ids = (e: MenuEntry[]) => e.map((x) => (isSeparator(x) ? '-' : x.id))
const kids = (e: MenuEntry[], id: string) => ids(findAction(e, id)?.children ?? [])

const project = (p: Partial<ProjectMenuCtx> = {}): ProjectMenuCtx => ({
  mac: false, dir: 'C:\\r\\alpha', home: false, live: true, anchored: true,
  viewers: { file: true, changes: true, log: true }, scripts: true, run: true,
  layouts: [], explorer: true, env: true, i18n: true, reveal: true, canUp: true, canDown: true, collapsed: false, deepseek: true, ...p,
})
const row = (p: Partial<RowMenuCtx> = {}): RowMenuCtx => ({
  tabRow: false, cwd: 'C:\\r\\alpha', explorer: true, agent: true, linked: true, others: 1, targets: [{ key: 't2', title: 'Review' }], deepseek: true, ...p,
})

describe('rowMenu fork', () => {
  it('shows Fork session only on agent rows, disabled when the session cannot fork', () => {
    expect(ids(rowMenu(row({ fork: true }), t))).toContain('fork')
    expect(findAction(rowMenu(row({ fork: true }), t), 'fork')?.disabled).toBe(false)
    expect(findAction(rowMenu(row({ fork: false }), t), 'fork')?.disabled).toBe(true)
    expect(ids(rowMenu(row(), t))).not.toContain('fork')
    expect(ids(rowMenu(row({ agent: false, fork: true }), t))).not.toContain('fork')
  })
})

describe('projectMenu', () => {
  it('lists the project actions in order', () => {
    expect(ids(projectMenu(project(), t))).toEqual([
      'new', 'run', 'tools', 'layouts', '-', 'explorer', 'copy-path', 'reveal', '-', 'move-up', 'move-down', 'toggle', '-', 'close-project',
    ])
  })
  it('notify submenu lists the 3 levels, marks the current one, and hides without a level or folder', () => {
    const m = projectMenu(project({ notify: 'waiting' }), t)
    expect(kids(m, 'notify')).toEqual(['notify:all', 'notify:waiting', 'notify:off'])
    expect(findAction(m, 'notify:waiting')?.hint).toBe('✓')
    expect(findAction(m, 'notify:all')?.hint).toBeUndefined()
    expect(ids(projectMenu(project(), t))).not.toContain('notify')
    expect(ids(projectMenu(project({ notify: 'off', dir: null }), t))).not.toContain('notify')
  })
  it('new tab offers agents, browser and the viewers that exist', () => {
    const m = projectMenu(project(), t)
    expect(kids(m, 'new')).toEqual(['new:claude', 'new:codex', 'new:deepseek', 'new:shell', 'new:browser', 'new:file', 'new:changes', 'new:log'])
    expect(kids(projectMenu(project({ viewers: { file: false, changes: false, log: false } }), t), 'new')).toEqual(['new:claude', 'new:codex', 'new:deepseek', 'new:shell', 'new:browser'])
  })
  it('no DeepSeek without the feature flag', () => {
    expect(kids(projectMenu(project({ deepseek: false, viewers: { file: false, changes: false, log: false } }), t), 'new')).toEqual(['new:claude', 'new:codex', 'new:shell', 'new:browser'])
    expect(kids(rowMenu(row({ deepseek: undefined }), t), 'split-down')).toEqual(['split:col:claude', 'split:col:codex', 'split:col:shell', 'split:col:browser', 'split:col:project'])
  })
  it('layouts: save always, manage + saved ones when any', () => {
    expect(kids(projectMenu(project(), t), 'layouts')).toEqual(['layout-save'])
    const m = projectMenu(project({ layouts: [{ id: 'a', name: 'A', openOnStart: true }] }), t)
    expect(kids(m, 'layouts')).toEqual(['layout-save', 'layout-manage', '-', 'layout:a'])
    expect(findAction(m, 'layout:a')?.hint).toBe('onStart')
    expect(ids(projectMenu(project({ layouts: null }), t))).not.toContain('layouts')
  })
  it('hides missing bridges and gates Run on detection', () => {
    const m = ids(projectMenu(project({ run: false, scripts: false, reveal: false, explorer: false, env: false, i18n: false }), t))
    expect(m).not.toContain('run')
    expect(m).not.toContain('scripts')
    expect(m).not.toContain('reveal')
    expect(m).not.toContain('explorer')
    expect(m).not.toContain('tools')
  })
  it('groups the tools in one submenu', () => {
    const m = projectMenu(project({ perms: true, buildClean: true }), t)
    expect(kids(m, 'tools')).toEqual(['scripts', 'plan', 'env', 'i18n', 'perms', 'build-clean'])
    expect(ids(m)).not.toContain('scripts')
    expect(ids(m).filter((x) => x !== '-').length).toBeLessThanOrEqual(11)
    expect(kids(projectMenu(project({ ghIssue: true, wtSweep: true }), t), 'tools').slice(-2)).toEqual(['gh-issue', 'wt-sweep'])
    expect(kids(projectMenu(project({ ghIssue: true, wtSweep: true, home: true, dir: null }), t), 'tools') ?? []).not.toContain('gh-issue')
  })
  it('Android permissions only for Android / Flutter or an unknown type', () => {
    const has = (kind: ProjectMenuCtx['kind']) => kids(projectMenu(project({ perms: true, kind }), t), 'tools').includes('perms')
    expect(has(undefined)).toBe(true)
    expect(has(null)).toBe(true)
    expect(has('android')).toBe(true)
    expect(has('flutter')).toBe(true)
    expect(has('other')).toBe(false)
  })
  it('reads the project type from the detected projects', () => {
    expect(projectKindOf([], false)).toBeNull()
    expect(projectKindOf([], true)).toBe('other')
    expect(projectKindOf([{ kind: 'android' }], true)).toBe('android')
    expect(projectKindOf([{ kind: 'android' }, { kind: 'flutter' }], true)).toBe('flutter')
  })
  it('disables what cannot apply, with a reason', () => {
    const m = projectMenu(project({ anchored: false, canUp: false, canDown: false }), t)
    expect(findAction(m, 'explorer')).toMatchObject({ disabled: true, hint: 'noPane' })
    expect(findAction(m, 'move-up')?.disabled).toBe(true)
    expect(findAction(m, 'move-down')?.disabled).toBe(true)
  })
  it('remembered project: Remove from list instead of Close', () => {
    const m = projectMenu(project({ live: false, anchored: false }), t)
    expect(ids(m)).toContain('forget')
    expect(ids(m)).not.toContain('close-project')
  })
  it('home cluster: new tab only, path actions disabled', () => {
    const m = projectMenu(project({ dir: null, home: true }), t)
    expect(kids(m, 'new')).not.toContain('new:changes')
    expect(ids(m)).not.toContain('run')
    expect(findAction(m, 'copy-path')?.disabled).toBe(true)
    expect(findAction(m, 'reveal')?.disabled).toBe(true)
  })
  it('collapse toggles its label; shortcuts follow the platform', () => {
    expect(findAction(projectMenu(project({ collapsed: true }), t), 'toggle')?.label).toBe('expand')
    expect(findAction(projectMenu(project(), t), 'toggle')?.label).toBe('collapse')
    expect(findAction(projectMenu(project({ mac: true }), t), 'move-up')?.shortcut).toBe('⌥↑')
    expect(findAction(projectMenu(project({ mac: true }), t), 'reveal')?.label).toBe('finder')
    expect(findAction(projectMenu(project(), t), 'reveal')?.label).toBe('fileManager')
  })
})

describe('rowMenu', () => {
  it('lists the row actions with split presets', () => {
    const m = rowMenu(row(), t)
    expect(ids(m)).toEqual([
      'focus', '-', 'split-right', 'split-down', '-', 'rename-tab', 'move-to', 'move-out', '-', 'copy-cwd', 'explorer', 'monitor', '-', 'close', 'close-others',
    ])
    expect(kids(m, 'split-right')).toEqual(['split:row:claude', 'split:row:codex', 'split:row:deepseek', 'split:row:shell', 'split:row:browser', 'split:row:project'])
    expect(kids(m, 'split-down')[0]).toBe('split:col:claude')
  })
  it('Show in Monitor only for agent rows, disabled until linked', () => {
    expect(ids(rowMenu(row({ agent: false }), t))).not.toContain('monitor')
    expect(findAction(rowMenu(row({ linked: false }), t), 'monitor')).toMatchObject({ disabled: true, hint: 'notLinked' })
  })
  it("View this turn's changes: agent rows with a linked terminal, disabled without edits", () => {
    expect(ids(rowMenu(row(), t))).not.toContain('changesOfTurn')
    const m = rowMenu(row({ turnChanges: 2 }), t)
    expect(ids(m).indexOf('changesOfTurn')).toBe(ids(m).indexOf('monitor') - 1)
    expect(findAction(m, 'changesOfTurn')).toMatchObject({ label: 'menu', disabled: false, hint: '2' })
    expect(findAction(rowMenu(row({ turnChanges: 0 }), t), 'changesOfTurn')).toMatchObject({ disabled: true, hint: 'menuNone' })
    expect(findAction(rowMenu(row({ turnChanges: 3, cwd: null }), t), 'changesOfTurn')?.disabled).toBe(true)
    expect(ids(rowMenu(row({ agent: false, turnChanges: 2 }), t))).not.toContain('changesOfTurn')
  })
  it('tab rows close the tab; Close others needs other panes', () => {
    const tab = rowMenu(row({ tabRow: true }), t)
    expect(findAction(tab, 'close')?.label).toBe('closeTab')
    expect(findAction(tab, 'close-others')?.disabled).toBe(true)
    expect(findAction(rowMenu(row({ others: 0 }), t), 'close-others')?.disabled).toBe(true)
    expect(findAction(rowMenu(row(), t), 'close-others')?.disabled).toBeFalsy()
  })
  it('moves a pane to another tab of the project, or out to a tab of its own', () => {
    const m = rowMenu(row({ targets: [{ key: 't2', title: 'Review' }, { key: 't3', title: 'Shell' }] }), t)
    expect(kids(m, 'move-to')).toEqual(['move-to:t2', 'move-to:t3'])
    expect(findAction(m, 'move-to:t2')?.label).toBe('Review')
    expect(findAction(m, 'move-out')?.disabled).toBeFalsy()
    expect(findAction(m, 'rename-tab')).toMatchObject({ label: 'renameTab', shortcut: 'F2' })
  })
  it('no other tab: Move to tab disabled with a reason; a lone pane cannot move out', () => {
    const m = rowMenu(row({ targets: [], others: 0 }), t)
    expect(findAction(m, 'move-to')).toMatchObject({ disabled: true, hint: 'noTargets' })
    expect(findAction(m, 'move-to')?.children).toBeUndefined()
    expect(findAction(m, 'move-out')?.disabled).toBe(true)
    expect(findAction(rowMenu(row({ tabRow: true, others: 2 }), t), 'move-out')?.disabled).toBe(true)
  })
  it('no cwd: copy and Explorer disabled', () => {
    const m = rowMenu(row({ cwd: null }), t)
    expect(findAction(m, 'copy-cwd')?.disabled).toBe(true)
    expect(findAction(m, 'explorer')?.disabled).toBe(true)
  })
})

describe('groupMenu', () => {
  it('lists open, rename, fold, ungroup, then close', () => {
    expect(ids(groupMenu({ folded: false }, t))).toEqual(['open', 'rename', 'fold', 'ungroup', '-', 'close'])
    expect(ids(groupMenu({ folded: true }, t))).toEqual(['open', 'rename', 'unfold', 'ungroup', '-', 'close'])
  })
  it('labels come from the shared tab actions', () => {
    const m = groupMenu({ folded: true }, t)
    expect(findAction(m, 'unfold')).toMatchObject({ label: 'unfold', shortcut: '→' })
    expect(findAction(m, 'rename')).toMatchObject({ label: 'rename', shortcut: 'F2' })
    expect(findAction(m, 'close')?.label).toBe('close')
    expect(findAction(groupMenu({ folded: false }, t), 'fold')?.shortcut).toBe('←')
  })
})

describe('emptyMenu / isMenuKey', () => {
  it('auto-collapse shows its state', () => {
    expect(findAction(emptyMenu({ open: false, any: true, autoCollapse: true }, t), 'auto-collapse')?.hint).toBe('on')
    expect(findAction(emptyMenu({ open: false, any: true }, t), 'auto-collapse')?.hint).toBe('off')
  })
  it('offers Open Project and collapse / expand all', () => {
    expect(ids(emptyMenu({ open: true, any: true }, t))).toEqual(['open-project', '-', 'collapse-others', 'collapse-all', 'expand-all', '-', 'auto-collapse'])
    expect(ids(emptyMenu({ open: false, any: true }, t))).toEqual(['collapse-others', 'collapse-all', 'expand-all', '-', 'auto-collapse'])
    expect(emptyMenu({ open: false, any: false }, t)).toEqual([])
  })
  it('ContextMenu key and Shift+F10 open the menu', () => {
    const k = (key: string, mods: Partial<KeyboardEvent> = {}) => isMenuKey({ key, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false, ...mods })
    expect(k('ContextMenu')).toBe(true)
    expect(k('F10', { shiftKey: true })).toBe(true)
    expect(k('F10')).toBe(false)
    expect(k('F10', { shiftKey: true, ctrlKey: true })).toBe(false)
  })
})

describe('row menu compact', () => {
  it('adds Compact before the close actions for agent rows, disabled with a reason when busy', () => {
    const ready = rowMenu(row({ compact: 'ready' }), t)
    expect(ids(ready).slice(-5)).toEqual(['-', 'compact', '-', 'close', 'close-others'])
    expect(findAction(rowMenu(row({ compact: 'busy' }), t), 'compact')).toMatchObject({ disabled: true, hint: 'busy' })
    expect(ids(rowMenu(row({ compact: 'running' }), t))).toContain('compact-cancel')
    expect(ids(rowMenu(row(), t))).not.toContain('compact')
  })
})

describe('row menu telegram', () => {
  it('adds "open topic" after the ✈ item only for a topic with a t.me link (a pane with no session too)', () => {
    const list = (p: Partial<RowMenuCtx>) => ids(rowMenu(row(p), t))
    const both = list({ telegram: 'linked', telegramOpen: true })
    expect(both.indexOf('telegram-open')).toBe(both.indexOf('telegram-link') + 1)
    expect(list({ telegram: 'linked' })).not.toContain('telegram-open')
    expect(list({ telegramOpen: true })).toContain('telegram-open')
    expect(list({ telegramOpen: true })).not.toContain('telegram-link')
    expect(list({})).not.toContain('telegram-open')
  })
})
