import { describe, expect, it } from 'vitest'
import { cap, fold, joinPath, matchFiles, matchText, parsePrefix, searchable } from './paletteSearch'

const nfd = (s: string): string => s.normalize('NFD')
const items = [
  searchable('Đổi ngôn ngữ', 'đổi', 'language'),
  searchable('Làm sạch bộ nhớ', 'dọn dẹp'),
  searchable('Âm báo', 'âm thanh', 'sound'),
  searchable(nfd('Ngắt kết nối'), 'disconnect'),
  searchable('Mở cài đặt', 'preferences'),
  searchable('Đặt lại', 'reset'),
  searchable('Đường dẫn', 'path'),
  searchable('Dán', 'paste'),
]
const labels = (q: string): string[] => matchText(items, q).map((i) => i.label.normalize('NFC'))

describe('fold Vietnamese', () => {
  it('drops tone marks and vowel hats', () => {
    expect(fold('Ngôn ngữ Việt')).toMatchInlineSnapshot(`"ngon ngu viet"`)
  })
  it('turns đ into d in either case', () => {
    expect(fold('Đường đi')).toMatchInlineSnapshot(`"duong di"`)
  })
  it('folds composed and decomposed forms alike', () => {
    expect(fold(nfd('Tiếng Việt'))).toBe(fold('Tiếng Việt'))
    expect(fold(nfd('Tiếng Việt'))).toMatchInlineSnapshot(`"tieng viet"`)
  })
  it('keeps plain ascii and digits', () => {
    expect(fold('Theme 2 - Dracula')).toMatchInlineSnapshot(`"theme 2 - dracula"`)
  })
  it('folds other Latin accents', () => {
    expect(fold('Crème brûlée Ñandú')).toMatchInlineSnapshot(`"creme brulee nandu"`)
  })
})

describe('matchText Vietnamese', () => {
  it('matches an accented query exactly', () => {
    expect(labels('đổi')).toMatchInlineSnapshot(`
      [
        "Đổi ngôn ngữ",
      ]
    `)
  })
  it('matches a plain query against accented labels', () => {
    expect(labels('doi')).toMatchInlineSnapshot(`
      [
        "Đổi ngôn ngữ",
      ]
    `)
  })
  it('does not let an accented query hit other accents', () => {
    expect(labels('âm')).toMatchInlineSnapshot(`
      [
        "Âm báo",
      ]
    `)
  })
  it('lets a plain query hit every accent', () => {
    expect(labels('am')).toMatchInlineSnapshot(`
      [
        "Âm báo",
        "Làm sạch bộ nhớ",
      ]
    `)
  })
  it('requires every word', () => {
    expect(labels('ngon ngu')).toMatchInlineSnapshot(`
      [
        "Đổi ngôn ngữ",
      ]
    `)
    expect(labels('ngon xyz')).toMatchInlineSnapshot(`[]`)
  })
  it('matches a decomposed query', () => {
    expect(labels(nfd('ngắt'))).toMatchInlineSnapshot(`
      [
        "Ngắt kết nối",
      ]
    `)
  })
  it('matches decomposed labels with a composed query', () => {
    expect(labels('ngắt kết')).toMatchInlineSnapshot(`
      [
        "Ngắt kết nối",
      ]
    `)
  })
  it('falls back to plain matching when the accented query hits nothing', () => {
    expect(labels('dặt')).toMatchInlineSnapshot(`
      [
        "Mở cài đặt",
        "Đặt lại",
      ]
    `)
  })
  it('keeps d and đ apart in an exact query', () => {
    expect(labels('đ')).toMatchInlineSnapshot(`
      [
        "Đổi ngôn ngữ",
        "Mở cài đặt",
        "Đặt lại",
        "Đường dẫn",
      ]
    `)
    expect(labels('d')).toMatchInlineSnapshot(`
      [
        "Đổi ngôn ngữ",
        "Mở cài đặt",
        "Đặt lại",
        "Đường dẫn",
        "Dán",
        "Làm sạch bộ nhớ",
        "Âm báo",
        "Ngắt kết nối",
      ]
    `)
  })
  it('searches the hint words too', () => {
    expect(labels('dọn dẹp')).toMatchInlineSnapshot(`
      [
        "Làm sạch bộ nhớ",
      ]
    `)
    expect(labels('don dep')).toMatchInlineSnapshot(`
      [
        "Làm sạch bộ nhớ",
      ]
    `)
  })
  it('ranks word starts before inner matches', () => {
    expect(labels('a')).toMatchInlineSnapshot(`
      [
        "Âm báo",
        "Làm sạch bộ nhớ",
        "Ngắt kết nối",
        "Mở cài đặt",
        "Đặt lại",
        "Đường dẫn",
        "Dán",
        "Đổi ngôn ngữ",
      ]
    `)
  })
  it('returns everything for an empty or blank query', () => {
    expect(labels('')).toHaveLength(items.length)
    expect(labels('   ')).toHaveLength(items.length)
  })
})

describe('palette prefixes with Vietnamese text', () => {
  it('keeps accents in the query after a prefix', () => {
    expect(parsePrefix('>đổi ngôn ngữ')).toMatchInlineSnapshot(`
      {
        "mode": "actions",
        "text": "đổi ngôn ngữ",
      }
    `)
    expect(parsePrefix('@ Việt Nam ')).toMatchInlineSnapshot(`
      {
        "mode": "sessions",
        "text": "Việt Nam",
      }
    `)
  })
})

describe('palette helpers', () => {
  it('caps a long group and reports the hidden count', () => {
    expect(cap([1, 2, 3, 4, 5, 6, 7], false, 5)).toMatchInlineSnapshot(`
      {
        "hidden": 2,
        "shown": [
          1,
          2,
          3,
          4,
          5,
        ],
      }
    `)
    expect(cap([1, 2, 3, 4, 5, 6, 7], true, 5)).toMatchInlineSnapshot(`
      {
        "hidden": 0,
        "shown": [
          1,
          2,
          3,
          4,
          5,
          6,
          7,
        ],
      }
    `)
    expect(cap([1, 2, 3], false, 5)).toMatchInlineSnapshot(`
      {
        "hidden": 0,
        "shown": [
          1,
          2,
          3,
        ],
      }
    `)
    expect(cap([1, 2, 3, 4, 5, 6], false)).toMatchInlineSnapshot(`
      {
        "hidden": 1,
        "shown": [
          1,
          2,
          3,
          4,
          5,
        ],
      }
    `)
  })
  it('joins a relative path with the separator of the root', () => {
    expect(joinPath('C:\\work\\app\\', 'src/a/b.ts')).toMatchInlineSnapshot(`"C:\\work\\app\\src\\a\\b.ts"`)
    expect(joinPath('/home/me/app//', 'src/a.ts')).toMatchInlineSnapshot(`"/home/me/app/src/a.ts"`)
    expect(joinPath('/r', 'x')).toMatchInlineSnapshot(`"/r/x"`)
  })
  it('ranks quick open files and keeps the line', () => {
    const files = ['src/app.ts', 'src/App.vue', 'docs/Đơn hàng.md', 'README.md']
    expect(matchFiles(files, 'app.ts:42')).toMatchInlineSnapshot(`
      {
        "hits": [
          {
            "item": "src/app.ts",
            "positions": [
              4,
              5,
              6,
              7,
              8,
              9,
            ],
            "score": 72.6,
          },
        ],
        "line": 42,
      }
    `)
    expect(matchFiles(files, 'a', { min: 2 })).toMatchInlineSnapshot(`
      {
        "hits": [],
      }
    `)
    expect(matchFiles(files, 'md', { limit: 1 })).toMatchInlineSnapshot(`
      {
        "hits": [
          {
            "item": "README.md",
            "positions": [
              7,
              8,
            ],
            "score": 17.47,
          },
        ],
        "line": undefined,
      }
    `)
    expect(matchFiles(files, 'đơn')).toMatchInlineSnapshot(`
      {
        "hits": [
          {
            "item": "docs/Đơn hàng.md",
            "positions": [
              5,
              6,
              7,
            ],
            "score": 39.43,
          },
        ],
        "line": undefined,
      }
    `)
  })
})
