import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import en from '../../../i18n/en'
import vi_ from '../../../i18n/vi'
import v117 from '../i18n/click-menu-v117'
import { parseTermMenu } from '../lib/termMenu'
import { inboxAnswerPlan } from '../lib/inboxAnswer'
import type { InboxItem } from '../lib/inbox'

const { default: InboxPanel } = await import('./InboxPanel.vue')
const { useMenuQueueStore } = await import('../stores/menuQueue')
const { useInboxAnswerStore } = await import('../stores/inboxAnswer')
const { useInboxStore } = await import('../stores/inbox')
const { useWorkspaceStore } = await import('../../workspace/stores/workspace')

const DIR = join(__dirname, '..', 'lib', '__fixtures__', 'term-menu')
const load = (name: string) => parseTermMenu(readFileSync(join(DIR, name), 'utf8').replace(/\n$/, '').split('\n'))!
const ask = load('claude-ask-single.txt')
const permission = load('claude-permission.txt')
const multi = load('claude-ask-multi.txt')
const i18n = createI18n({ legacy: false, locale: 'en', messages: { en: { ...en, ...v117.en }, vi: { ...vi_, ...v117.vi } } })
const anchor = { left: 0, right: 400, top: 0, bottom: 20, width: 400, height: 20, x: 0, y: 0, toJSON: () => ({}) } as DOMRect

const item = (over: Partial<InboxItem>): InboxItem => ({ id: 'x', reason: 'menu', paneKey: 'a', stamp: 's', ...over })

describe('inboxAnswerPlan', () => {
  it('maps a menu to numbered options with the first as primary', () => {
    const plan = inboxAnswerPlan(item({}), { menu: permission, question: 'Q?' }, true)
    expect(plan?.kind).toBe('options')
    if (plan?.kind !== 'options') return
    expect(plan.options.map((o) => o.index)).toEqual(permission.items.map((i) => i.index))
    expect(plan.options.map((o) => o.primary)).toEqual(permission.items.map((_, i) => i === 0))
  })

  it('has no buttons for a multi select, a closed pane or a menu with more than 3 choices', () => {
    expect(inboxAnswerPlan(item({}), { menu: multi, question: 'Q?' }, true)).toBeNull()
    expect(inboxAnswerPlan(item({}), { menu: ask, question: 'Q?' }, false)).toBeNull()
    expect(inboxAnswerPlan(item({ paneKey: undefined }), { menu: ask, question: 'Q?' }, true)).toBeNull()
  })

  it('offers a text box for an open question and nothing for a bare permission', () => {
    expect(inboxAnswerPlan(item({ reason: 'question' }), null, true)?.kind).toBe('text')
    expect(inboxAnswerPlan(item({ reason: 'question' }), { menu: ask, question: 'Q?' }, true)).toBeNull()
    expect(inboxAnswerPlan(item({ reason: 'permission' }), null, true)).toBeNull()
  })
})

describe('Inbox answer row', () => {
  beforeEach(() => {
    localStorage.clear()
    setActivePinia(createPinia())
  })
  afterEach(() => (document.body.innerHTML = ''))

  async function open(menu = permission) {
    const q = useMenuQueueStore()
    const ws = useWorkspaceStore()
    ws.panes.push({ key: 'a', preset: 'claude', state: 'running' })
    q.report('a', { menu, question: 'Allow?' }, 1)
    const picked: string[] = []
    q.register('a', async (i) => void picked.push(`${i.index}:${i.label}`))
    const w = mount(InboxPanel, { props: { anchor }, global: { plugins: [i18n] }, attachTo: document.body })
    await nextTick()
    return { q, ws, w, picked }
  }

  it('sends only the chosen option and ignores a second click until the menu changes', async () => {
    const { q, w, picked } = await open()
    const buttons = [...document.querySelectorAll<HTMLButtonElement>('[data-inbox-answer-option]')]
    expect(buttons.length).toBe(permission.items.length)
    buttons[0]!.click()
    await nextTick()
    buttons[0]!.click()
    await nextTick()
    expect(picked).toEqual([`${permission.items[0]!.index}:${permission.items[0]!.label}`])
    expect(document.querySelector('[data-inbox-answer-sent]')).not.toBeNull()
    expect(buttons.every((b) => b.disabled)).toBe(true)
    q.report('a', { menu: ask, question: 'Next?' }, 5)
    await nextTick()
    expect([...document.querySelectorAll<HTMLButtonElement>('[data-inbox-answer-option]')].every((b) => !b.disabled)).toBe(true)
    w.unmount()
  })

  it('refuses a stale click after the menu changed under the row', async () => {
    const { q, w, picked } = await open()
    const stale = useInboxStore().items[0]!
    const plan = useInboxAnswerStore().planOf(stale)
    expect(plan?.kind).toBe('options')
    if (plan?.kind !== 'options') return
    q.report('a', { menu: ask, question: 'Other?' }, 9)
    await nextTick()
    expect(await useInboxAnswerStore().pick(stale, plan.sig, plan.options[0]!.index)).toBe('changed')
    expect(picked).toEqual([])
    w.unmount()
  })

  it('reports gone when the pane closed', async () => {
    const { ws, w, picked } = await open()
    const row = useInboxStore().items[0]!
    const plan = useInboxAnswerStore().planOf(row)
    if (plan?.kind !== 'options') throw new Error('no plan')
    ws.panes.splice(0, ws.panes.length)
    expect(await useInboxAnswerStore().pick(row, plan.sig, plan.options[0]!.index)).not.toBe('sent')
    expect(picked).toEqual([])
    w.unmount()
  })

  it('submits typed text only on Send or Enter and refuses a busy pane', async () => {
    const ws = useWorkspaceStore()
    ws.panes.push({ key: 'a', preset: 'claude', state: 'running', attention: 'waiting' })
    const w = mount(InboxPanel, { props: { anchor }, global: { plugins: [i18n] }, attachTo: document.body })
    await nextTick()
    const field = document.querySelector<HTMLInputElement>('[data-inbox-answer-text]')!
    const send = document.querySelector<HTMLButtonElement>('[data-inbox-answer-send]')!
    expect(send.disabled).toBe(true)
    field.value = 'port 3000'
    field.dispatchEvent(new Event('input'))
    await nextTick()
    expect(ws.panes[0]!.prefill).toBeUndefined()
    field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
    await nextTick()
    expect(ws.panes[0]).toMatchObject({ prefill: 'port 3000', prefillSubmit: true, prefillNow: true })
    expect(document.querySelector('[data-inbox-answer-sent]')).not.toBeNull()
    w.unmount()
  })

  it('does not overwrite a pending prompt', async () => {
    const ws = useWorkspaceStore()
    ws.panes.push({ key: 'a', preset: 'claude', state: 'running', attention: 'waiting', prefill: 'draft' })
    const row = useInboxStore().items[0]!
    expect(useInboxAnswerStore().sendText(row, 'hello')).toBe('busy')
    expect(ws.panes[0]!.prefill).toBe('draft')
  })
})
