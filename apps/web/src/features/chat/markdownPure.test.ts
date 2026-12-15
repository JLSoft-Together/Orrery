import { describe, expect, it } from 'vitest'
import { parseInline, parseMarkdown, safeHref } from './markdown'

describe('markdown pure: safe links', () => {
  it('keeps http, https and mailto, trims, refuses everything else', () => {
    expect(safeHref('https://a.b')).toBe('https://a.b')
    expect(safeHref('  HTTP://A.B/x?y=1  ')).toBe('HTTP://A.B/x?y=1')
    expect(safeHref('mailto:a@b.c')).toBe('mailto:a@b.c')
    expect(safeHref('MAILTO:a@b.c')).toBe('MAILTO:a@b.c')
    expect(safeHref('file:///etc/passwd')).toBeNull()
    expect(safeHref('javascript:alert(1)')).toBeNull()
    expect(safeHref('data:text/html,x')).toBeNull()
    expect(safeHref('//evil.com')).toBeNull()
    expect(safeHref('')).toBeNull()
  })
})

describe('markdown pure: inline', () => {
  it('parses code spans, escapes and plain text', () => {
    expect(parseInline('a `b` c')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "a ",
        },
        {
          "k": "code",
          "v": "b",
        },
        {
          "k": "text",
          "v": " c",
        },
      ]
    `)
    expect(parseInline('``a ` b`` and ` x `')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "v": "a \` b",
        },
        {
          "k": "text",
          "v": " and ",
        },
        {
          "k": "code",
          "v": "x",
        },
      ]
    `)
    expect(parseInline('`  ` and `a\nb`')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "v": "",
        },
        {
          "k": "text",
          "v": " and ",
        },
        {
          "k": "code",
          "v": "a
      b",
        },
      ]
    `)
    expect(parseInline('unclosed ` tick and ``two')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "unclosed ",
        },
        {
          "k": "code",
          "v": "tick and",
        },
        {
          "k": "text",
          "v": "\`two",
        },
      ]
    `)
    expect(parseInline('\\*not em\\* \\[x\\] \\z')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "*not em* [x] \\z",
        },
      ]
    `)
    expect(parseInline('')).toEqual([])
  })
  it('parses strong and em, with their word rules', () => {
    expect(parseInline('**bold** and __also__ and *em* and _em_')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "bold",
            },
          ],
          "k": "strong",
        },
        {
          "k": "text",
          "v": " and ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "also",
            },
          ],
          "k": "strong",
        },
        {
          "k": "text",
          "v": " and ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "em",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": " and ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "em",
            },
          ],
          "k": "em",
        },
      ]
    `)
    expect(parseInline('snake_case_name and 2*3*4 and a * b * c')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "snake_case_name and 2",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "3",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": "4 and a * b * c",
        },
      ]
    `)
    expect(parseInline('** spaced ** and **a **b')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "** spaced ** and *",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "a *",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": "b",
        },
      ]
    `)
    expect(parseInline('**bold *nested em* text**')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "bold ",
            },
            {
              "c": [
                {
                  "k": "text",
                  "v": "nested em",
                },
              ],
              "k": "em",
            },
            {
              "k": "text",
              "v": " text",
            },
          ],
          "k": "strong",
        },
      ]
    `)
    expect(parseInline('*a*b and _a_b and _a_ b')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "a",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": "b and _a_b and ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "a",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": " b",
        },
      ]
    `)
    expect(parseInline('**unclosed and *unclosed')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "**unclosed and *unclosed",
        },
      ]
    `)
  })
  it('parses links, dropping unsafe targets but keeping the label', () => {
    expect(parseInline('[ok](https://a.b) and [x](javascript:alert(1)) end')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "ok",
            },
          ],
          "href": "https://a.b",
          "k": "link",
        },
        {
          "k": "text",
          "v": " and x) end",
        },
      ]
    `)
    expect(parseInline('see [**bold** link](http://x.y/z) now')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "see ",
        },
        {
          "c": [
            {
              "c": [
                {
                  "k": "text",
                  "v": "bold",
                },
              ],
              "k": "strong",
            },
            {
              "k": "text",
              "v": " link",
            },
          ],
          "href": "http://x.y/z",
          "k": "link",
        },
        {
          "k": "text",
          "v": " now",
        },
      ]
    `)
    expect(parseInline('[no close(https://a.b) and [a](b')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "[no close(https://a.b) and [a](b",
        },
      ]
    `)
    expect(parseInline('<img src=x onerror=alert(1)> [x](mailto:a@b.c)')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "<img src=x onerror=alert(1)> ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "x",
            },
          ],
          "href": "mailto:a@b.c",
          "k": "link",
        },
      ]
    `)
    expect(parseInline('Xin chào **đồ án** [liên kết](https://vi.wikipedia.org/wiki/Việt_Nam)')).toMatchInlineSnapshot(`
      [
        {
          "k": "text",
          "v": "Xin chào ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "đồ án",
            },
          ],
          "k": "strong",
        },
        {
          "k": "text",
          "v": " ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "liên kết",
            },
          ],
          "href": "https://vi.wikipedia.org/wiki/Việt_Nam",
          "k": "link",
        },
      ]
    `)
  })
  it('stops nesting at depth four', () => {
    expect(parseInline('*a **b *c **d *e* d** c* b** a*')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "a *",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": "b ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "c *",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": "d ",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "e",
            },
          ],
          "k": "em",
        },
        {
          "k": "text",
          "v": " d** c* b** a*",
        },
      ]
    `)
  })
})

describe('markdown pure: blocks', () => {
  it('parses headings, rules and paragraphs', () => {
    expect(parseMarkdown('# One\n## Two ##\n###### Six\n####### Seven\n#NoSpace\n   # Indented\n    # Code-ish')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "One",
            },
          ],
          "k": "h",
          "level": 1,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "Two",
            },
          ],
          "k": "h",
          "level": 2,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "Six",
            },
          ],
          "k": "h",
          "level": 6,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "####### Seven
      #NoSpace",
            },
          ],
          "k": "p",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "Indented",
            },
          ],
          "k": "h",
          "level": 1,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "# Code-ish",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('---\n***\n___\n- - -\n--\n* * *')).toMatchInlineSnapshot(`
      [
        {
          "k": "hr",
        },
        {
          "k": "hr",
        },
        {
          "k": "hr",
        },
        {
          "k": "hr",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "--",
            },
          ],
          "k": "p",
        },
        {
          "k": "hr",
        },
      ]
    `)
    expect(parseMarkdown('line one\nline two\n\nsecond para\r\nwith crlf\rand cr')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "line one
      line two",
            },
          ],
          "k": "p",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "second para
      with crlf
      and cr",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('')).toEqual([])
    expect(parseMarkdown('\n\n  \n')).toEqual([])
    expect(parseMarkdown('# Tiêu đề lỗi\nNội dung **đậm**')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "Tiêu đề lỗi",
            },
          ],
          "k": "h",
          "level": 1,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "Nội dung ",
            },
            {
              "c": [
                {
                  "k": "text",
                  "v": "đậm",
                },
              ],
              "k": "strong",
            },
          ],
          "k": "p",
        },
      ]
    `)
  })
  it('parses fenced code, closed, unclosed and with other markers', () => {
    expect(parseMarkdown('```ts\nconst a = 1\n```\nafter')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "lang": "ts",
          "text": "const a = 1",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "after",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('~~~\nraw **text**\n~~~')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "lang": "",
          "text": "raw **text**",
        },
      ]
    `)
    expect(parseMarkdown('```c++\nint x;\n``` trailing\nnext')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "lang": "c++",
          "text": "int x;",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "next",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('````\n```\ninner\n```\n````')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "lang": "",
          "text": "\`\`\`
      inner
      \`\`\`",
        },
      ]
    `)
    expect(parseMarkdown('```\nunclosed\nstill code')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "lang": "",
          "text": "unclosed
      still code",
        },
      ]
    `)
    expect(parseMarkdown('``not a fence``')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "code",
              "v": "not a fence",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('   ```js title\ncode\n   ```')).toMatchInlineSnapshot(`
      [
        {
          "k": "code",
          "lang": "js",
          "text": "code",
        },
      ]
    `)
  })
  it('parses bullet and ordered lists with continuations', () => {
    expect(parseMarkdown('- a\n- b\n+ c\n* d')).toMatchInlineSnapshot(`
      [
        {
          "items": [
            [
              {
                "k": "text",
                "v": "a",
              },
            ],
            [
              {
                "k": "text",
                "v": "b",
              },
            ],
            [
              {
                "k": "text",
                "v": "c",
              },
            ],
            [
              {
                "k": "text",
                "v": "d",
              },
            ],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
      ]
    `)
    expect(parseMarkdown('3. three\n4) four\n  continued\n5. five')).toMatchInlineSnapshot(`
      [
        {
          "items": [
            [
              {
                "k": "text",
                "v": "three",
              },
            ],
            [
              {
                "k": "text",
                "v": "four continued",
              },
            ],
            [
              {
                "k": "text",
                "v": "five",
              },
            ],
          ],
          "k": "list",
          "ordered": true,
          "start": 3,
        },
      ]
    `)
    expect(parseMarkdown('- item\n  more of item\n  - nested\n- last')).toMatchInlineSnapshot(`
      [
        {
          "items": [
            [
              {
                "k": "text",
                "v": "item more of item",
              },
            ],
            [
              {
                "k": "text",
                "v": "nested",
              },
            ],
            [
              {
                "k": "text",
                "v": "last",
              },
            ],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
      ]
    `)
    expect(parseMarkdown('1. a\n   - sub bullet\n2. b')).toMatchInlineSnapshot(`
      [
        {
          "items": [
            [
              {
                "k": "text",
                "v": "a",
              },
            ],
            [
              {
                "k": "text",
                "v": "sub bullet",
              },
            ],
            [
              {
                "k": "text",
                "v": "b",
              },
            ],
          ],
          "k": "list",
          "ordered": true,
          "start": 1,
        },
      ]
    `)
    expect(parseMarkdown('- a\n\n- b')).toMatchInlineSnapshot(`
      [
        {
          "items": [
            [
              {
                "k": "text",
                "v": "a",
              },
            ],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
        {
          "items": [
            [
              {
                "k": "text",
                "v": "b",
              },
            ],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
      ]
    `)
    expect(parseMarkdown('007. leading zeros\n1234567890. ten digits')).toMatchInlineSnapshot(`
      [
        {
          "items": [
            [
              {
                "k": "text",
                "v": "leading zeros",
              },
            ],
          ],
          "k": "list",
          "ordered": true,
          "start": 7,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "1234567890. ten digits",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('-no space\n-\n- ')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "-no space
      -",
            },
          ],
          "k": "p",
        },
        {
          "items": [
            [],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
      ]
    `)
    expect(parseMarkdown('- Một\n- Hai **đậm**\n- [link](https://a.b)')).toMatchInlineSnapshot(`
      [
        {
          "items": [
            [
              {
                "k": "text",
                "v": "Một",
              },
            ],
            [
              {
                "k": "text",
                "v": "Hai ",
              },
              {
                "c": [
                  {
                    "k": "text",
                    "v": "đậm",
                  },
                ],
                "k": "strong",
              },
            ],
            [
              {
                "c": [
                  {
                    "k": "text",
                    "v": "link",
                  },
                ],
                "href": "https://a.b",
                "k": "link",
              },
            ],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
      ]
    `)
  })
  it('parses quotes and tables', () => {
    expect(parseMarkdown('> one\n>two\n>   three\n\n> next')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "one two   three",
            },
          ],
          "k": "quote",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "next",
            },
          ],
          "k": "quote",
        },
      ]
    `)
    expect(parseMarkdown('   > ok\n    > four spaces')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "ok",
            },
          ],
          "k": "quote",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "> four spaces",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('| a | b |\n|---|:-:|\n| 1 | 2 |\n| 3 | x \\| y |')).toMatchInlineSnapshot(`
      [
        {
          "head": [
            [
              {
                "k": "text",
                "v": "a",
              },
            ],
            [
              {
                "k": "text",
                "v": "b",
              },
            ],
          ],
          "k": "table",
          "rows": [
            [
              [
                {
                  "k": "text",
                  "v": "1",
                },
              ],
              [
                {
                  "k": "text",
                  "v": "2",
                },
              ],
            ],
            [
              [
                {
                  "k": "text",
                  "v": "3",
                },
              ],
              [
                {
                  "k": "text",
                  "v": "x | y",
                },
              ],
            ],
          ],
        },
      ]
    `)
    expect(parseMarkdown('a | b\n--- | ---\n1 | 2\n\nafter')).toMatchInlineSnapshot(`
      [
        {
          "head": [
            [
              {
                "k": "text",
                "v": "a",
              },
            ],
            [
              {
                "k": "text",
                "v": "b",
              },
            ],
          ],
          "k": "table",
          "rows": [
            [
              [
                {
                  "k": "text",
                  "v": "1",
                },
              ],
              [
                {
                  "k": "text",
                  "v": "2",
                },
              ],
            ],
          ],
        },
        {
          "c": [
            {
              "k": "text",
              "v": "after",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('| a |\n|---|\n|')).toMatchInlineSnapshot(`
      [
        {
          "head": [
            [
              {
                "k": "text",
                "v": "a",
              },
            ],
          ],
          "k": "table",
          "rows": [
            [
              [],
            ],
          ],
        },
      ]
    `)
    expect(parseMarkdown('x | y\n| - |')).toMatchInlineSnapshot(`
      [
        {
          "head": [
            [
              {
                "k": "text",
                "v": "x",
              },
            ],
            [
              {
                "k": "text",
                "v": "y",
              },
            ],
          ],
          "k": "table",
          "rows": [],
        },
      ]
    `)
    expect(parseMarkdown('x | y\n--|--|\nrow | `c|d`')).toMatchInlineSnapshot(`
      [
        {
          "head": [
            [
              {
                "k": "text",
                "v": "x",
              },
            ],
            [
              {
                "k": "text",
                "v": "y",
              },
            ],
          ],
          "k": "table",
          "rows": [
            [
              [
                {
                  "k": "text",
                  "v": "row",
                },
              ],
              [
                {
                  "k": "text",
                  "v": "\`c",
                },
              ],
              [
                {
                  "k": "text",
                  "v": "d\`",
                },
              ],
            ],
          ],
        },
      ]
    `)
    expect(parseMarkdown('x | y\n- | : | -')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "x | y",
            },
          ],
          "k": "p",
        },
        {
          "items": [
            [
              {
                "k": "text",
                "v": "| : | -",
              },
            ],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
      ]
    `)
    expect(parseMarkdown('| Tên | Giá |\n| :-- | --: |\n| Cà phê | 30k |')).toMatchInlineSnapshot(`
      [
        {
          "head": [
            [
              {
                "k": "text",
                "v": "Tên",
              },
            ],
            [
              {
                "k": "text",
                "v": "Giá",
              },
            ],
          ],
          "k": "table",
          "rows": [
            [
              [
                {
                  "k": "text",
                  "v": "Cà phê",
                },
              ],
              [
                {
                  "k": "text",
                  "v": "30k",
                },
              ],
            ],
          ],
        },
      ]
    `)
  })
  it('stops a paragraph at the next block and never emits raw HTML as markup', () => {
    expect(parseMarkdown('para\n# head\npara2\n- item\npara3\n> q\npara4\n```\ncode\n```\n---\nlast')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "para",
            },
          ],
          "k": "p",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "head",
            },
          ],
          "k": "h",
          "level": 1,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "para2",
            },
          ],
          "k": "p",
        },
        {
          "items": [
            [
              {
                "k": "text",
                "v": "item",
              },
            ],
          ],
          "k": "list",
          "ordered": false,
          "start": 1,
        },
        {
          "c": [
            {
              "k": "text",
              "v": "para3",
            },
          ],
          "k": "p",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "q",
            },
          ],
          "k": "quote",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "para4",
            },
          ],
          "k": "p",
        },
        {
          "k": "code",
          "lang": "",
          "text": "code",
        },
        {
          "k": "hr",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "last",
            },
          ],
          "k": "p",
        },
      ]
    `)
    expect(parseMarkdown('<script>alert(1)</script>\n\n<b>hi</b> [x](javascript:alert(1)) **bold** [ok](https://a.b)')).toMatchInlineSnapshot(`
      [
        {
          "c": [
            {
              "k": "text",
              "v": "<script>alert(1)</script>",
            },
          ],
          "k": "p",
        },
        {
          "c": [
            {
              "k": "text",
              "v": "<b>hi</b> x) ",
            },
            {
              "c": [
                {
                  "k": "text",
                  "v": "bold",
                },
              ],
              "k": "strong",
            },
            {
              "k": "text",
              "v": " ",
            },
            {
              "c": [
                {
                  "k": "text",
                  "v": "ok",
                },
              ],
              "href": "https://a.b",
              "k": "link",
            },
          ],
          "k": "p",
        },
      ]
    `)
  })
})
