import { isSeparator, type MenuAction, type MenuEntry } from '../../../core/lib/menu'

type T = (key: string, params?: Record<string, unknown>) => string

interface Canon {
  rank: number
  label: string
}

const OPEN: Canon = { rank: 0, label: 'workspace.tabActions.open' }
const SPLIT_RIGHT: Canon = { rank: 1, label: 'workspace.rail.menu.splitRight' }
const SPLIT_DOWN: Canon = { rank: 2, label: 'workspace.rail.menu.splitDown' }
const SPLIT: Canon = { rank: 1, label: 'workspace.splitPane' }
const ZOOM: Canon = { rank: 3, label: 'workspace.zoom.zoom' }
const UNZOOM: Canon = { rank: 3, label: 'workspace.zoom.unzoom' }
const DETACH_OUT: Canon = { rank: 4, label: 'workspace.tabActions.moveOut' }
const DETACH_UNGROUP: Canon = { rank: 4, label: 'workspace.tabActions.ungroup' }
const RENAME: Canon = { rank: 5, label: 'workspace.tabActions.rename' }
const MOVE: Canon = { rank: 6, label: 'workspace.tabActions.moveTo' }
const CLOSE: Canon = { rank: 90, label: '' }
const CLOSE_OTHERS: Canon = { rank: 91, label: '' }

export const PANE_MENU_CANON: Readonly<Record<string, Canon>> = {
  focus: OPEN,
  open: OPEN,
  'split-right': SPLIT_RIGHT,
  'split-down': SPLIT_DOWN,
  split: SPLIT,
  zoom: ZOOM,
  unzoom: UNZOOM,
  'move-out': DETACH_OUT,
  ungroup: DETACH_UNGROUP,
  rename: RENAME,
  'rename-tab': RENAME,
  move: MOVE,
  'move-to': MOVE,
  close: CLOSE,
  'close-others': CLOSE_OTHERS,
}

const rankOf = (e: MenuAction): number | null => PANE_MENU_CANON[e.id]?.rank ?? null

function relabel(e: MenuAction, t: T): MenuAction {
  const c = PANE_MENU_CANON[e.id]
  return c && c.label ? { ...e, label: t(c.label) } : e
}

function tidy(list: MenuEntry[]): MenuEntry[] {
  const out: MenuEntry[] = []
  for (const e of list) {
    if (isSeparator(e)) {
      const last = out[out.length - 1]
      if (last && !isSeparator(last)) out.push(e)
    } else out.push(e)
  }
  while (out.length && isSeparator(out[out.length - 1]!)) out.pop()
  return out
}

export function canonicalMenu(entries: readonly MenuEntry[], t: T): MenuEntry[] {
  const lead = entries.filter((e): e is MenuAction => !isSeparator(e) && e.id === 'wake')
  const head: MenuAction[] = []
  const tail: MenuAction[] = []
  const middle: MenuEntry[] = []
  for (const e of entries) {
    if (isSeparator(e)) {
      middle.push(e)
      continue
    }
    if (e.id === 'wake') continue
    const r = rankOf(e)
    if (r === null) middle.push(e)
    else if (r >= 90) tail.push(relabel(e, t))
    else head.push(relabel(e, t))
  }
  head.sort((a, b) => rankOf(a)! - rankOf(b)!)
  tail.sort((a, b) => rankOf(a)! - rankOf(b)!)
  const mid = tidy(middle)
  const out: MenuEntry[] = [...lead]
  if (lead.length && (head.length || mid.length)) out.push({ separator: true })
  out.push(...head)
  if (head.length && mid.length) out.push({ separator: true })
  out.push(...mid)
  if (tail.length && out.length) out.push({ separator: true })
  out.push(...tail)
  return out
}

export interface PaneContextCtx {
  multi: boolean
  zoomed: boolean
  zoomKeys: string
  split: boolean
  job?: { set: boolean }
  compare?: boolean
}

export function paneContextMenu(ctx: PaneContextCtx, t: T): MenuEntry[] {
  const entries: MenuEntry[] = []
  if (ctx.split) entries.push({ id: 'split', label: '' })
  if (ctx.multi || ctx.zoomed) entries.push({ id: ctx.zoomed ? 'unzoom' : 'zoom', label: '', shortcut: ctx.zoomKeys })
  if (ctx.job) {
    entries.push({ id: 'job', label: t(ctx.job.set ? 'jobF6.menu.edit' : 'jobF6.menu.set') })
    if (ctx.job.set) entries.push({ id: 'job-clear', label: t('jobF6.menu.clear') })
  }
  if (ctx.compare) entries.push({ id: 'compare', label: t('compareF7.menuPane') })
  entries.push({ id: 'close', label: t('workspace.close') })
  return canonicalMenu(entries, t)
}
