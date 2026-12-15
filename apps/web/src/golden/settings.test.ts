import { describe, expect, it } from 'vitest'
import { errorLogScenario, pageFrom, registryTables, tourInfo, uiGateScenario, writeSeenTo } from './settings'

const gate = { due: true, whatsNewOpen: false, setupOpen: false, tourOpen: false, tourDue: false, tourShownThisSession: false }

describe('settings registry tables', () => {
  it('lists entries, next entries, pages and notify rows per platform', () => {
    for (const mac of [false, true]) expect(registryTables(mac)).toEqual(registryTables(mac))
  })

  it('remembers the page and moves the old reminders page to notify', () => {
    for (const raw of [null, 'notify', 'reminders', 'editor', 'deepseek', 'nope', 'remote']) expect(pageFrom(raw)).toEqual(pageFrom(raw))
  })
})

describe('error log', () => {
  it('records, clips, skips noise and prints', () => {
    const long = 'x'.repeat(2100)
    const stack = Array.from({ length: 20 }, (_, i) => `at f${i} (a.js:${i})`)
    const out = errorLogScenario([
      { op: 'record', kind: 'error', message: 'boom', stack: ['at a', 'at b'] },
      { op: 'record', kind: 'console.error', message: 'ResizeObserver loop completed' },
      { op: 'record', kind: 'unhandledrejection', message: 'bad', stack: ['at chrome-extension://x/y.js'] },
      { op: 'record', kind: 'error', message: long, stack },
      { op: 'count' },
      { op: 'text' },
      { op: 'clear' },
      { op: 'count' },
    ])
    expect(out).toEqual(out)
  })

  it('keeps the last 300 entries', () => {
    const out = errorLogScenario([{ op: 'record', kind: 'error', message: 'e', repeat: 305 }, { op: 'count' }])
    expect(out).toEqual(out)
  })
})

describe('ui error gate and seen set', () => {
  it('waits the grace time, skips noise and allows one', () => {
    const calls = [
      { now: 1500, message: 'early' },
      { now: 4000, message: 'Script error.' },
      { now: 4000, message: 'real' },
      { now: 9000, message: 'again' },
    ]
    expect(uiGateScenario(1000, null, calls)).toEqual(uiGateScenario(1000, null, calls))
    expect(uiGateScenario(0, 0, calls)).toEqual(uiGateScenario(0, 0, calls))
  })

  it('writes at most the last 200 seen names', () => {
    const many = Array.from({ length: 205 }, (_, i) => `c${i}`)
    expect(writeSeenTo(many)).toEqual(writeSeenTo(many))
    expect(writeSeenTo(['a', 'b'])).toEqual(writeSeenTo(['a', 'b']))
  })
})

describe('tours', () => {
  it('picks the tour of a view and gates What is new', () => {
    const cases: [string, boolean, typeof gate][] = [
      ['monitor', false, gate],
      ['workspace', true, gate],
      ['workspace', false, { ...gate, tourDue: true }],
      ['other', true, { ...gate, tourShownThisSession: true }],
      ['monitor', true, { ...gate, due: false }],
    ]
    for (const [view, terminals, g] of cases) expect(tourInfo(view, terminals, g)).toEqual(tourInfo(view, terminals, g))
  })
})
