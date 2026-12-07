import type { InboxItem } from './inbox'
import { menuSig, toastOptions } from './menuToast'
import type { TermMenu } from './termMenu'

export interface InboxAnswerOption {
  index: number
  label: string
  primary: boolean
}

export type InboxAnswerPlan = { kind: 'options'; sig: string; stamp: string; options: InboxAnswerOption[] } | { kind: 'text'; stamp: string }

export interface InboxAnswerEntry {
  menu: TermMenu
  question: string
}

export function inboxAnswerPlan(item: InboxItem, entry: InboxAnswerEntry | null, paneRunning: boolean): InboxAnswerPlan | null {
  if (!item.paneKey || !paneRunning) return null
  if (item.reason === 'menu' && entry) {
    const options = toastOptions(entry.menu)
    if (!options) return null
    return { kind: 'options', sig: menuSig(entry.menu, entry.question), stamp: item.stamp, options: options.map((o, i) => ({ ...o, primary: i === 0 })) }
  }
  if (item.reason === 'question' && !entry) return { kind: 'text', stamp: item.stamp }
  return null
}

export function optionLabel(menu: Pick<TermMenu, 'kind'>, option: Pick<InboxAnswerOption, 'index' | 'label'>): string {
  return menu.kind === 'permission' || menu.kind === 'codex-approval' ? option.label : `${option.index} ${option.label}`
}

export function cleanAnswerText(raw: string): string {
  return raw
    .replace(/[\x00-\x1f\x7f-\x9f]+/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .slice(0, 500)
}
