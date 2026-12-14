import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { computed } from 'vue'
import type { RemoteStatus } from '@ccm/shared'
import { i18n } from '../../../i18n'
import { useRemoteStore } from '../stores/remote'

const api = vi.hoisted(() => ({ guestList: vi.fn(), guestCreate: vi.fn(), guestRevoke: vi.fn() }))
vi.mock('../lib/remoteGuest', async (orig) => ({ ...(await orig<typeof import('../lib/remoteGuest')>()), ...api }))
vi.mock('../composables/useShareablePanes', () => ({
  useShareablePanes: () =>
    computed(() => [
      {
        key: 't1',
        name: 'Web',
        tree: { pane: 'a' },
        panes: [
          { key: 'a', kind: 'term', agent: 'claude', title: 'Claude main', state: 'x', rail: 'idle', subagents: 0, dirty: false, busy: false },
          { key: 'b', kind: 'term', preset: 'shell', agent: 'shell', title: 'shell', state: 'x', rail: 'idle', subagents: 0, dirty: false, busy: false },
        ],
      },
    ]),
}))

import RemoteShareView from './RemoteShareView.vue'

let w: VueWrapper | null = null

const link = (id: string, extra = {}) => ({ id, panes: ['a'], exp: Math.floor(Date.now() / 1000) + 3600, created: 1, used: false, live: false, ...extra })

function mountView(status: Partial<RemoteStatus> = {}): VueWrapper {
  const remote = useRemoteStore()
  remote.status = { enabled: true, listening: true, addresses: [], port: 1, relay: 'online', keepAwake: false, devices: [], relayUrl: 'https://r.example', ...status } as RemoteStatus
  w = mount(RemoteShareView, { attachTo: document.body, global: { plugins: [i18n] } })
  return w
}

beforeEach(() => {
  setActivePinia(createPinia())
  i18n.global.locale.value = 'en'
  api.guestList.mockResolvedValue({ ok: true, links: [] })
})
afterEach(() => {
  w?.unmount()
  w = null
  vi.clearAllMocks()
})

describe('RemoteShareView', () => {
  it('creates a link, shows the url once and drops it on Done', async () => {
    api.guestCreate.mockResolvedValue({ ok: true, id: 'n1', url: 'https://r.example/app/g#secret', exp: 1, links: [link('n1')] })
    const v = mountView()
    await flushPromises()
    expect(v.get('[data-share-create]').attributes('disabled')).toBeDefined()
    await v.get('[data-share-pane="a"]').setValue(true)
    await v.get('[data-share-ttl-value="7200"]').trigger('click')
    await v.get('[data-share-create]').trigger('click')
    await flushPromises()
    expect(api.guestCreate).toHaveBeenCalledWith(['a'], 7200)
    expect(v.get<HTMLInputElement>('[data-share-url]').element.value).toBe('https://r.example/app/g#secret')
    expect(v.findAll('[data-share-link]')).toHaveLength(1)
    await v.get('[data-share-dismiss]').trigger('click')
    expect(v.find('[data-share-url]').exists()).toBe(false)
    expect(v.html()).not.toContain('secret')
  })

  it('asks before revoking, then calls the IPC', async () => {
    api.guestList.mockResolvedValue({ ok: true, links: [link('n1')] })
    api.guestRevoke.mockResolvedValue({ ok: true, links: [] })
    const v = mountView()
    await flushPromises()
    await v.get('[data-share-revoke]').trigger('click')
    expect(api.guestRevoke).not.toHaveBeenCalled()
    await v.get('[data-share-revoke-yes]').trigger('click')
    await flushPromises()
    expect(api.guestRevoke).toHaveBeenCalledWith('n1')
    expect(v.find('[data-share-link]').exists()).toBe(false)
  })

  it('maps no_relay to the setup message', async () => {
    api.guestCreate.mockResolvedValue({ ok: false, error: 'no_relay', links: [] })
    const v = mountView()
    await flushPromises()
    await v.get('[data-share-pane="b"]').setValue(true)
    await v.get('[data-share-create]').trigger('click')
    await flushPromises()
    expect(v.get('[data-share-error]').text()).toContain('Needs the relay')
  })

  it('disables create and explains when there is no relay', async () => {
    const v = mountView({ relayUrl: undefined, relay: 'off' })
    await flushPromises()
    await v.get('[data-share-pane="a"]').setValue(true)
    expect(v.get('[data-share-create]').attributes('disabled')).toBeDefined()
    expect(v.get('[data-share-blocker]').text()).toContain('relay')
  })

  it('reloads the list when guestRev changes', async () => {
    const v = mountView({ guestRev: 1 })
    await flushPromises()
    expect(api.guestList).toHaveBeenCalledTimes(1)
    api.guestList.mockResolvedValue({ ok: true, links: [link('n2', { live: true, used: true })] })
    const remote = useRemoteStore()
    remote.status = { ...remote.status!, guestRev: 2 }
    await flushPromises()
    expect(api.guestList).toHaveBeenCalledTimes(2)
    expect(v.get('[data-share-state-chip]').text()).toContain('Viewing now')
  })
})
