import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { MachineData } from './machineData'
import { linkState } from './linkRules'
import { WorkspaceWatch } from './wsWatch'

beforeEach(() => {
  vi.useFakeTimers()
})

afterEach(() => {
  vi.useRealTimers()
})

describe('WorkspaceWatch', () => {
  it('asks again on each step until the workspace arrives', async () => {
    let asks = 0
    const watch = new WorkspaceWatch(async () => {
      asks++
    }, [100, 200, 400])
    watch.start()
    await vi.advanceTimersByTimeAsync(99)
    expect(asks).toBe(0)
    await vi.advanceTimersByTimeAsync(1)
    expect(asks).toBe(1)
    await vi.advanceTimersByTimeAsync(200)
    expect(asks).toBe(2)
    watch.received()
    await vi.advanceTimersByTimeAsync(1000)
    expect(asks).toBe(2)
  })

  it('keeps going after a failed ask and stops at the last step', async () => {
    let asks = 0
    const watch = new WorkspaceWatch(async () => {
      asks++
      throw new Error('offline')
    }, [10, 10])
    watch.start()
    await vi.advanceTimersByTimeAsync(1000)
    expect(asks).toBe(2)
  })

  it('does not ask when the workspace came before start, and stop resets', async () => {
    let asks = 0
    const watch = new WorkspaceWatch(async () => {
      asks++
    }, [10])
    watch.received()
    watch.start()
    await vi.advanceTimersByTimeAsync(100)
    expect(asks).toBe(0)
    watch.stop()
    watch.start()
    await vi.advanceTimersByTimeAsync(100)
    expect(asks).toBe(1)
  })
})

describe('MachineData asks for the workspace when the desktop sends none', () => {
  it('sends ws.get after hello and stops once ws.snapshot lands', async () => {
    const calls: string[] = []
    const data = new MachineData({
      machineId: 'm1',
      wsWaitMs: [50, 50, 50],
      commander: async (type) => {
        calls.push(type)
        return {}
      },
    })
    data.onLink(linkState('handshaking', { route: 'relay' }))
    data.handleEvent({ t: 'hello', name: 'Desk' })
    await vi.advanceTimersByTimeAsync(50)
    expect(calls).toEqual(['ws.get'])
    data.handleEvent({ t: 'ws.snapshot', rev: 3, tabs: [] })
    await vi.advanceTimersByTimeAsync(500)
    expect(calls).toEqual(['ws.get'])
    expect(data.view.workspace?.tabs).toEqual([])
    data.dispose()
  })

  it('stays quiet when ws.snapshot came with the hello, and stops when the link drops', async () => {
    const calls: string[] = []
    const data = new MachineData({
      machineId: 'm1',
      wsWaitMs: [50],
      commander: async (type) => {
        calls.push(type)
        return {}
      },
    })
    data.onLink(linkState('handshaking', { route: 'relay' }))
    data.handleEvent({ t: 'ws.snapshot', rev: 1, tabs: [] })
    data.handleEvent({ t: 'hello' })
    await vi.advanceTimersByTimeAsync(200)
    expect(calls).toEqual([])
    data.onLink(linkState('reconnecting', { route: 'relay' }))
    data.handleEvent({ t: 'hello' })
    data.onLink(linkState('reconnecting', { route: 'relay', attempt: 2 }))
    await vi.advanceTimersByTimeAsync(200)
    expect(calls).toEqual([])
    data.dispose()
  })
})
