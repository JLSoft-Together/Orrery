import { describe, expect, it } from 'vitest'
import { allDone, doneMap, groupByJob, newlyDone } from './jobGroups'

type P = { id: string; job?: string; done: boolean }
const p = (id: string, job: string | undefined, done: boolean): P => ({ id, job, done })
const isDone = (x: P): boolean => x.done

describe('groupByJob', () => {
  it('groups case-insensitively, keeps first label, puts unassigned last', () => {
    const g = groupByJob([p('1', undefined, true), p('2', 'Login', false), p('3', 'login', true), p('4', 'api', true)], isDone)
    expect(g.map((x) => [x.key, x.label, x.items.map((i) => i.id), x.done, x.total])).toEqual([
      ['login', 'Login', ['2', '3'], 1, 2],
      ['api', 'api', ['4'], 1, 1],
      ['', '', ['1'], 1, 1],
    ])
  })
  it('returns nothing for no items', () => {
    expect(groupByJob([])).toEqual([])
  })
})

describe('done edges', () => {
  const a = [p('1', 'x', true), p('2', 'x', false), p('3', 'y', true), p('4', undefined, true)]
  it('ignores unassigned and single pane jobs', () => {
    const m = allDone(a, isDone)
    expect([...m.keys()]).toEqual(['x'])
    expect(m.get('x')).toEqual({ label: 'x', done: false, total: 2 })
  })
  it('toasts once when a job flips to all done, never on first sight', () => {
    const before = allDone(a, isDone)
    expect(newlyDone(null, before)).toEqual([])
    const after = allDone([p('1', 'x', true), p('2', 'x', true)], isDone)
    expect(newlyDone(doneMap(before), after)).toEqual([{ label: 'x', total: 2 }])
    expect(newlyDone(doneMap(after), after)).toEqual([])
  })
  it('toasts again after the job reopens and finishes', () => {
    const open = allDone([p('1', 'x', true), p('2', 'x', false)], isDone)
    const done = allDone([p('1', 'x', true), p('2', 'x', true)], isDone)
    expect(newlyDone(doneMap(open), done)).toHaveLength(1)
    expect(newlyDone(doneMap(done), open)).toEqual([])
  })
  it('does not toast a job that appears already done', () => {
    const done = allDone([p('1', 'z', true), p('2', 'z', true)], isDone)
    expect(newlyDone(new Map(), done)).toEqual([])
  })
})
