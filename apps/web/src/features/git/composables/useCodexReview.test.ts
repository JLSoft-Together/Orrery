import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { CODEX_REVIEW_COMMAND, useCodexReview } from './useCodexReview'

describe('useCodexReview', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('opens a shell pane in the repo and queues the review command', () => {
    const ws = useWorkspaceStore()
    ws.panes.splice(0, ws.panes.length)
    expect(useCodexReview().start('F:/work/proj')).toBe(true)
    const pane = ws.panes.at(-1)!
    expect(pane.preset).toBe('shell')
    expect(pane.cwd).toBe('F:/work/proj')
    expect(pane.typeKeys).toBe(`${CODEX_REVIEW_COMMAND}\r`)
  })
})
