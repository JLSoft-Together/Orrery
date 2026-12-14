import { describe, expect, it } from 'vitest'
import { addSet, cleanSets, dayOf, gitState, pairKey, planItem, recordDay, removeSet, setLayout, suggestedName, suggestPairs, type ProjectDays, type ProjectSet } from './projectSets'

const A = '/work/Orrery'
const B = '/work/jin-workflow'
const C = '/work/poseme'

function daysWith(entries: Array<[string, string[]]>): ProjectDays {
  let days: ProjectDays = {}
  for (const [day, roots] of entries) days = recordDay(days, day, roots).days
  return days
}

describe('recordDay', () => {
  it('adds roots once per day and reports no change on repeat', () => {
    const first = recordDay({}, '2026-12-01', [A, B])
    expect(first.changed).toBe(true)
    expect(Object.values(first.days['2026-12-01']!)).toEqual([A, B])
    const again = recordDay(first.days, '2026-12-01', [A.toUpperCase(), B])
    expect(again.changed).toBe(false)
    expect(again.days).toBe(first.days)
  })

  it('keeps only the last 30 days', () => {
    let days: ProjectDays = {}
    for (let d = 1; d <= 31; d++) days = recordDay(days, `2026-10-${String(d).padStart(2, '0')}`, [A]).days
    days = recordDay(days, '2026-11-01', [A]).days
    expect(Object.keys(days)).toHaveLength(30)
    expect(days['2026-10-01']).toBeUndefined()
    expect(days['2026-11-01']).toBeDefined()
  })
})

describe('suggestPairs', () => {
  const days = daysWith([
    ['2026-12-01', [A, B]],
    ['2026-12-02', [A, B, C]],
    ['2026-12-03', [A, B]],
    ['2026-12-04', [A, C]],
  ])

  it('needs 3 shared days and ranks by days', () => {
    const got = suggestPairs(days, [], [])
    expect(got).toHaveLength(1)
    expect(pairKey(got[0]!.a, got[0]!.b)).toBe(pairKey(A, B))
    expect(got[0]!.days).toBe(3)
  })

  it('skips dismissed pairs and pairs already inside a set', () => {
    expect(suggestPairs(days, [], [pairKey(A, B)])).toEqual([])
    const set: ProjectSet = { id: 's', name: 'x', items: [{ root: B }, { root: A }, { root: C }], createdAt: '' }
    expect(suggestPairs(days, [set], [])).toEqual([])
  })

  it('a set with only one of the pair does not hide it', () => {
    const set: ProjectSet = { id: 's', name: 'x', items: [{ root: A }, { root: C }], createdAt: '' }
    expect(suggestPairs(days, [set], [])).toHaveLength(1)
  })
})

describe('sets', () => {
  const now = new Date('2026-12-15T00:00:00Z')

  it('adds a set with a default name and rejects fewer than 2 distinct projects', () => {
    const sets = addSet([], { name: '  ', items: [{ root: A }, { root: B }] }, now, 'id1')!
    expect(sets[0]!.name).toBe('Orrery + jin-workflow')
    expect(addSet([], { name: 'x', items: [{ root: A }, { root: A.toUpperCase() }] }, now, 'id2')).toBeNull()
  })

  it('caps the number of sets', () => {
    let sets: ProjectSet[] = []
    for (let i = 0; i < 8; i++) sets = addSet(sets, { name: `s${i}`, items: [{ root: A }, { root: B }] }, now, `id${i}`)!
    expect(addSet(sets, { name: 'more', items: [{ root: A }, { root: B }] }, now, 'idx')).toBeNull()
  })

  it('removes and sets a layout for one project', () => {
    const sets = addSet([], { name: 'x', items: [{ root: A }, { root: B }] }, now, 'id1')!
    const withLayout = setLayout(sets, 'id1', A, 'L1')
    expect(withLayout[0]!.items).toEqual([{ root: A, layoutId: 'L1' }, { root: B }])
    expect(setLayout(withLayout, 'id1', A, undefined)[0]!.items[0]).toEqual({ root: A })
    expect(removeSet(sets, 'id1')).toEqual([])
  })

  it('cleans bad stored data', () => {
    expect(cleanSets('nope')).toEqual([])
    expect(cleanSets([{ id: 1 }, { id: 'a', name: 'n', items: [{ root: A }] }, { id: 'b', name: 'n', items: [{ root: A, layoutId: 'L' }, { root: 5 }, { root: B }] }])).toEqual([
      { id: 'b', name: 'n', items: [{ root: A, layoutId: 'L' }, { root: B }], createdAt: '' },
    ])
  })

  it('names from folder names', () => {
    expect(suggestedName(['C:\\x\\one', '/y/two/'])).toBe('one + two')
  })
})

describe('planItem', () => {
  const layouts = [{ id: 'a' }, { id: 'b', openOnStart: true }]

  it('uses the picked layout, else the start layout, else a plain launch', () => {
    expect(planItem({ root: A, layoutId: 'a' }, layouts)).toEqual({ kind: 'layout', layoutId: 'a' })
    expect(planItem({ root: A, layoutId: 'gone' }, layouts)).toEqual({ kind: 'layout', layoutId: 'b' })
    expect(planItem({ root: A }, layouts)).toEqual({ kind: 'layout', layoutId: 'b' })
    expect(planItem({ root: A }, [{ id: 'a' }])).toEqual({ kind: 'launch' })
  })
})

describe('gitState and dayOf', () => {
  it('ranks dirty over behind over clean', () => {
    expect(gitState({ branch: 'm', changed: 2, ahead: 0, behind: 3 })).toBe('dirty')
    expect(gitState({ branch: 'm', changed: 0, ahead: 0, behind: 3 })).toBe('behind')
    expect(gitState({ branch: 'm', changed: 0, ahead: 1, behind: 0 })).toBe('clean')
  })

  it('formats the local day', () => {
    expect(dayOf(new Date(2026, 11, 5))).toBe('2026-12-05')
  })
})
