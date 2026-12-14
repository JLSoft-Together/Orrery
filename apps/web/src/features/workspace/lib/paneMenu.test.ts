import { describe, expect, it } from 'vitest'
import { isSeparator, type MenuAction, type MenuEntry } from '../../../core/lib/menu'
import { rowMenu } from '../../rail/lib/railMenu'
import { canonicalMenu, paneContextMenu } from './paneMenu'
import { tabMenu } from './tabMenu'

const t = (k: string): string => k
const ids = (m: MenuEntry[]): string[] => m.map((e) => (isSeparator(e) ? '-' : e.id))
const label = (m: MenuEntry[], id: string): string | undefined => (m.find((e) => !isSeparator(e) && e.id === id) as MenuAction | undefined)?.label

const tabCtx = { active: true, panes: 2, targets: [{ key: 'a', name: 'a' }], others: 1, zoomKeys: 'K' }
const rowCtx = { tabRow: false, cwd: '/x', explorer: false, agent: false, linked: false, others: 1, targets: [{ key: 'a', title: 'a' }] }

describe('canonicalMenu', () => {
  it('orders open, split, zoom, detach, rename, move, then extras, then close last behind a separator', () => {
    const m = canonicalMenu([{ id: 'close', label: 'C' }, { id: 'x', label: 'X' }, { id: 'rename', label: 'R' }, { id: 'zoom', label: 'Z' }, { id: 'open', label: 'O' }], t)
    expect(ids(m)).toEqual(['open', 'zoom', 'rename', '-', 'x', '-', 'close'])
  })
  it('gives the same id the same label whichever menu it comes from', () => {
    const tab = tabMenu({ ...tabCtx, zoomed: false } as never, t)
    const row = rowMenu({ ...rowCtx } as never, t)
    expect(label(tab, 'rename')).toBe(label(row, 'rename-tab'))
    expect(label(tab, 'move')).toBe(label(row, 'move-to'))
    expect(label(tab, 'zoom')).toBe('workspace.zoom.zoom')
  })
  it('keeps Wake first, then a separator', () => {
    const m = canonicalMenu([{ id: 'wake', label: 'W' }, { separator: true }, { id: 'rename', label: 'R' }, { id: 'close', label: 'C' }], t)
    expect(ids(m)).toEqual(['wake', '-', 'rename', '-', 'close'])
  })
  it('drops stray leading, trailing and doubled separators', () => {
    const m = canonicalMenu([{ separator: true }, { id: 'x', label: 'X' }, { separator: true }, { separator: true }, { id: 'y', label: 'Y' }, { separator: true }], t)
    expect(ids(m)).toEqual(['x', '-', 'y'])
  })
  it('keeps the same relative order of shared items in tab and row menus', () => {
    const shared = ['open', 'focus', 'split-right', 'split-down', 'zoom', 'ungroup', 'move-out', 'rename', 'rename-tab', 'move', 'move-to']
    const order = (m: MenuEntry[]): string[] => ids(m).filter((i) => shared.includes(i))
    const tab = order(tabMenu({ ...tabCtx, active: false } as never, t))
    expect(tab).toEqual(['open', 'zoom', 'ungroup', 'rename', 'move'])
    expect(order(rowMenu({ ...rowCtx } as never, t))).toEqual(['focus', 'split-right', 'split-down', 'move-out', 'rename-tab', 'move-to'])
  })
})

describe('paneContextMenu', () => {
  it('a lone pane offers split and close; several panes add zoom between them', () => {
    expect(ids(paneContextMenu({ multi: false, zoomed: false, zoomKeys: 'K', split: true }, t))).toEqual(['split', '-', 'close'])
    expect(ids(paneContextMenu({ multi: true, zoomed: false, zoomKeys: 'K', split: true }, t))).toEqual(['split', 'zoom', '-', 'close'])
    expect(ids(paneContextMenu({ multi: true, zoomed: true, zoomKeys: 'K', split: true }, t))).toEqual(['split', 'unzoom', '-', 'close'])
  })
  it('offers Gắn việc, plus Bỏ gắn việc once a job is set, between zoom and close', () => {
    const base = { multi: true, zoomed: false, zoomKeys: 'K', split: true }
    expect(ids(paneContextMenu({ ...base, job: { set: false } }, t))).toEqual(['split', 'zoom', '-', 'job', '-', 'close'])
    const set = paneContextMenu({ ...base, job: { set: true } }, t)
    expect(ids(set)).toEqual(['split', 'zoom', '-', 'job', 'job-clear', '-', 'close'])
    expect(label(set, 'job')).toBe('jobF6.menu.edit')
  })
  it('offers Compare with another agent after the job entries when asked', () => {
    const base = { multi: false, zoomed: false, zoomKeys: 'K', split: true }
    const menu = paneContextMenu({ ...base, job: { set: false }, compare: true }, t)
    expect(ids(menu)).toEqual(['split', '-', 'job', 'compare', '-', 'close'])
    expect(label(menu, 'compare')).toBe('compareF7.menuPane')
    expect(ids(paneContextMenu({ ...base, compare: false }, t))).toEqual(['split', '-', 'close'])
  })
  it('carries the zoom shortcut', () => {
    const z = paneContextMenu({ multi: true, zoomed: false, zoomKeys: 'Ctrl+Shift+Enter', split: false }, t).find((e) => !isSeparator(e) && e.id === 'zoom') as MenuAction
    expect(z.shortcut).toBe('Ctrl+Shift+Enter')
  })
})
