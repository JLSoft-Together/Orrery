process.env.TZ = 'UTC'

import { mkdirSync, writeFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { CommandTracker, elapsedText, escapeValue, lineOf, outputPrompt, parseMark, unescapeValue, type MarkerLike, type ShellCommand } from '../../../../../web/src/features/workspace/lib/shellMarks'
import { BookmarkList, type BookmarkKind, type BookmarkMarker } from '../../../../../web/src/features/workspace/lib/termBookmarks'
import { clockText, filterHistory, isMultiline, moveSelection, pickMode, type CmdEntry } from '../../../../../web/src/features/workspace/lib/cmdHistory'
import { redactLine } from '../../../../../web/src/features/run/lib/runCrash'
import { sanitize } from '../../../../../web/src/features/agent-tools/lib/agentHandoff'

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../fixtures/golden')
mkdirSync(out, { recursive: true })

const markers: Mk[] = []
class Mk implements MarkerLike, BookmarkMarker {
  isDisposed = false
  private listeners: (() => void)[] = []
  constructor(public line: number) {
    markers.push(this)
  }
  onDispose(fn: () => void): void {
    this.listeners.push(fn)
  }
  dispose(): void {
    if (this.isDisposed) return
    this.isDisposed = true
    this.line = -1
    for (const fn of this.listeners.splice(0)) fn()
  }
}

const trim = (below: number): void => {
  for (const m of [...markers]) if (!m.isDisposed && m.line < below) m.dispose()
}

const parseInputs = ['A', 'B', 'C', 'D', 'D;0', 'D;127', 'D;-1', 'D;oops', 'D;', 'D;12345678901', 'D;0;x', 'E', 'E;', 'E;ls -la', 'E;echo "a\\x3bb" \\x5c done\\x0anext;n0nce', 'E;a;b;c', 'E;' + 'x'.repeat(2100), 'E;\\x41\\x4a\\\\z;', 'P;Cwd=/x', '', 'Z', 'AA']
const parses = parseInputs.map((data) => ({ data, expect: parseMark(data) }))

const escapeInputs = ['ls -la', 'echo "a;b" \\ done\nnext\x1b', '\x00\x1f\x7f', 'tiếng Việt; ok', 'a\\x41', '']
const escapes = escapeInputs.map((text) => ({ text, escaped: escapeValue(text), unescaped: unescapeValue(text) }))
const unescapeInputs = ['\\x41\\x4A', '\\x4g', '\\\\\\x5c', 'a\\', '\\xzz\\x0a', '\\x00end']
const unescapes = unescapeInputs.map((text) => ({ text, expect: unescapeValue(text) }))

const elapsed = [0, 1, 420, 999, 999.6, 1000, 12_300, 59_999, 60_000, 134_000, 3_599_999, 3_600_000, 3_780_000, 90_061_000].map((ms) => ({ ms, expect: elapsedText(ms) }))

const b64 = 'QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVo0NTY3ODkw'
const redactInputs: [string, number][] = [
  ['curl -H "Authorization: Bearer abcdefghijklmnop1234"', 300],
  ['token=abc123 password: "hunter22" api-key=xyz;next', 300],
  ['mail me@example.com or a.b+c@sub.example.co.uk.', 300],
  ['hash 0123456789abcdef0123456789abcdef0123 end', 300],
  [`b64 ${b64} and ${b64}== and ${b64}=== x`, 300],
  [`path/${b64}/tail and ${b64}+/more`, 300],
  ['sk-abcdefgh1234 ghp_abcdefghijklmnop1234 xoxb-12345678 AKIA1234567890ABCDEF', 300],
  ['jwt eyJhbGciOiJI.eyJzdWIiOiIx.SflKxwRJSMeKKF2Q', 300],
  ['GET /x?token=abc&sig=zzz&page=2#frag', 300],
  ['opaque ' + 'a'.repeat(39) + ' ' + 'b'.repeat(40) + ' ' + 'c'.repeat(41) + '-', 300],
  ['\x1b[31mred\x1b[0m\ttab\x07bell\r\n  many   spaces  ', 300],
  ['x'.repeat(400), 300],
  ['short', 3],
  ['emoji 😀 at the edge', 7],
  ['emoji 😀 at the edge', 9],
  ['Tiếng Việt có dấu, token=bí_mật ok', 300],
  ['TOKEN=Up BEARER zzzzzzzz basic short', 300],
  ['\u00a0\u2003 nbsp \ufeff bom \u0085nel', 300],
  ['', 300],
  ['Session=abc Cookie: x=1', 300],
  ['user@host:~/proj$ npm run build', 300],
]
const redacts = redactInputs.map(([text, max]) => ({ text, max, expect: redactLine(text, max) }))
const sanitizes = redactInputs.map(([text, max]) => ({ text, max, expect: sanitize(text, max) }))

const promptInputs: [{ command: string; exitCode?: number; elapsedMs?: number }, string, string][] = [
  [{ command: 'curl -H "Authorization: Bearer abcdefghijklmnop1234"', exitCode: 2, elapsedMs: 3000 }, 'ok\nmail me@example.com\n\n', '~/app'],
  [{ command: 'build', exitCode: 1 }, Array.from({ length: 2000 }, (_, i) => `line ${i}`).join('\n'), ''],
  [{ command: 'npm test' }, 'a\r\nb\rc\n', '~/x'],
  [{ command: 'ls', exitCode: 0, elapsedMs: 420 }, '', ''],
  [{ command: 'x'.repeat(500), exitCode: 0, elapsedMs: 3_780_000 }, 'only\n\n\nlast\n\n', 'C:/w'],
  [{ command: 'echo', exitCode: 0 }, 'y'.repeat(5000), ''],
  [{ command: 'p', exitCode: 3 }, Array.from({ length: 300 }, (_, i) => `ròng ${i} ` + 'z'.repeat(i % 50)).join('\n'), 'proj'],
]
const prompts = promptInputs.map(([cmd, output, where]) => ({ cmd, output, where, expect: outputPrompt(cmd, output, where) }))

type Op =
  | ['prompt', number]
  | ['start', number, number]
  | ['line', string, boolean]
  | ['exec', number, number, string]
  | ['finish', number | null, number, number, boolean]
  | ['drop', number]
  | ['clear']
  | ['near', number, -1 | 1]
  | ['trim', number]

const cmdJson = (c: ShellCommand<Mk>) => ({
  id: c.id,
  line: lineOf(c),
  prompt: c.prompt ? c.prompt.line : null,
  start: c.start ? c.start.line : null,
  startX: c.startX,
  output: c.output ? c.output.line : null,
  end: c.end ? c.end.line : null,
  command: c.command,
  trusted: c.trusted,
  executedAt: c.executedAt ?? null,
  endedAt: c.endedAt ?? null,
  exitCode: c.exitCode ?? null,
  elapsedMs: c.elapsedMs ?? null,
})

function runTracker(name: string, max: number, ops: Op[]) {
  markers.length = 0
  const dropped: number[] = []
  const tr = new CommandTracker<Mk>(max, (c) => dropped.push(c.id))
  const results: unknown[] = []
  for (const op of ops) {
    if (op[0] === 'prompt') tr.promptStart(new Mk(op[1]))
    else if (op[0] === 'start') tr.commandStart(new Mk(op[1]), op[2])
    else if (op[0] === 'line') tr.commandLine(op[1], op[2])
    else if (op[0] === 'exec') {
      const typed = op[3]
      tr.executed(new Mk(op[1]), op[2], () => typed)
    } else if (op[0] === 'finish') {
      const c = tr.finished(op[1], new Mk(op[2]), op[3], op[4])
      if (c) c.output?.onDispose(() => tr.drop(c))
      results.push(c ? c.id : null)
      continue
    } else if (op[0] === 'drop') {
      const c = tr.done.find((x) => x.id === op[1])
      if (c) tr.drop(c)
    } else if (op[0] === 'clear') tr.clear()
    else if (op[0] === 'near') {
      results.push(tr.near(op[1], op[2])?.id ?? null)
      continue
    } else if (op[0] === 'trim') trim(op[1])
    results.push(null)
  }
  return { name, max, ops, results, done: tr.done.map(cmdJson), current: tr.current ? cmdJson(tr.current) : null, dropped }
}

const cmd = (line: number, text: string, code: number | null, at = 1000, trusted = true): Op[] => [
  ['prompt', line],
  ['start', line, 4],
  ...(text ? [['line', text, trusted] as Op] : []),
  ['exec', line + 1, at, 'typed fallback'],
  ['finish', code, line + 3, at + 2500, false],
]

const trackers = [
  runTracker('basic', 500, [...cmd(10, 'npm test', 1), ['near', 100, -1]]),
  runTracker('typed fallback', 500, cmd(0, '', 0)),
  runTracker('typed fallback trimmed and capped', 500, [['prompt', 0], ['start', 0, 2], ['exec', 1, 5, '  ' + 'q'.repeat(2100) + '  '], ['finish', 0, 2, 9, false]]),
  runTracker('untrusted line', 500, cmd(0, 'rm -rf x', 0, 1000, false)),
  runTracker('blank line beats typed', 500, [['prompt', 0], ['start', 0, 2], ['line', '   ', true], ['exec', 1, 5, 'ls'], ['finish', 0, 2, 9, false]]),
  runTracker('drops', 500, [['prompt', 1], ['finish', 0, 5, 1, false], ...cmd(2, 'ls', null), ['prompt', 1], ['exec', 2, 0, '   '], ['finish', 0, 3, 1, false], ['finish', 0, 4, 1, false]]),
  runTracker('no prompt', 500, [['exec', 3, 100, 'make'], ['finish', 2, 5, 50, false], ['start', 7, 3], ['line', 'go', true], ['exec', 8, 10, ''], ['finish', 0, 9, 20, false]]),
  runTracker('restart start and exec', 500, [['prompt', 0], ['start', 0, 2], ['start', 1, 5], ['exec', 2, 10, 'a'], ['exec', 3, 20, 'b'], ['finish', 0, 4, 30, false]]),
  runTracker('max 3', 3, [...cmd(0, 'a', 0), ...cmd(10, 'b', 0), ...cmd(20, 'c', 0), ...cmd(30, 'd', 0), ['drop', 2], ['drop', 1], ['clear']]),
  runTracker('replay and near', 500, [['prompt', 0], ['line', 'x', true], ['exec', 1, 0, ''], ['finish', 0, 2, 5, true], ...cmd(10, 'y', 0), ...cmd(20, 'z', 0), ['near', 15, -1], ['near', 15, 1], ['near', 10, -1], ['near', 20, 1], ['near', 10, 1], ['near', 0, -1]]),
  runTracker('trim drops by output', 500, [...cmd(0, 'a', 0), ...cmd(10, 'b', 0), ...cmd(20, 'c', 0), ['trim', 1], ['near', 30, -1], ['near', 0, 1], ['trim', 12], ['near', 30, -1], ['near', 0, 1]]),
  runTracker('pending after trim', 500, [['prompt', 5], ['trim', 6], ['line', 'ls', true], ['exec', 7, 0, ''], ['finish', 0, 8, 1, false], ['near', 20, -1]]),
  runTracker('clock goes back', 500, [['prompt', 0], ['line', 'a', true], ['exec', 1, 500, ''], ['finish', 0, 2, 100, false]]),
]

type BOp = ['add', BookmarkKind, number, string] | ['at', number] | ['drop', number] | ['clear'] | ['near', number, -1 | 1, number | null] | ['trim', number] | ['sorted']

function runBookmarks(name: string, max: number, ops: BOp[]) {
  markers.length = 0
  const dropped: number[] = []
  const list = new BookmarkList<Mk>(max, (b) => dropped.push(b.id))
  const results: unknown[] = []
  for (const op of ops) {
    if (op[0] === 'add') {
      const m = new Mk(op[2])
      const b = list.add(op[1], m, op[3])
      if (b) m.onDispose(() => list.drop(b))
      results.push(b ? b.id : null)
    } else if (op[0] === 'at') results.push(list.at(op[1])?.id ?? null)
    else if (op[0] === 'drop') {
      const b = list.items.find((x) => x.id === op[1])
      if (b) list.drop(b)
      results.push(null)
    } else if (op[0] === 'clear') {
      list.clear()
      results.push(null)
    } else if (op[0] === 'near') results.push(list.near(op[1], op[2], op[3] ?? undefined)?.id ?? null)
    else if (op[0] === 'trim') {
      trim(op[1])
      results.push(null)
    } else results.push(list.sorted().map((b) => b.id))
  }
  return { name, max, ops, results, items: list.sorted().map((b) => ({ id: b.id, kind: b.kind, line: b.marker.line, detail: b.detail })), dropped }
}

const bookmarks = [
  runBookmarks('same line refused', 50, [['add', 'manual', 5, ''], ['add', 'error', 5, '1'], ['at', 5], ['at', 6]]),
  runBookmarks('near and skip', 50, [['add', 'manual', 10, ''], ['add', 'error', 40, '2'], ['add', 'server', 90, 'localhost:5173'], ['near', 50, -1, null], ['near', 50, 1, null], ['near', 5, -1, null], ['near', 95, 1, null], ['near', 40, 1, null], ['near', 100, -1, null], ['near', 100, -1, 3], ['near', 0, 1, null], ['near', 40, -1, 1]]),
  runBookmarks('trim forgets', 50, [['add', 'manual', 3, ''], ['add', 'manual', 8, ''], ['trim', 4], ['sorted'], ['near', 10, -1, null], ['at', 3], ['add', 'manual', 3, 'again']]),
  runBookmarks('max keeps lowest out', 3, [['add', 'manual', 4, ''], ['add', 'manual', 1, ''], ['add', 'manual', 3, ''], ['add', 'manual', 2, ''], ['sorted'], ['add', 'error', 0, '9'], ['sorted'], ['clear'], ['sorted']]),
  runBookmarks('drop then readd', 50, [['add', 'server', 7, 'a:1'], ['drop', 1], ['drop', 1], ['add', 'server', 7, 'a:2'], ['sorted']]),
]

const e = (cmd: string, code = 0, at = 1): CmdEntry => ({ cmd, code, ms: 10, at })
const histItems = [e('npm run build'), e('git status'), e('npm test -- cmdHistory'), e('cargo test'), e('ÉCHO Việt'), e('a\nb')]
const filters = ['', '  ', 'TEST npm', 'test', 'zzz', 'échoe', 'écho việt', 'git\tstatus', 'a b'].map((query) => ({ query, expect: filterHistory(histItems, query).map((x) => x.cmd) }))
const bigHist = Array.from({ length: 250 }, (_, i) => e(`c${i}`))
const moves = [[0, -1, 3], [2, 1, 3], [1, 1, 3], [0, 1, 0], [5, -7, 4], [0, 10, 3], [-1, 0, 5]].map(([sel, delta, count]) => ({ sel, delta, count, expect: moveSelection(sel!, delta!, count!) }))
const picks: [boolean, string, boolean][] = [[false, 'ls', true], [true, 'ls', true], [true, 'ls', false], [true, 'a\nb', true], [true, 'a\rb', true]]
const pickCases = picks.map(([shift, cmd, atPrompt]) => ({ shift, cmd, atPrompt, expect: pickMode(shift, e(cmd), atPrompt), multiline: isMultiline(cmd) }))
const day = Date.UTC(2026, 10, 23, 15, 0)
const clocks = [Date.UTC(2026, 10, 23, 9, 5), Date.UTC(2026, 10, 12, 14, 30), Date.UTC(2025, 10, 23, 9, 5), Date.UTC(2026, 10, 23, 0, 0), Date.UTC(2026, 10, 22, 23, 59), Date.UTC(2024, 1, 29, 7, 7), 0].map((at) => ({ at, now: day, expect: clockText(at, day) }))

writeFileSync(
  `${out}/marks.json`,
  JSON.stringify({
    parses,
    escapes,
    unescapes,
    elapsed,
    redacts,
    sanitizes,
    prompts,
    trackers,
    bookmarks,
    history: { items: histItems, filters, bigCount: filterHistory(bigHist, '').length, moves, picks: pickCases, clocks },
  }),
)
