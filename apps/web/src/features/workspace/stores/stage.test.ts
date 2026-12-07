import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { nextTick } from 'vue'
import { COUNT_KEY, MODE_KEY, PAIR_KEY } from '../lib/stage'
import { useStageStore } from './stage'
import { useWorkspaceStore } from './workspace'

function seed(): string[] {
  const ws = useWorkspaceStore()
  const a = ws.openBrowser('http://localhost:5173/')
  const b = ws.openBrowser('http://localhost:5174/')
  const c = ws.openBrowser('http://localhost:5175/')
  return [a.key, b.key, c.key]
}

describe('stage store', () => {
  beforeEach(() => {
    localStorage.clear()
    sessionStorage.clear()
    setActivePinia(createPinia())
  })

  it('starts in stage mode with one pane', () => {
    const stage = useStageStore()
    expect(stage.mode).toBe('stage')
    expect(stage.count).toBe(1)
  })

  it('restores the saved mode and count', () => {
    localStorage.setItem(MODE_KEY, 'grid')
    localStorage.setItem(COUNT_KEY, '2')
    const stage = useStageStore()
    expect(stage.mode).toBe('grid')
    expect(stage.count).toBe(2)
  })

  it('persists mode, count and pair', async () => {
    const [a, b] = seed()
    const stage = useStageStore()
    useWorkspaceStore().activate(a!)
    stage.openSide(b!)
    await nextTick()
    expect(localStorage.getItem(COUNT_KEY)).toBe('2')
    expect(JSON.parse(sessionStorage.getItem(PAIR_KEY)!)).toEqual({ left: a, right: b })
    stage.setMode('grid')
    await nextTick()
    expect(localStorage.getItem(MODE_KEY)).toBe('grid')
  })

  it('keeps the pair while toggling grid and back', async () => {
    const [a, b] = seed()
    const ws = useWorkspaceStore()
    const stage = useStageStore()
    ws.activate(a!)
    stage.openSide(b!)
    for (let i = 0; i < 3; i++) {
      stage.setMode('grid')
      stage.setMode('stage')
    }
    await nextTick()
    expect(stage.pair).toEqual({ left: a, right: b })
    expect(stage.count).toBe(2)
  })

  it('picks a recent pane for two-pane mode and follows the active pane', async () => {
    const [a, b, c] = seed()
    const ws = useWorkspaceStore()
    const stage = useStageStore()
    ws.activate(a!)
    const at: Record<string, number> = { [a!]: 300, [b!]: 200, [c!]: 100 }
    for (const p of ws.panes) p.focusedAt = at[p.key]
    stage.setCount(2)
    expect(stage.pair).toEqual({ left: a, right: b })
    ws.activate(c!)
    await nextTick()
    expect(stage.pair).toEqual({ left: c, right: b })
    ws.activate(b!)
    await nextTick()
    expect(stage.pair).toEqual({ left: c, right: b })
  })

  it('ignores an unknown pane for open beside', () => {
    seed()
    const stage = useStageStore()
    stage.openSide('nope')
    expect(stage.count).toBe(1)
  })

  it('prunes a closed pane from the pair', async () => {
    const [a, b] = seed()
    const stage = useStageStore()
    const ws = useWorkspaceStore()
    ws.activate(a!)
    stage.openSide(b!)
    await nextTick()
    expect(stage.pair.right).toBe(b)
    ws.closeTab(ws.tabOf(b!)!.key)
    await nextTick()
    expect(stage.pair.right).toBeNull()
  })
})
