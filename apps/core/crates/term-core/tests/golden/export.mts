import { mkdirSync, writeFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseTerminalProblems, resolveProblemPath, SCAN_MAX_LINES } from '../../../../../web/src/features/workspace/lib/terminalProblems'
import { compileQuery, runSearch, searchDump, type TermDump } from '../../../../../web/src/features/termSearch/search'

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../fixtures/golden')
mkdirSync(out, { recursive: true })
const WIN = 'C:\\proj'

const problemInputs: [string, string[], string | null][] = [
  ['tsc plain and pretty', ['src/a.ts(3,7): error TS2322: Type string is not number.', 'src/b.ts:10:2 - warning TS6133: x is unused.', '\x1b[96msrc/c.ts\x1b[0m:1:1 - error TS1005: ; expected.'], '/proj'],
  ['prompt echo', ['PS C:\\proj> echo "src/a.ts(3,7): error TS2322: bad"', 'src/a.ts(3,7): error TS2322: bad', 'dev@box:~/proj$ echo src/b.ts:1:1 - error TS1005: x', 'C:\\proj>echo src/c.ts(1,1): error TS1: y', "node -e \"console.log('src/d.ts(1,1): error TS1: z')\""], WIN],
  ['eslint stylish', ['/proj/src/a.ts', '   4:10  error    Unexpected any  @typescript-eslint/no-explicit-any', '  12:1   warning  Missing return  func-style', '', '✖ 2 problems', '  3:3 error stray'], '/proj'],
  ['dart', ["  error • Undefined name 'x' • lib/main.dart:3:5 • undefined_identifier", '  info • Prefer const • lib/main.dart:4:1 • prefer_const_constructors', 'warning - lib/a.dart:7:9 - Unused import - unused_import', '   info - lib/a.dart:1:1 - Sort imports - directives_ordering'], '/proj'],
  ['kotlin', ['e: file:///C:/proj/app/src/Main.kt:12:5 Unresolved reference: foo', 'w: /proj/app/B.kt: (3, 9): Parameter never used', 'e: app/C.kt: (1, 1): Expecting a top level declaration'], '/proj'],
  ['gcc pytest vitest', ['main.c:5:3: error: expected ; before }', 'C:\\proj\\x.go:2:1: warning: unused', 'tests/test_a.py:14: AssertionError', 'AssertionError: expected 1 to be 2', ' ❯ src/a.test.ts:9:17'], '/proj'],
  ['node stack', ["TypeError: Cannot read properties of undefined (reading 'x')", '    at Object.<anonymous> (/proj/node_modules/lib/index.js:3:9)', '    at run (/proj/src/server.js:42:13)', '    at main (/proj/src/index.js:5:1)', '    at node:internal/main/run_main_module:28:49', '', 'Error: boom', '    at C:\\proj\\cli.mjs:7:3'], '/proj'],
  ['plain output', ['npm run build', '> vite build', '✓ 120 modules transformed.', 'http://localhost:5173/'], '/proj'],
  ['dedupe', ['src/a.ts(1,1): error TS1: x', 'src/a.ts(1,1): error TS1: x'], '/proj'],
  ['no cwd', ['src/a.ts(1,1): error TS1: x'], null],
  ['last lines only', ['old.ts(1,1): error TS1: x', ...Array.from({ length: SCAN_MAX_LINES }, () => 'noise')], '/proj'],
  ['frame without name', ['    at /proj/src/x.js:1:2'], '/proj'],
  ['long message', ['src/a.ts(1,1): error TS1: ' + 'y'.repeat(700)], '/proj'],
  ['over 1000', Array.from({ length: 1100 }, (_, i) => `src/f${i}.ts(1,1): error TS1: x`), '/proj'],
]

const resolveInputs: [string, string | null][] = [
  ['src/a.ts', '/proj'], ['./src/../lib/b.ts', '/proj'], ['src\\a.ts', WIN], ['src/a.ts', null],
  ['file:///C:/My%20App/a.kt', null], ['file:///home/u/a.kt', null], ['/C:/x/y.ts', null],
  ['node:internal/modules/cjs/loader', '/proj'], ['<anonymous>', '/proj'], ['file:///a%zz/b.kt', null], ['"(src/q.ts)"', '/proj'],
]

writeFileSync(
  `${out}/problems.json`,
  JSON.stringify({
    scans: problemInputs.map(([name, lines, cwd]) => {
      const r = parseTerminalProblems(lines, cwd)
      return { name, lines, cwd, errors: r.errors, files: r.files, truncated: r.truncated }
    }),
    resolves: resolveInputs.map(([raw, cwd]) => ({ raw, cwd, expect: resolveProblemPath(raw, cwd) })),
  }),
)

const dump = (lines: string[], firstRow = 0, cols = 80): TermDump => ({ rows: lines.map((text) => ({ text, wrapped: false })), firstRow, cols })
const mk = (q: string, regex: boolean, caseSensitive: boolean): RegExp => {
  const c = compileQuery(q, { regex, caseSensitive })
  if (!c || !c.ok) throw new Error('bad')
  return c.re
}

const compiles = [
  ['a.b', false, false, ['axb', 'A.B']], ['a.b', false, true, ['A.B', 'a.b']], ['(oops', true, false, []], ['(oops', false, false, ['(oops']], ['', true, false, []],
] as const
const compileCases = compiles.map(([query, regex, caseSensitive, texts]) => {
  const c = compileQuery(query, { regex, caseSensitive })
  const matched = c && c.ok ? texts.map((t) => ((c.re.lastIndex = 0), c.re.test(t))) : []
  return { query, regex, caseSensitive, kind: c === null ? 'none' : c.ok ? 'ok' : 'error', texts, matched }
})

const many = (n: number, t = 'hit'): TermDump => dump(Array.from({ length: n }, () => t))
const searchInputs: { name: string; dump: TermDump | null; query: string; regex: boolean; caseSensitive: boolean; limit: number }[] = [
  { name: 'context and ranges', dump: dump(['start', 'one', 'connect ECONNREFUSED :5432 ECONNREFUSED', 'after', 'end'], 100), query: 'econnrefused', regex: false, caseSensitive: false, limit: 10 },
  { name: 'edges', dump: dump(['hit first', 'x', 'hit last']), query: 'hit', regex: false, caseSensitive: false, limit: 10 },
  { name: 'wrapped', dump: { rows: [{ text: 'abcdefghij', wrapped: false }, { text: 'kl NEEDLE', wrapped: true }], firstRow: 0, cols: 10 }, query: 'needle', regex: false, caseSensitive: false, limit: 5 },
  { name: 'empty regex', dump: dump(['abc']), query: 'x*', regex: true, caseSensitive: false, limit: 5 },
  { name: 'limit', dump: dump(Array.from({ length: 20 }, (_, i) => `err ${i}`)), query: 'err', regex: false, caseSensitive: false, limit: 5 },
  { name: 'unloaded null', dump: null, query: 'x', regex: false, caseSensitive: false, limit: 10 },
  { name: 'unloaded blank', dump: dump(['', '   ']), query: 'x', regex: false, caseSensitive: false, limit: 10 },
  { name: 'big buffer', dump: dump(Array.from({ length: 5010 }, (_, i) => (i === 0 ? 'needle old' : i === 5009 ? 'needle new' : 'x'))), query: 'needle', regex: false, caseSensitive: false, limit: 10 },
  { name: 'long line lead', dump: dump(['z'.repeat(150) + ' needle tail ' + 'q'.repeat(300) + ' needle']), query: 'needle', regex: false, caseSensitive: false, limit: 10 },
  { name: 'regex digits', dump: dump(['port 5432 and 80', 'none', 'p 7']), query: '\\d+', regex: true, caseSensitive: true, limit: 10 },
  { name: 'accents', dump: dump(['café needle ünï needle']), query: 'needle', regex: false, caseSensitive: false, limit: 10 },
]
const searches = searchInputs.map((c) => ({ ...c, expect: searchDump('k', c.dump, mk(c.query || 'x', c.regex, c.caseSensitive), c.limit) }))

const now = (fn: () => void): void => fn()
const runInputs: { name: string; panes: { key: string; dump: TermDump | null; throws?: boolean }[]; query: string; max: number }[] = [
  { name: 'groups', panes: [{ key: 'a', dump: dump(['foo', 'bar foo']) }, { key: 'b', dump: null }, { key: 'c', dump: dump(['nothing']) }, { key: 'd', dump: null, throws: true }], query: 'foo', max: 500 },
  { name: 'cap total', panes: [{ key: 'a', dump: many(4) }, { key: 'b', dump: many(4) }, { key: 'c', dump: many(4) }], query: 'hit', max: 6 },
]
const runs: unknown[] = []
for (const c of runInputs) {
  const res = await runSearch(
    c.panes.map((p) => ({ key: p.key, read: async () => { if (p.throws) throw new Error('gone'); return p.dump } })),
    mk(c.query, false, false),
    { schedule: now, max: c.max },
  )
  runs.push({ name: c.name, panes: c.panes.map((p) => ({ key: p.key, dump: p.dump })), query: c.query, max: c.max, expect: res })
}

writeFileSync(`${out}/search.json`, JSON.stringify({ compiles: compileCases, searches, runs }))
