import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { InboxItem } from '../lib/inbox'
import { cleanAnswerText, inboxAnswerPlan, type InboxAnswerPlan } from '../lib/inboxAnswer'
import { itemForAnswer } from '../lib/menuToast'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { useInboxStore } from './inbox'
import { useMenuQueueStore } from './menuQueue'

export type InboxAnswerResult = 'sent' | 'changed' | 'gone' | 'busy' | 'empty'

export const useInboxAnswerStore = defineStore('inboxAnswer', () => {
  const inbox = useInboxStore()
  const queue = useMenuQueueStore()
  const workspace = useWorkspaceStore()
  const sent = ref<Record<string, string>>({})

  function paneOf(item: InboxItem) {
    return item.paneKey ? workspace.panes.find((p) => p.key === item.paneKey) : undefined
  }

  function planOf(item: InboxItem): InboxAnswerPlan | null {
    const pane = paneOf(item)
    return inboxAnswerPlan(item, item.paneKey ? queue.entryOf(item.paneKey) : null, pane?.state === 'running')
  }

  function isSent(item: InboxItem): boolean {
    return sent.value[item.id] === item.stamp
  }

  function mark(item: InboxItem): void {
    const live = new Set(inbox.items.map((i) => i.id))
    const keep = Object.fromEntries(Object.entries(sent.value).filter(([id]) => live.has(id)))
    sent.value = { ...keep, [item.id]: item.stamp }
  }

  function current(item: InboxItem): InboxItem | null {
    const now = inbox.items.find((i) => i.id === item.id)
    return now && now.stamp === item.stamp && !isSent(now) ? now : null
  }

  async function pick(item: InboxItem, sig: string, index: number): Promise<InboxAnswerResult> {
    const now = current(item)
    if (!now?.paneKey) return 'changed'
    const plan = planOf(now)
    const entry = queue.entryOf(now.paneKey)
    if (!plan) return paneOf(now) ? 'changed' : 'gone'
    if (plan.kind !== 'options' || plan.sig !== sig || !entry) return 'changed'
    const target = itemForAnswer(entry.menu, entry.question, { type: 'answer', paneKey: now.paneKey, sig, index })
    if (!target) return 'changed'
    mark(now)
    await queue.answer(now.paneKey, target)
    return 'sent'
  }

  function sendText(item: InboxItem, raw: string): InboxAnswerResult {
    const now = current(item)
    if (!now) return 'changed'
    const pane = paneOf(now)
    if (!pane) return 'gone'
    if (planOf(now)?.kind !== 'text') return 'changed'
    const text = cleanAnswerText(raw)
    if (!text) return 'empty'
    if (pane.prefill || pane.compact) return 'busy'
    mark(now)
    workspace.update(pane.key, { prefill: text, prefillSubmit: true, prefillNow: true })
    return 'sent'
  }

  return { sent, planOf, isSent, pick, sendText }
})
