import { describe, expect, it } from 'vitest'
import { isFinishedRow, probeTargets, splitFinished, type FinishedCandidate } from './finishedRows'
import type { RailState } from './railModel'

const row = (state: RailState, over: Partial<FinishedCandidate> = {}): FinishedCandidate => ({ state, dir: '/w/app', branch: 'feat/a', ...over })
const yes = () => true
const no = () => false
const unknown = () => undefined

describe('isFinishedRow', () => {
  it('idle and done rows with a merged branch are finished', () => {
    expect(isFinishedRow(row('idle'), yes)).toBe(true)
    expect(isFinishedRow(row('done'), yes)).toBe(true)
  })
  it('unknown merge state keeps the row', () => {
    expect(isFinishedRow(row('idle'), unknown)).toBe(false)
    expect(isFinishedRow(row('idle'), no)).toBe(false)
  })
  it('rows that wait for the owner, fail or run are never finished', () => {
    for (const s of ['asked', 'failed', 'working', 'subagents', 'starting', 'ended', 'parked'] as const) expect(isFinishedRow(row(s), yes)).toBe(false)
  })
  it('a focused row is never finished', () => {
    expect(isFinishedRow(row('idle', { focused: true }), yes)).toBe(false)
  })
  it('needs a dir and a branch', () => {
    expect(isFinishedRow(row('idle', { branch: null }), yes)).toBe(false)
    expect(isFinishedRow(row('idle', { dir: undefined }), yes)).toBe(false)
  })
  it('passes dir and branch to the lookup', () => {
    const seen: string[] = []
    isFinishedRow(row('idle'), (d, b) => (seen.push(d, b), true))
    expect(seen).toEqual(['/w/app', 'feat/a'])
  })
})

describe('splitFinished', () => {
  const rows = [row('idle'), row('asked'), row('done', { branch: 'feat/b' })]
  it('splits by merged lookup, keeping order', () => {
    const { live, finished } = splitFinished(rows, (_d, b) => b === 'feat/b', true)
    expect(finished).toEqual([rows[2]])
    expect(live).toEqual([rows[0], rows[1]])
  })
  it('keep predicate holds a row live', () => {
    const { live, finished } = splitFinished(rows, () => true, true, (r) => r === rows[0])
    expect(live).toContain(rows[0])
    expect(finished).not.toContain(rows[0])
  })
  it('switch off keeps everything live', () => {
    const { live, finished } = splitFinished(rows, yes, false)
    expect(live).toHaveLength(3)
    expect(finished).toEqual([])
  })
  it('a session that works again leaves the group', () => {
    const was = splitFinished([row('idle')], yes, true)
    const now = splitFinished([row('working')], yes, true)
    expect(was.finished).toHaveLength(1)
    expect(now.finished).toHaveLength(0)
  })
})

describe('probeTargets', () => {
  it('only worktree rows with branch, deduped', () => {
    const list = [
      { ...row('idle'), worktree: true },
      { ...row('working'), worktree: true },
      { ...row('idle', { dir: '/w/main' }), worktree: false },
      { ...row('idle', { branch: null }), worktree: true },
    ]
    expect(probeTargets(list)).toEqual([{ dir: '/w/app', branch: 'feat/a' }])
  })
})
