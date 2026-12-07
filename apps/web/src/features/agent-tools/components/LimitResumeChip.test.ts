import { afterEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { mount, type VueWrapper } from '@vue/test-utils'
import { i18n } from '../../../i18n'

const h = vi.hoisted(() => ({
  continueWith: vi.fn((..._a: unknown[]) => true),
  cancel: vi.fn(),
  target: { value: null as unknown },
  choices: { value: true },
}))

vi.mock('@features/accounts', async () => {
  const { computed } = await import('vue')
  return {
    usePaneAccount: () => ({
      choices: computed(() => h.choices.value),
      target: computed(() => h.target.value),
      continueWith: h.continueWith,
    }),
  }
})
vi.mock('../../workspace/stores/workspace', () => ({ useWorkspaceStore: () => ({ panes: [] }) }))
vi.mock('../stores/resumeSchedule', () => ({
  useResumeScheduleStore: () => ({ get: () => undefined, cancel: h.cancel, defaultText: () => 'continue', label: () => '14:30', schedule: vi.fn() }),
}))

import LimitResumeChip from './LimitResumeChip.vue'

let w: VueWrapper | undefined
const hit = { at: new Date().toISOString(), resetsAt: new Date(Date.now() + 3_600_000).toISOString() }

async function open(): Promise<void> {
  w = mount(LimitResumeChip, { props: { paneKey: 'p1', hit }, global: { plugins: [i18n] }, attachTo: document.body })
  await w.get('button').trigger('click')
  await nextTick()
  await nextTick()
}

afterEach(() => {
  w?.unmount()
  w = undefined
  h.continueWith.mockClear()
  h.cancel.mockClear()
  h.choices.value = true
  h.target.value = null
  document.body.innerHTML = ''
})

describe('LimitResumeChip account button', () => {
  it('has a main button that continues with the target account and cancels the schedule first', async () => {
    h.target.value = { id: 'a1', email: 'b@x.io', loggedIn: true, homeKey: 'a1', plan: null }
    await open()
    const btn = document.querySelector<HTMLButtonElement>('[data-limit-continue]')!
    expect(btn.textContent).toContain('b@x.io')
    expect(document.activeElement).toBe(btn)
    btn.click()
    expect(h.continueWith).toHaveBeenCalledTimes(1)
    const [id, opts] = h.continueWith.mock.calls[0] as [string, { text: string; onReady: () => void }]
    expect(id).toBe('a1')
    expect(opts.text).toBe('continue')
    opts.onReady()
    expect(h.cancel).toHaveBeenCalledWith('p1')
    await nextTick()
    expect(document.querySelector('[data-limit-resume-pop]')).toBeNull()
  })

  it('without a target it is aria-disabled with the reason, and clicking does nothing', async () => {
    await open()
    const btn = document.querySelector<HTMLButtonElement>('[data-limit-continue]')!
    expect(btn.getAttribute('aria-disabled')).toBe('true')
    expect(document.querySelector('[data-limit-none]')).not.toBeNull()
    btn.click()
    expect(h.continueWith).not.toHaveBeenCalled()
  })

  it('is absent when the pane has only one account', async () => {
    h.choices.value = false
    await open()
    expect(document.querySelector('[data-limit-continue]')).toBeNull()
    expect(document.querySelector('[data-limit-resume-pop]')).not.toBeNull()
  })

  it('Esc closes and returns focus to the chip', async () => {
    h.target.value = { id: 'a1', email: 'b@x.io', loggedIn: true, homeKey: 'a1', plan: null }
    await open()
    document.querySelector('[data-limit-resume-pop]')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await nextTick()
    expect(document.querySelector('[data-limit-resume-pop]')).toBeNull()
    expect(document.activeElement).toBe(w!.get('button').element)
  })

  it('Tab wraps inside the popover', async () => {
    h.target.value = { id: 'a1', email: 'b@x.io', loggedIn: true, homeKey: 'a1', plan: null }
    await open()
    const pop = document.querySelector('[data-limit-resume-pop]')!
    const items = [...pop.querySelectorAll<HTMLElement>('button:not(:disabled), input:not(:disabled)')]
    items[items.length - 1]!.focus()
    pop.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true }))
    expect(document.activeElement).toBe(items[0])
    items[0]!.focus()
    pop.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true }))
    expect(document.activeElement).toBe(items[items.length - 1])
  })

  it('closes on resize and when focus leaves the popover', async () => {
    h.target.value = { id: 'a1', email: 'b@x.io', loggedIn: true, homeKey: 'a1', plan: null }
    await open()
    window.dispatchEvent(new Event('resize'))
    await nextTick()
    expect(document.querySelector('[data-limit-resume-pop]')).toBeNull()
    await w!.get('button').trigger('click')
    await nextTick()
    const outside = document.createElement('button')
    document.body.appendChild(outside)
    document.querySelector('[data-limit-resume-pop]')!.dispatchEvent(new FocusEvent('focusout', { relatedTarget: outside, bubbles: true }))
    await nextTick()
    expect(document.querySelector('[data-limit-resume-pop]')).toBeNull()
  })
})
