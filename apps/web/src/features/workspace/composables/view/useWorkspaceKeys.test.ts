import { describe, expect, it } from 'vitest'
import { stageNeighbour } from './useWorkspaceKeys'

describe('stageNeighbour', () => {
  it('moves between the two staged panes only', () => {
    expect(stageNeighbour(['a', 'b'], 'a', 'right')).toBe('b')
    expect(stageNeighbour(['a', 'b'], 'b', 'left')).toBe('a')
    expect(stageNeighbour(['a', 'b'], 'a', 'left')).toBeNull()
    expect(stageNeighbour(['a', 'b'], 'b', 'right')).toBeNull()
    expect(stageNeighbour(['a', 'b'], 'a', 'up')).toBeNull()
  })

  it('does nothing with one pane or an unstaged active key', () => {
    expect(stageNeighbour(['a'], 'a', 'right')).toBeNull()
    expect(stageNeighbour(['a', 'b'], 'z', 'right')).toBeNull()
    expect(stageNeighbour(['a', 'b'], null, 'right')).toBeNull()
  })
})
