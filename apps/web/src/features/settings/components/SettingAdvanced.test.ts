import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import SettingAdvanced from './SettingAdvanced.vue'

function build(page: string) {
  return mount(SettingAdvanced, {
    props: { page, title: 'Advanced' },
    attrs: { 'data-notify-more': '' },
    slots: { default: '<span data-inside>x</span>' },
    attachTo: document.body,
  })
}

describe('SettingAdvanced', () => {
  beforeEach(() => localStorage.clear())
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('starts closed, links the button to the body and keeps the E2E attribute on the button', () => {
    const w = build('notify')
    const btn = w.get('button')
    expect(btn.attributes('aria-expanded')).toBe('false')
    expect(btn.attributes('data-notify-more')).toBeDefined()
    expect(btn.classes()).toContain('ccm-focus')
    const body = w.get('[data-advanced-body]')
    expect(btn.attributes('aria-controls')).toBe(body.attributes('id'))
    expect((body.element as HTMLElement).style.display).toBe('none')
    w.unmount()
  })

  it('opens on click and remembers the state per page', async () => {
    const w = build('remote')
    await w.get('button').trigger('click')
    expect(w.get('button').attributes('aria-expanded')).toBe('true')
    expect((w.get('[data-advanced-body]').element as HTMLElement).style.display).not.toBe('none')
    w.unmount()

    const again = build('remote')
    expect(again.get('button').attributes('aria-expanded')).toBe('true')
    again.unmount()

    const other = build('general')
    expect(other.get('button').attributes('aria-expanded')).toBe('false')
    other.unmount()
  })
})
