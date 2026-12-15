import { describe, expect, it } from 'vitest'
import { fuzzyFilter, fuzzyScore, highlightRuns, parseQuickOpen } from './fuzzy'

const FILES = ['src/app.ts', 'src/App.vue', 'src/core/lib/fuzzy.ts', 'src/features/palette/lib/paletteSearch.ts', 'README.md', 'docs/app-notes.md', 'apps/web/package.json', 'src/main.ts']

describe('fuzzyScore', () => {
  it('scores an empty query as zero with no positions', () => {
    expect(fuzzyScore('', 'anything')).toMatchInlineSnapshot(`
      {
        "positions": [],
        "score": 0,
      }
    `)
  })
  it('refuses a query longer than the target', () => {
    expect(fuzzyScore('abcdef', 'abc')).toMatchInlineSnapshot(`null`)
  })
  it('refuses a query that is not a subsequence', () => {
    expect(fuzzyScore('xyz', 'src/a.ts')).toMatchInlineSnapshot(`null`)
    expect(fuzzyScore('ba', 'ab')).toMatchInlineSnapshot(`null`)
  })
  it('ignores case in both query and target', () => {
    expect(fuzzyScore('APP', 'src/app.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          4,
          5,
          6,
        ],
        "score": 39.6,
      }
    `)
    expect(fuzzyScore('app', 'SRC/APP.TS')).toMatchInlineSnapshot(`
      {
        "positions": [
          4,
          5,
          6,
        ],
        "score": 39.6,
      }
    `)
  })
  it('treats a backslash like a slash', () => {
    expect(fuzzyScore('src/app', 'src\\app.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          1,
          2,
          3,
          4,
          5,
          6,
        ],
        "score": 65.8,
      }
    `)
    expect(fuzzyScore('src\\app', 'src/app.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          1,
          2,
          3,
          4,
          5,
          6,
        ],
        "score": 65.8,
      }
    `)
  })
  it('rewards a match at the start and after a separator', () => {
    expect(fuzzyScore('a', 'a.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
        ],
        "score": 20.92,
      }
    `)
    expect(fuzzyScore('t', 'x/t.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          2,
        ],
        "score": 21.78,
      }
    `)
    expect(fuzzyScore('t', 'x_t.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          2,
        ],
        "score": 8.780000000000001,
      }
    `)
    expect(fuzzyScore('t', 'xyzt.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          5,
        ],
        "score": 8.61,
      }
    `)
  })
  it('rewards a camelCase boundary', () => {
    expect(fuzzyScore('cp', 'ChangesPane.vue')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          7,
        ],
        "score": 17.7,
      }
    `)
    expect(fuzzyScore('sp', 'someParser.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          4,
        ],
        "score": 17.74,
      }
    `)
  })
  it('prefers a consecutive run over scattered letters', () => {
    expect(fuzzyScore('abc', 'xabcx')).toMatchInlineSnapshot(`
      {
        "positions": [
          1,
          2,
          3,
        ],
        "score": 20.849999999999998,
      }
    `)
    expect(fuzzyScore('abc', 'xaxbxcx')).toMatchInlineSnapshot(`
      {
        "positions": [
          1,
          3,
          5,
        ],
        "score": 6.8100000000000005,
      }
    `)
  })
  it('gives a bonus when the file name starts with the query', () => {
    expect(fuzzyScore('app', 'src/app.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          4,
          5,
          6,
        ],
        "score": 39.6,
      }
    `)
    expect(fuzzyScore('app', 'src/zapp.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          5,
          6,
          7,
        ],
        "score": 20.53,
      }
    `)
  })
  it('counts matches in the file name above matches in folders', () => {
    expect(fuzzyScore('lib', 'lib/x/y.ts')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          1,
          2,
        ],
        "score": 22.8,
      }
    `)
    expect(fuzzyScore('lib', 'a/b/lib')).toMatchInlineSnapshot(`
      {
        "positions": [
          4,
          5,
          6,
        ],
        "score": 39.66,
      }
    `)
  })
  it('backtracks to the best alignment of repeated letters', () => {
    expect(fuzzyScore('aa', 'a_a_a')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          2,
        ],
        "score": 18.9,
      }
    `)
    expect(fuzzyScore('abab', 'ababab')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          1,
          2,
          3,
        ],
        "score": 47.88,
      }
    `)
  })
  it('penalises a late first match only up to 20 columns', () => {
    expect(fuzzyScore('z', `${'a'.repeat(30)}z`)).toMatchInlineSnapshot(`
      {
        "positions": [
          30,
        ],
        "score": 1.38,
      }
    `)
    expect(fuzzyScore('z', `${'a'.repeat(10)}z`)).toMatchInlineSnapshot(`
      {
        "positions": [
          10,
        ],
        "score": 2.28,
      }
    `)
  })
  it('matches accented letters exactly, without folding', () => {
    expect(fuzzyScore('đơn', 'docs/Đơn hàng.md')).toMatchInlineSnapshot(`
      {
        "positions": [
          5,
          6,
          7,
        ],
        "score": 39.43,
      }
    `)
    expect(fuzzyScore('don', 'docs/Đơn hàng.md')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
          1,
          7,
        ],
        "score": 17.68,
      }
    `)
    expect(fuzzyScore('hàng', 'docs/Đơn hàng.md')).toMatchInlineSnapshot(`
      {
        "positions": [
          9,
          10,
          11,
          12,
        ],
        "score": 35.23,
      }
    `)
  })
  it('keeps UTF-16 positions for astral characters', () => {
    expect(fuzzyScore('b', '😀b')).toMatchInlineSnapshot(`
      {
        "positions": [
          2,
        ],
        "score": 2.84,
      }
    `)
    expect(fuzzyScore('😀', 'a😀')).toMatchInlineSnapshot(`
      {
        "positions": [
          1,
          2,
        ],
        "score": 11.889999999999999,
      }
    `)
  })
  it('handles lowercase that changes length', () => {
    expect(fuzzyScore('i', 'İx')).toMatchInlineSnapshot(`
      {
        "positions": [
          0,
        ],
        "score": 20.939999999999998,
      }
    `)
    expect(fuzzyScore('x', 'İX')).toMatchInlineSnapshot(`
      {
        "positions": [
          2,
        ],
        "score": 2.84,
      }
    `)
  })
})

describe('fuzzyFilter', () => {
  it('lists everything in order for an empty query', () => {
    expect(fuzzyFilter(FILES, '')).toMatchInlineSnapshot(`
      [
        {
          "item": "src/app.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/App.vue",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/core/lib/fuzzy.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/features/palette/lib/paletteSearch.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "README.md",
          "positions": [],
          "score": 0,
        },
        {
          "item": "docs/app-notes.md",
          "positions": [],
          "score": 0,
        },
        {
          "item": "apps/web/package.json",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/main.ts",
          "positions": [],
          "score": 0,
        },
      ]
    `)
    expect(fuzzyFilter(FILES, '   ')).toMatchInlineSnapshot(`
      [
        {
          "item": "src/app.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/App.vue",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/core/lib/fuzzy.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/features/palette/lib/paletteSearch.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "README.md",
          "positions": [],
          "score": 0,
        },
        {
          "item": "docs/app-notes.md",
          "positions": [],
          "score": 0,
        },
        {
          "item": "apps/web/package.json",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/main.ts",
          "positions": [],
          "score": 0,
        },
      ]
    `)
  })
  it('puts known recent items first for an empty query', () => {
    expect(fuzzyFilter(FILES, '', { recent: ['README.md', 'gone.ts', 'src/main.ts'] })).toMatchInlineSnapshot(`
      [
        {
          "item": "README.md",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/main.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/app.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/App.vue",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/core/lib/fuzzy.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/features/palette/lib/paletteSearch.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "docs/app-notes.md",
          "positions": [],
          "score": 0,
        },
        {
          "item": "apps/web/package.json",
          "positions": [],
          "score": 0,
        },
      ]
    `)
  })
  it('respects the limit', () => {
    expect(fuzzyFilter(FILES, '', { limit: 3 })).toMatchInlineSnapshot(`
      [
        {
          "item": "src/app.ts",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/App.vue",
          "positions": [],
          "score": 0,
        },
        {
          "item": "src/core/lib/fuzzy.ts",
          "positions": [],
          "score": 0,
        },
      ]
    `)
    expect(fuzzyFilter(FILES, 's', { limit: 2 })).toMatchInlineSnapshot(`
      [
        {
          "item": "src/app.ts",
          "positions": [
            0,
          ],
          "score": 8.8,
        },
        {
          "item": "src/App.vue",
          "positions": [
            0,
          ],
          "score": 8.78,
        },
      ]
    `)
  })
  it('drops duplicates for an empty query', () => {
    expect(fuzzyFilter(['a', 'b', 'a'], '', { recent: ['b', 'b'] })).toMatchInlineSnapshot(`
      [
        {
          "item": "b",
          "positions": [],
          "score": 0,
        },
        {
          "item": "a",
          "positions": [],
          "score": 0,
        },
      ]
    `)
  })
  it('ranks by score, then shorter, then locale order', () => {
    expect(fuzzyFilter(FILES, 'app')).toMatchInlineSnapshot(`
      [
        {
          "item": "src/app.ts",
          "positions": [
            4,
            5,
            6,
          ],
          "score": 39.6,
        },
        {
          "item": "src/App.vue",
          "positions": [
            4,
            5,
            6,
          ],
          "score": 39.58,
        },
        {
          "item": "docs/app-notes.md",
          "positions": [
            5,
            6,
            7,
          ],
          "score": 39.41,
        },
        {
          "item": "apps/web/package.json",
          "positions": [
            0,
            1,
            9,
          ],
          "score": 26.58,
        },
        {
          "item": "src/features/palette/lib/paletteSearch.ts",
          "positions": [
            6,
            13,
            25,
          ],
          "score": 19.88,
        },
      ]
    `)
    expect(fuzzyFilter(['b.ts', 'a.ts', 'ab.ts'], 'ts')).toMatchInlineSnapshot(`
      [
        {
          "item": "a.ts",
          "positions": [
            2,
            3,
          ],
          "score": 17.82,
        },
        {
          "item": "b.ts",
          "positions": [
            2,
            3,
          ],
          "score": 17.82,
        },
        {
          "item": "ab.ts",
          "positions": [
            3,
            4,
          ],
          "score": 17.75,
        },
      ]
    `)
  })
  it('orders accented ties by collation', () => {
    expect(fuzzyFilter(['é.ts', 'e.ts', 'f.ts', 'E.ts', 'ê.ts'], 'ts')).toMatchInlineSnapshot(`
      [
        {
          "item": "e.ts",
          "positions": [
            2,
            3,
          ],
          "score": 17.82,
        },
        {
          "item": "E.ts",
          "positions": [
            2,
            3,
          ],
          "score": 17.82,
        },
        {
          "item": "é.ts",
          "positions": [
            2,
            3,
          ],
          "score": 17.82,
        },
        {
          "item": "ê.ts",
          "positions": [
            2,
            3,
          ],
          "score": 17.82,
        },
        {
          "item": "f.ts",
          "positions": [
            2,
            3,
          ],
          "score": 17.82,
        },
      ]
    `)
  })
  it('adds a bonus to recent items, fading with rank', () => {
    expect(fuzzyFilter(['a1', 'a2', 'a3', 'a4', 'a5', 'a6', 'a7'], 'a', { recent: ['a7', 'a6', 'a5', 'a4', 'a3', 'a2'] })).toMatchInlineSnapshot(`
      [
        {
          "item": "a7",
          "positions": [
            0,
          ],
          "score": 26.96,
        },
        {
          "item": "a6",
          "positions": [
            0,
          ],
          "score": 25.96,
        },
        {
          "item": "a5",
          "positions": [
            0,
          ],
          "score": 24.96,
        },
        {
          "item": "a4",
          "positions": [
            0,
          ],
          "score": 23.96,
        },
        {
          "item": "a3",
          "positions": [
            0,
          ],
          "score": 22.96,
        },
        {
          "item": "a2",
          "positions": [
            0,
          ],
          "score": 21.96,
        },
        {
          "item": "a1",
          "positions": [
            0,
          ],
          "score": 20.96,
        },
      ]
    `)
  })
  it('lets a later duplicate in recent override the earlier rank', () => {
    expect(fuzzyFilter(['x1', 'x2'], 'x', { recent: ['x2', 'x1', 'x2'] })).toMatchInlineSnapshot(`
      [
        {
          "item": "x1",
          "positions": [
            0,
          ],
          "score": 25.96,
        },
        {
          "item": "x2",
          "positions": [
            0,
          ],
          "score": 24.96,
        },
      ]
    `)
  })
  it('trims the query and skips items that do not match', () => {
    expect(fuzzyFilter(FILES, '  fuz  ')).toMatchInlineSnapshot(`
      [
        {
          "item": "src/core/lib/fuzzy.ts",
          "positions": [
            13,
            14,
            15,
          ],
          "score": 38.93,
        },
      ]
    `)
    expect(fuzzyFilter(FILES, 'qqq')).toMatchInlineSnapshot(`[]`)
  })
  it('returns the matched positions for highlighting', () => {
    expect(fuzzyFilter(FILES, 'pal')).toMatchInlineSnapshot(`
      [
        {
          "item": "src/features/palette/lib/paletteSearch.ts",
          "positions": [
            13,
            14,
            21,
          ],
          "score": 34.53,
        },
      ]
    `)
  })
  it('sorts Vietnamese names with diacritics and numbers', () => {
    expect(fuzzyFilter(['bài 10.md', 'bài 2.md', 'Bài 1.md', 'bãi.md', 'bai.md'], 'md')).toMatchInlineSnapshot(`
      [
        {
          "item": "bai.md",
          "positions": [
            4,
            5,
          ],
          "score": 17.68,
        },
        {
          "item": "bãi.md",
          "positions": [
            4,
            5,
          ],
          "score": 17.68,
        },
        {
          "item": "Bài 1.md",
          "positions": [
            6,
            7,
          ],
          "score": 17.54,
        },
        {
          "item": "bài 2.md",
          "positions": [
            6,
            7,
          ],
          "score": 17.54,
        },
        {
          "item": "bài 10.md",
          "positions": [
            7,
            8,
          ],
          "score": 17.47,
        },
      ]
    `)
  })
})

describe('parseQuickOpen', () => {
  it('keeps plain text as the query', () => {
    expect(parseQuickOpen('  app.ts ')).toMatchInlineSnapshot(`
      {
        "query": "app.ts",
      }
    `)
    expect(parseQuickOpen('')).toMatchInlineSnapshot(`
      {
        "query": "",
      }
    `)
  })
  it('reads a line number', () => {
    expect(parseQuickOpen('src/app.ts:42')).toMatchInlineSnapshot(`
      {
        "line": 42,
        "query": "src/app.ts",
      }
    `)
    expect(parseQuickOpen('app.ts:42  ')).toMatchInlineSnapshot(`
      {
        "line": 42,
        "query": "app.ts",
      }
    `)
  })
  it('reads a line and column', () => {
    expect(parseQuickOpen('app.ts:42:7')).toMatchInlineSnapshot(`
      {
        "line": 42,
        "query": "app.ts",
      }
    `)
    expect(parseQuickOpen('app.ts:42:7:9')).toMatchInlineSnapshot(`
      {
        "line": 7,
        "query": "app.ts:42",
      }
    `)
  })
  it('clamps line zero to one', () => {
    expect(parseQuickOpen('app.ts:0')).toMatchInlineSnapshot(`
      {
        "line": 1,
        "query": "app.ts",
      }
    `)
    expect(parseQuickOpen('app.ts:007')).toMatchInlineSnapshot(`
      {
        "line": 7,
        "query": "app.ts",
      }
    `)
  })
  it('ignores a colon without digits or without a name', () => {
    expect(parseQuickOpen(':42')).toMatchInlineSnapshot(`
      {
        "query": ":42",
      }
    `)
    expect(parseQuickOpen('app.ts:')).toMatchInlineSnapshot(`
      {
        "query": "app.ts:",
      }
    `)
    expect(parseQuickOpen('app.ts:abc')).toMatchInlineSnapshot(`
      {
        "query": "app.ts:abc",
      }
    `)
  })
  it('handles drive letters and several colons', () => {
    expect(parseQuickOpen('C:\\a\\b.ts:12')).toMatchInlineSnapshot(`
      {
        "line": 12,
        "query": "C:\\a\\b.ts",
      }
    `)
    expect(parseQuickOpen('a:b:3')).toMatchInlineSnapshot(`
      {
        "line": 3,
        "query": "a:b",
      }
    `)
  })
  it('does not cross line breaks', () => {
    expect(parseQuickOpen('a\nb:3')).toMatchInlineSnapshot(`
      {
        "query": "a
      b:3",
      }
    `)
  })
})

describe('highlightRuns', () => {
  it('merges neighbouring matches into runs', () => {
    expect(highlightRuns('src/app.ts', [4, 5, 6])).toMatchInlineSnapshot(`
      [
        {
          "hit": false,
          "text": "src/",
        },
        {
          "hit": true,
          "text": "app",
        },
        {
          "hit": false,
          "text": ".ts",
        },
      ]
    `)
  })
  it('returns one plain run without positions', () => {
    expect(highlightRuns('abc', [])).toMatchInlineSnapshot(`
      [
        {
          "hit": false,
          "text": "abc",
        },
      ]
    `)
    expect(highlightRuns('', [])).toMatchInlineSnapshot(`[]`)
  })
  it('marks the first and last character', () => {
    expect(highlightRuns('abc', [0, 2])).toMatchInlineSnapshot(`
      [
        {
          "hit": true,
          "text": "a",
        },
        {
          "hit": false,
          "text": "b",
        },
        {
          "hit": true,
          "text": "c",
        },
      ]
    `)
  })
})
