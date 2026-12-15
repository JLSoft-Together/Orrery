import { describe, expect, it } from 'vitest'
import { anchorTop, applyItems, applyPage, chatView, emptyLog, fileTotals, joinRoot, nearBottom, parseChatItem, parseChatItems, parseChatPage, parseChatPoll, splitPath, toolCat, toolParts, topAction, windowOf } from './model'
import { chipPercent, chipTarget, parseCommitSessions } from './commitSessions'
import { paneChatTarget } from './export'
import { pickTurn } from './turnAt'

const me = (id: string, seq: number, text: string, extra: Record<string, unknown> = {}) => ({ id, seq, rev: 0, k: 'me' as const, text, ...extra })
const ai = (id: string, seq: number, text: string, rev = 0) => ({ id, seq, rev, k: 'ai' as const, text })
const chip = (over: Record<string, unknown> = {}) => ({ agent: 'claude', session: 'sid-1', label: 'api', cwd: 'C:/w/api', turn: 120, score: 1, strong: true, prompt: 'Fix login', at: 5, ...over })

describe('chat pure: parse items', () => {
  it('parses me and ai, drops unknown kinds, missing ids and bad seq', () => {
    expect(parseChatItem(me('a', 1, 'hi'))).toMatchInlineSnapshot(`
      {
        "id": "a",
        "k": "me",
        "rev": 0,
        "seq": 1,
        "text": "hi",
      }
    `)
    expect(parseChatItem({ id: 'x', seq: 1, k: 'html', text: '<b>' })).toBeNull()
    expect(parseChatItem({ seq: 1, k: 'me', text: 'x' })).toBeNull()
    expect(parseChatItem({ id: '', seq: 1, k: 'me', text: 'x' })).toBeNull()
    expect(parseChatItem({ id: 'x', seq: -1, k: 'me', text: 'x' })).toBeNull()
    expect(parseChatItem({ id: 'x', seq: 1, k: 'me', text: 5 })).toBeNull()
    expect(parseChatItem(null)).toBeNull()
    expect(parseChatItem([1])).toBeNull()
  })
  it('floors counts, keeps at, rev default and the cut flag', () => {
    expect(parseChatItem({ id: 'a', seq: 2.9, rev: 3.2, at: 1700000000000, k: 'ai', text: 'x', cut: true })).toMatchInlineSnapshot(`
      {
        "at": 1700000000000,
        "cut": true,
        "id": "a",
        "k": "ai",
        "rev": 3,
        "seq": 2,
        "text": "x",
      }
    `)
    expect(parseChatItem({ id: 'a', seq: 2, k: 'ai', text: 'x', cut: 'yes' })).toMatchInlineSnapshot(`
      {
        "id": "a",
        "k": "ai",
        "rev": 0,
        "seq": 2,
        "text": "x",
      }
    `)
    expect(parseChatItem({ id: 'a', seq: 2, rev: -1, at: -5, k: 'me', text: 'Xin chào đồ án' })).toMatchInlineSnapshot(`
      {
        "id": "a",
        "k": "me",
        "rev": 0,
        "seq": 2,
        "text": "Xin chào đồ án",
      }
    `)
  })
  it('cuts me at 4000 and ai at 8000 units', () => {
    expect((parseChatItem(me('a', 1, 'x'.repeat(4005))) as { text: string }).text).toHaveLength(4000)
    expect((parseChatItem(ai('a', 1, 'x'.repeat(8005))) as { text: string }).text).toHaveLength(8000)
  })
  it('parses a tools item, merging unknown categories and dropping bad tools', () => {
    expect(
      parseChatItem({ id: 't', seq: 2, k: 'tools', sum: { edit: 2, bogus: 1, other: 2, run: 0, read: -1, web: 'x' }, items: [{ tool: 'Edit', cat: 'edit', target: 'a.ts', err: true }, { nope: 1 }, { tool: '', cat: 'run' }, { tool: 'X', cat: 'zzz', target: '' }], more: 3 }),
    ).toMatchInlineSnapshot(`
      {
        "id": "t",
        "items": [
          {
            "cat": "edit",
            "err": true,
            "target": "a.ts",
            "tool": "Edit",
          },
          {
            "cat": "other",
            "tool": "X",
          },
        ],
        "k": "tools",
        "more": 3,
        "rev": 0,
        "seq": 2,
        "sum": {
          "edit": 2,
          "other": 3,
        },
      }
    `)
    expect(parseChatItem({ id: 't', seq: 2, k: 'tools', sum: 'x', items: 'y', more: 0 })).toMatchInlineSnapshot(`
      {
        "id": "t",
        "items": [],
        "k": "tools",
        "rev": 0,
        "seq": 2,
        "sum": {},
      }
    `)
  })
  it('parses a files item', () => {
    expect(parseChatItem({ id: 'f', seq: 3, k: 'files', root: '/w', files: [{ path: 'a.ts', add: 3, del: 0, out: true }, { path: 'b.ts' }, { add: 1 }], more: 2 })).toMatchInlineSnapshot(`
      {
        "files": [
          {
            "add": 3,
            "del": 0,
            "out": true,
            "path": "a.ts",
          },
          {
            "path": "b.ts",
          },
        ],
        "id": "f",
        "k": "files",
        "more": 2,
        "rev": 0,
        "root": "/w",
        "seq": 3,
      }
    `)
    expect(parseChatItem({ id: 'f', seq: 3, k: 'files' })).toMatchInlineSnapshot(`
      {
        "files": [],
        "id": "f",
        "k": "files",
        "rev": 0,
        "root": "",
        "seq": 3,
      }
    `)
  })
  it('parses a sys item with a default kind', () => {
    expect(parseChatItem({ id: 's', seq: 4, k: 'sys', kind: 'limit', text: 'Hết lượt' })).toMatchInlineSnapshot(`
      {
        "id": "s",
        "k": "sys",
        "kind": "limit",
        "rev": 0,
        "seq": 4,
        "text": "Hết lượt",
      }
    `)
    expect(parseChatItem({ id: 's', seq: 4, k: 'sys', kind: 'weird', text: '' })).toMatchInlineSnapshot(`
      {
        "id": "s",
        "k": "sys",
        "kind": "error",
        "rev": 0,
        "seq": 4,
      }
    `)
    expect(toolCat('edit')).toBe('edit')
    expect(toolCat('nope')).toBe('other')
    expect(toolCat(3)).toBe('other')
    expect(parseChatItems([me('a', 1, 'q'), 'junk', ai('b', 2, 'a')])).toMatchInlineSnapshot(`
      [
        {
          "id": "a",
          "k": "me",
          "rev": 0,
          "seq": 1,
          "text": "q",
        },
        {
          "id": "b",
          "k": "ai",
          "rev": 0,
          "seq": 2,
          "text": "a",
        },
      ]
    `)
    expect(parseChatItems({})).toEqual([])
  })
})

describe('chat pure: pages and polls', () => {
  it('parses page and poll replies, refusing failed ones', () => {
    expect(parseChatPage({ ok: false, code: 'internal' })).toBeNull()
    expect(parseChatPage({ ok: true, gen: 'g:0', agent: 'claude', items: [me('a', 1, 'q')], older: 40 })).toMatchInlineSnapshot(`
      {
        "agent": "claude",
        "gen": "g:0",
        "items": [
          {
            "id": "a",
            "k": "me",
            "rev": 0,
            "seq": 1,
            "text": "q",
          },
        ],
        "older": 40,
      }
    `)
    expect(parseChatPage({ ok: true, gen: 'g:0', agent: 'bot', items: 'x', older: -1 })).toMatchInlineSnapshot(`
      {
        "agent": null,
        "gen": "g:0",
        "items": [],
        "older": null,
      }
    `)
    expect(parseChatPage({ ok: true, agent: 'codex', items: [] })).toBeNull()
    expect(parseChatPoll({ ok: true, reset: true })).toEqual({ reset: true })
    expect(parseChatPoll({ ok: true, gen: 'g:0', items: [ai('b', 2, 'x')] })).toMatchInlineSnapshot(`
      {
        "gen": "g:0",
        "items": [
          {
            "id": "b",
            "k": "ai",
            "rev": 0,
            "seq": 2,
            "text": "x",
          },
        ],
        "reset": false,
      }
    `)
    expect(parseChatPoll({ ok: true })).toBeNull()
    expect(parseChatPoll({ ok: false })).toBeNull()
  })
})

describe('chat pure: log merge and view', () => {
  it('upserts by rev, resets on a new gen and keeps files after their turn', () => {
    let log = applyPage(emptyLog(), { gen: 'g', agent: 'claude', items: [me('m1', 1, 'q'), ai('a1', 2, 'old')], older: 10 }, false)
    log = applyItems(log, 'g', [ai('a1', 2, 'new', 1), { id: 'f1', seq: 3, rev: 0, k: 'files', root: '', files: [] }, me('m2', 4, 'next')]).log
    expect(log).toMatchInlineSnapshot(`
      {
        "agent": "claude",
        "gen": "g",
        "items": Map {
          "m1" => {
            "id": "m1",
            "k": "me",
            "rev": 0,
            "seq": 1,
            "text": "q",
          },
          "a1" => {
            "id": "a1",
            "k": "ai",
            "rev": 1,
            "seq": 2,
            "text": "new",
          },
          "f1" => {
            "files": [],
            "id": "f1",
            "k": "files",
            "rev": 0,
            "root": "",
            "seq": 3,
          },
          "m2" => {
            "id": "m2",
            "k": "me",
            "rev": 0,
            "seq": 4,
            "text": "next",
          },
        },
        "older": 10,
      }
    `)
    expect(chatView(log)).toMatchInlineSnapshot(`
      [
        {
          "id": "m1",
          "k": "me",
          "rev": 0,
          "seq": 1,
          "text": "q",
        },
        {
          "id": "a1",
          "k": "ai",
          "rev": 1,
          "seq": 2,
          "text": "new",
        },
        {
          "files": [],
          "id": "f1",
          "k": "files",
          "rev": 0,
          "root": "",
          "seq": 3,
        },
        {
          "id": "m2",
          "k": "me",
          "rev": 0,
          "seq": 4,
          "text": "next",
        },
      ]
    `)
    expect(applyItems(log, 'other', [])).toMatchInlineSnapshot(`
      {
        "log": {
          "agent": "claude",
          "gen": "g",
          "items": Map {
            "m1" => {
              "id": "m1",
              "k": "me",
              "rev": 0,
              "seq": 1,
              "text": "q",
            },
            "a1" => {
              "id": "a1",
              "k": "ai",
              "rev": 1,
              "seq": 2,
              "text": "new",
            },
            "f1" => {
              "files": [],
              "id": "f1",
              "k": "files",
              "rev": 0,
              "root": "",
              "seq": 3,
            },
            "m2" => {
              "id": "m2",
              "k": "me",
              "rev": 0,
              "seq": 4,
              "text": "next",
            },
          },
          "older": 10,
        },
        "stale": true,
      }
    `)
    expect(applyItems(log, 'g', [])).toMatchInlineSnapshot(`
      {
        "log": {
          "agent": "claude",
          "gen": "g",
          "items": Map {
            "m1" => {
              "id": "m1",
              "k": "me",
              "rev": 0,
              "seq": 1,
              "text": "q",
            },
            "a1" => {
              "id": "a1",
              "k": "ai",
              "rev": 1,
              "seq": 2,
              "text": "new",
            },
            "f1" => {
              "files": [],
              "id": "f1",
              "k": "files",
              "rev": 0,
              "root": "",
              "seq": 3,
            },
            "m2" => {
              "id": "m2",
              "k": "me",
              "rev": 0,
              "seq": 4,
              "text": "next",
            },
          },
          "older": 10,
        },
        "stale": false,
      }
    `)
    const older = applyPage(log, { gen: 'g', agent: null, items: [me('m0', 0, 'first')], older: null }, true)
    expect(older).toMatchInlineSnapshot(`
      {
        "agent": "claude",
        "gen": "g",
        "items": Map {
          "m1" => {
            "id": "m1",
            "k": "me",
            "rev": 0,
            "seq": 1,
            "text": "q",
          },
          "a1" => {
            "id": "a1",
            "k": "ai",
            "rev": 1,
            "seq": 2,
            "text": "new",
          },
          "f1" => {
            "files": [],
            "id": "f1",
            "k": "files",
            "rev": 0,
            "root": "",
            "seq": 3,
          },
          "m2" => {
            "id": "m2",
            "k": "me",
            "rev": 0,
            "seq": 4,
            "text": "next",
          },
          "m0" => {
            "id": "m0",
            "k": "me",
            "rev": 0,
            "seq": 0,
            "text": "first",
          },
        },
        "older": null,
      }
    `)
    expect(applyPage(log, { gen: 'h', agent: null, items: [], older: null }, false)).toMatchInlineSnapshot(`
      {
        "agent": "claude",
        "gen": "h",
        "items": Map {},
        "older": null,
      }
    `)
  })
  it('ignores a lower rev and keeps older cursor on a live page', () => {
    const log = applyPage(emptyLog(), { gen: 'g', agent: 'codex', items: [ai('a', 1, 'v2', 2)], older: 7 }, false)
    expect(applyItems(log, 'g', [ai('a', 1, 'v1', 1)]).log.items.get('a')).toMatchInlineSnapshot(`
      {
        "id": "a",
        "k": "ai",
        "rev": 2,
        "seq": 1,
        "text": "v2",
      }
    `)
    expect(applyPage(log, { gen: 'g', agent: null, items: [ai('b', 2, 'x')], older: 99 }, false)).toMatchInlineSnapshot(`
      {
        "agent": "codex",
        "gen": "g",
        "items": Map {
          "a" => {
            "id": "a",
            "k": "ai",
            "rev": 2,
            "seq": 1,
            "text": "v2",
          },
          "b" => {
            "id": "b",
            "k": "ai",
            "rev": 0,
            "seq": 2,
            "text": "x",
          },
        },
        "older": 7,
      }
    `)
    expect(applyPage(log, { gen: 'g', agent: null, items: [], older: 3 }, true)).toMatchInlineSnapshot(`
      {
        "agent": "codex",
        "gen": "g",
        "items": Map {
          "a" => {
            "id": "a",
            "k": "ai",
            "rev": 2,
            "seq": 1,
            "text": "v2",
          },
        },
        "older": 3,
      }
    `)
  })
  it('orders by seq then id and holds every files item until the next prompt', () => {
    const log = applyPage(emptyLog(), { gen: 'g', agent: null, items: [ai('b', 5, 'x'), ai('a', 5, 'y'), { id: 'f1', seq: 1, rev: 0, k: 'files', root: '', files: [] }, me('m', 2, 'q'), me('n', 9, 'later'), { id: 'f2', seq: 10, rev: 0, k: 'files', root: '', files: [] }], older: null }, false)
    expect(chatView(log).map((i) => i.id)).toEqual(['f1', 'm', 'a', 'b', 'n', 'f2'])
  })
})

describe('chat pure: view helpers', () => {
  it('lists tool parts in the fixed order and totals file changes', () => {
    expect(toolParts({ other: 1, edit: 2, run: 0, web: 3 })).toMatchInlineSnapshot(`
      [
        {
          "cat": "edit",
          "n": 2,
        },
        {
          "cat": "web",
          "n": 3,
        },
        {
          "cat": "other",
          "n": 1,
        },
      ]
    `)
    expect(fileTotals([{ path: 'a', add: 3, del: 1 }, { path: 'b' }, { path: 'c', add: 2 }])).toMatchInlineSnapshot(`
      {
        "add": 5,
        "del": 1,
      }
    `)
    expect(fileTotals([])).toMatchInlineSnapshot(`
      {
        "add": 0,
        "del": 0,
      }
    `)
  })
  it('splits and joins paths', () => {
    expect(splitPath('src/a/b.ts')).toMatchInlineSnapshot(`
      {
        "dir": "src/a/",
        "name": "b.ts",
      }
    `)
    expect(splitPath('b.ts')).toMatchInlineSnapshot(`
      {
        "dir": "",
        "name": "b.ts",
      }
    `)
    expect(splitPath('dir/')).toMatchInlineSnapshot(`
      {
        "dir": "dir/",
        "name": "",
      }
    `)
    expect(joinRoot('C:\\work\\api', 'src/a.ts')).toBe('C:\\work\\api\\src\\a.ts')
    expect(joinRoot('/home/x/api/', 'src/a.ts')).toBe('/home/x/api/src/a.ts')
    expect(joinRoot('', 'src/a.ts')).toBe('src/a.ts')
    expect(joinRoot('C:/mixed\\root', 'a/b')).toBe('C:/mixed\\root/a/b')
    expect(joinRoot('C:\\x\\\\', 'a')).toBe('C:\\x\\a')
  })
  it('windows the list and decides what scrolling up does', () => {
    const all = Array.from({ length: 10 }, (_, i) => i)
    expect(windowOf(all, 4)).toEqual([6, 7, 8, 9])
    expect(windowOf(all, 50)).toHaveLength(10)
    expect(windowOf(all, 0)).toEqual([])
    expect(windowOf(all, -3)).toEqual([])
    expect(topAction(100, 60, null, false)).toBe('grow')
    expect(topAction(60, 60, 500, false)).toBe('fetch')
    expect(topAction(60, 60, 0, false)).toBe('fetch')
    expect(topAction(60, 60, 500, true)).toBe('none')
    expect(topAction(60, 60, null, false)).toBe('none')
    expect(anchorTop(10, 1000, 1600)).toBe(610)
    expect(anchorTop(10, 1000, 500)).toBe(0)
    expect(nearBottom(560, 1000, 400)).toBe(true)
    expect(nearBottom(552, 1000, 400)).toBe(true)
    expect(nearBottom(551, 1000, 400)).toBe(false)
    expect(nearBottom(100, 1000, 400)).toBe(false)
  })
})

describe('chat pure: turn pick, pane target, commit sessions', () => {
  it('picks the latest prompt at or before the time', () => {
    const m = (seq: number, at?: number) => ({ id: `u:${seq}`, seq, rev: 0, k: 'me' as const, text: 'q', ...(at === undefined ? {} : { at }) })
    expect(pickTurn([m(10, 100), m(50, 200), m(90, 300)], 250)).toBe(50)
    expect(pickTurn([m(10, 100), m(50, 200)], 200)).toBe(50)
    expect(pickTurn([m(10, 200), m(20, 200)], 200)).toBe(20)
    expect(pickTurn([m(20, 200), m(10, 200)], 200)).toBe(20)
    expect(pickTurn([{ id: 'a', seq: 5, rev: 0, k: 'ai' as const, text: 'x', at: 90 }, m(10, 500), m(20)], 400)).toBeNull()
    expect(pickTurn([], 1)).toBeNull()
  })
  it('builds a target only for an agent pane that has a session', () => {
    expect(paneChatTarget({ key: 'k', preset: 'shell' }, undefined)).toBeNull()
    expect(paneChatTarget({ key: 'k', preset: 'claude' }, undefined)).toBeNull()
    expect(paneChatTarget({ key: 'k', preset: 'claude', agentSessionId: 's1', cwd: '/w' }, undefined)).toMatchInlineSnapshot(`
      {
        "agent": "claude",
        "cwd": "/w",
        "key": "k",
        "session": "s1",
      }
    `)
    expect(paneChatTarget({ key: 'k', preset: 'codex', terminalId: 't' }, { id: 'codex:abc', cwd: '/c' })).toMatchInlineSnapshot(`
      {
        "agent": "codex",
        "cwd": "/c",
        "key": "k",
        "session": "abc",
      }
    `)
    expect(paneChatTarget({ key: 'k', preset: 'codex', agentSessionId: 'pane' }, { id: 't1', codexSessionId: 'own' })).toMatchInlineSnapshot(`
      {
        "agent": "codex",
        "cwd": "",
        "key": "k",
        "session": "own",
      }
    `)
    expect(paneChatTarget({ key: 'k', preset: 'claude', agentSessionId: 'pane' }, { id: 't1', claudeSessionId: 'own', cwd: '/t' })).toMatchInlineSnapshot(`
      {
        "agent": "claude",
        "cwd": "/t",
        "key": "k",
        "session": "own",
      }
    `)
    expect(paneChatTarget({ key: 'k', preset: 'claude', agentSessionId: 'pane', cwd: '/p' }, { id: 't1', claudeSessionId: '' })).toMatchInlineSnapshot(`null`)
  })
  it('parses commit session replies and drops bad chips', () => {
    const got = parseCommitSessions({ ok: true, commits: { ABCDEF1: { chips: [chip(), chip({ agent: 'deepseek' }), chip({ session: 'b', strong: false, score: 0.5 }), chip({ session: 'c' })], more: 2 }, bad: { chips: 'x' }, empty: { chips: [] }, odd: 5 } })
    expect(got).toMatchInlineSnapshot(`
      Map {
        "abcdef1" => {
          "chips": [
            {
              "agent": "claude",
              "at": 5,
              "cwd": "C:/w/api",
              "label": "api",
              "prompt": "Fix login",
              "score": 1,
              "session": "sid-1",
              "strong": true,
              "turn": 120,
            },
            {
              "agent": "claude",
              "at": 5,
              "cwd": "C:/w/api",
              "label": "api",
              "prompt": "Fix login",
              "score": 0.5,
              "session": "b",
              "strong": false,
              "turn": 120,
            },
          ],
          "more": 2,
        },
      }
    `)
    expect(parseCommitSessions({ ok: false })).toBeNull()
    expect(parseCommitSessions({ ok: true, commits: [] })).toBeNull()
    expect(parseCommitSessions({ ok: true, commits: { Z1: { chips: [chip({ score: 7, turn: 3.8, label: '', prompt: '', cwd: '', at: 'x' })], more: -3 } } })).toMatchInlineSnapshot(`
      Map {
        "z1" => {
          "chips": [
            {
              "agent": "claude",
              "at": 0,
              "cwd": "",
              "label": "",
              "prompt": "",
              "score": 1,
              "session": "sid-1",
              "strong": true,
              "turn": 3,
            },
          ],
          "more": 0,
        },
      }
    `)
    expect(parseCommitSessions({ ok: true, commits: { Z2: { chips: [chip({ turn: -1 }), chip({ session: '' }), chip({ score: 'x' })] } } })).toMatchInlineSnapshot(`Map {}`)
  })
  it('maps a chip to a chat target and a rounded percent', () => {
    const c = parseCommitSessions({ ok: true, commits: { a: { chips: [chip({ score: 0.505 })], more: 0 } } })!.get('a')!.chips[0]!
    expect(chipTarget(c)).toMatchInlineSnapshot(`
      {
        "agent": "claude",
        "cwd": "C:/w/api",
        "key": "commit-chat:claude:sid-1",
        "session": "sid-1",
      }
    `)
    expect(chipPercent(c)).toBe(51)
    expect(chipPercent({ ...c, score: 0.5 })).toBe(50)
    expect(chipPercent({ ...c, score: 0 })).toBe(0)
  })
})
