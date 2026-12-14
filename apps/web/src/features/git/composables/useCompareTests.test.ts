import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { nextTick } from 'vue'
import { registerSnapshot } from '../../workspace/lib/paneSnapshots'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { useCompareTests } from './useCompareTests'

const flush = async () => {
  for (let i = 0; i < 5; i++) await nextTick()
}

describe('useCompareTests', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
    vi.useFakeTimers()
  })
  afterEach(() => vi.useRealTimers())

  it('opens one shell per worktree and maps exit codes, with a masked log', async () => {
    const ws = useWorkspaceStore()
    const tests = useCompareTests()
    tests.run([{ key: 'a', dir: '/r/wt-a' }, { key: 'b', dir: '/r/wt-b' }], 'npm test', 10)
    await flush()
    const shells = ws.panes.filter((p) => p.pendingCommand === 'npm test')
    expect(shells.map((p) => p.cwd)).toEqual(['/r/wt-a', '/r/wt-b'])
    expect(tests.running.value).toBe(true)
    registerSnapshot(shells[1]!.key, () => ['FAIL x.test.ts', 'TOKEN=abcd1234secretvalue', ''])
    ws.update(shells[0]!.key, { shellLast: { code: 0, ms: 1200, command: 'npm test' } })
    ws.update(shells[1]!.key, { shellLast: { code: 1, ms: 900, command: 'npm test' } })
    await flush()
    expect(tests.results.value.a).toMatchObject({ state: 'pass', code: 0, ms: 1200 })
    expect(tests.results.value.b).toMatchObject({ state: 'fail', code: 1, ms: 900 })
    expect(tests.results.value.b!.log).toContain('FAIL x.test.ts')
    expect(tests.results.value.b!.log).not.toContain('abcd1234secretvalue')
    expect(tests.running.value).toBe(false)
  })

  it('timeout and stop send Ctrl+C to the test shell and settle', async () => {
    const ws = useWorkspaceStore()
    const tests = useCompareTests()
    tests.run([{ key: 'a', dir: '/r/wt-a' }, { key: 'b', dir: '/r/wt-b' }], 'npm test', 5)
    await flush()
    const [sa, sb] = ws.panes.filter((p) => p.pendingCommand === 'npm test')
    tests.stop('a')
    await flush()
    expect(ws.panes.find((p) => p.key === sa!.key)?.typeKeys).toBe('\u0003')
    expect(tests.results.value.a?.state).toBe('stopped')
    expect(tests.results.value.b?.state).toBe('running')
    vi.advanceTimersByTime(5 * 60_000)
    await flush()
    expect(ws.panes.find((p) => p.key === sb!.key)?.typeKeys).toBe('\u0003')
    expect(tests.results.value.b?.state).toBe('timeout')
  })

  it('an empty command does nothing, a closed shell gives no result', async () => {
    const ws = useWorkspaceStore()
    const tests = useCompareTests()
    tests.run([{ key: 'a', dir: '/r/wt-a' }], '  \n ', 5)
    expect(ws.panes).toHaveLength(0)
    tests.run([{ key: 'a', dir: '/r/wt-a' }], 'npm test', 5)
    await flush()
    ws.update(ws.panes[0]!.key, { state: 'exited' })
    await flush()
    expect(tests.results.value.a?.state).toBe('lost')
  })
})
