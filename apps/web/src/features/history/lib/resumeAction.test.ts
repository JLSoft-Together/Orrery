import { describe, expect, it } from 'vitest'
import { filterSessions, resumeState } from './resumeAction'

const ID = '123e4567-e89b-12d3-a456-426614174000'
const base = { hasTerminals: true, sessionId: ID, cwd: 'F:/p', runningElsewhere: false, hasOpenPane: false }

describe('resumeState', () => {
  it('is free to resume when nothing blocks', () => {
    expect(resumeState(base)).toEqual({ reason: null, action: null })
  })
  it('offers Choose folder when the folder is missing', () => {
    expect(resumeState({ ...base, cwd: undefined })).toEqual({ reason: 'noFolder', action: 'chooseFolder' })
  })
  it('offers Go to pane when running in a known pane', () => {
    expect(resumeState({ ...base, runningElsewhere: true, paneKey: 'p1' })).toEqual({ reason: 'running', action: 'goToPane' })
  })
  it('has no action when running but no pane is known', () => {
    expect(resumeState({ ...base, runningElsewhere: true })).toEqual({ reason: 'running', action: null })
  })
  it('does not block when an open pane already exists', () => {
    expect(resumeState({ ...base, runningElsewhere: true, hasOpenPane: true }).reason).toBeNull()
  })
  it('blocks without terminals or a valid id and gives no action', () => {
    expect(resumeState({ ...base, hasTerminals: false })).toEqual({ reason: 'noTerminals', action: null })
    expect(resumeState({ ...base, sessionId: 'x' })).toEqual({ reason: 'noId', action: null })
  })
})

describe('filterSessions', () => {
  const rows = [
    { title: 'Refactor quota', cwd: 'F:/orrery', gitBranch: 'main' },
    { title: 'Fix tabs', cwd: 'F:/launcher', model: 'opus' },
  ]
  it('returns all rows for an empty query', () => {
    expect(filterSessions(rows, '  ')).toHaveLength(2)
  })
  it('matches every token across fields', () => {
    expect(filterSessions(rows, 'QUOTA orrery')).toHaveLength(1)
    expect(filterSessions(rows, 'opus tabs')).toHaveLength(1)
  })
  it('returns nothing when no row matches', () => {
    expect(filterSessions(rows, 'zzz')).toHaveLength(0)
  })
})
