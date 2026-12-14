import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { mount, type VueWrapper } from '@vue/test-utils'
import { nextTick } from 'vue'
import { i18n } from '../../../i18n'
import { PtyConnection } from '../lib/ptyClient'
import SleepCard from '../components/SleepCard.vue'
import { useSleepStore } from './sleep'
import { useWorkspaceStore } from './workspace'

function setup() {
  const ws = useWorkspaceStore()
  const sleep = useSleepStore()
  const pane = ws.open('claude', 'C:\\repo')
  ws.update(pane.key, { state: 'running', sessionId: 'sid-1' })
  sleep.sleep([pane.key], () => 10)
  return { ws, sleep, key: pane.key }
}

describe('requests to a sleeping pane', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('insertInto wakes the pane and delivers once after remount', () => {
    const { ws, sleep, key } = setup()
    ws.insertInto(key, 'hello')
    expect(sleep.isAsleep(key)).toBe(false)
    expect(ws.insertRequest).toBeNull()
    ws.deliverDeferred(key)
    expect(ws.insertRequest).toMatchObject({ paneKey: key, text: 'hello' })
    ws.insertRequest = null
    ws.deliverDeferred(key)
    expect(ws.insertRequest).toBeNull()
  })

  it('insertImage and requestRestart are deferred the same way', () => {
    const { ws, sleep, key } = setup()
    ws.insertImage(key)
    ws.requestRestart(key)
    expect(sleep.isAsleep(key)).toBe(false)
    expect(ws.insertRequest).toBeNull()
    expect(ws.restartRequest).toBeNull()
    ws.deliverDeferred(key)
    expect(ws.insertRequest).toMatchObject({ paneKey: key, image: true })
    expect(ws.restartRequest).toMatchObject({ paneKey: key })
  })

  it('an awake pane gets the request immediately', () => {
    const ws = useWorkspaceStore()
    const pane = ws.open('claude', 'C:\\repo')
    ws.insertInto(pane.key, 'now')
    expect(ws.insertRequest).toMatchObject({ text: 'now' })
  })

  it('typeKeys and sendPrompt wake the pane and keep the field for the remounted pane', () => {
    const { ws, sleep, key } = setup()
    const typed = ws.typeKeys({ project: 'C:\\repo', nested: [], pane: key }, '1')
    expect(typeof typed).toBe('object')
    expect(sleep.isAsleep(key)).toBe(false)
    expect(ws.panes.find((p) => p.key === key)?.typeKeys).toBe('1')
    sleep.sleep([key], () => 1)
    ws.sendPrompt({ project: 'C:\\repo', nested: [], pane: key }, 'go')
    expect(sleep.isAsleep(key)).toBe(false)
    expect(ws.panes.find((p) => p.key === key)?.prefill).toBe('go')
  })

  it('closing a pane drops its sleep state and deferred requests', async () => {
    const { ws, sleep, key } = setup()
    await nextTick()
    sleep.trim([key])
    ws.insertInto(key, 'x')
    sleep.sleep([key], () => 1)
    ws.requestRestart(key)
    sleep.sleep([key], () => 1)
    ws.remove(key)
    await nextTick()
    expect(sleep.isAsleep(key)).toBe(false)
    expect(sleep.isLean(key)).toBe(false)
    expect(sleep.takeDeferred(key)).toBeUndefined()
  })
})

describe('SleepCard kill', () => {
  let w: VueWrapper | null = null
  let kill: ReturnType<typeof vi.spyOn>
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
    kill = vi.spyOn(PtyConnection, 'killById').mockResolvedValue()
  })
  afterEach(() => {
    w?.unmount()
    w = null
    kill.mockRestore()
  })

  const mountCard = (pane: object): VueWrapper => mount(SleepCard, { props: { pane } as never, global: { plugins: [i18n] } })

  it('does not kill on wake or when the view unmounts while the pane is still open', () => {
    const { ws, sleep, key } = setup()
    const pane = ws.panes.find((p) => p.key === key)!
    w = mountCard(pane)
    sleep.wake([key])
    w.unmount()
    w = null
    expect(kill).not.toHaveBeenCalled()
  })

  it('kills the PTY exactly once when the sleeping pane is closed', async () => {
    const { ws, key } = setup()
    const pane = ws.panes.find((p) => p.key === key)!
    w = mountCard(pane)
    ws.remove(key)
    w.unmount()
    w = null
    await nextTick()
    expect(kill).toHaveBeenCalledTimes(1)
    expect(kill).toHaveBeenCalledWith('sid-1')
  })
})
