import { describe, expect, it } from 'vitest'
import type { JinGlossaryRow } from '../../../core/lib/jinKit'
import { parseUnifiedDiff } from './diff'
import { buildRules, groupHits, scanDiff, scanLine, termsOf } from './glossaryScan'

const ROWS: JinGlossaryRow[] = [
  { avoid: 'trần', use: 'max', strict: true },
  { avoid: 'watchdog', use: 'deadline chờ <cái gì> · timer timeout', strict: true },
  { avoid: 'kho, bộ đệm', use: '**cache**', strict: false },
  { avoid: '— (em dash)', use: ', hoặc -', strict: true },
  { avoid: 'chiếu / phát', use: 'show', strict: true },
]

describe('termsOf', () => {
  it('splits on comma, slash and middle dot, drops notes and symbol-only terms', () => {
    expect(termsOf('đi tìm, tìm kiếm, gọi lấy')).toEqual(['đi tìm', 'tìm kiếm', 'gọi lấy'])
    expect(termsOf('chiếu / phát')).toEqual(['chiếu', 'phát'])
    expect(termsOf('— (em dash)')).toEqual([])
    expect(termsOf('· (chấm giữa)')).toEqual([])
    expect(termsOf('**kho**')).toEqual(['kho'])
  })
})

describe('buildRules', () => {
  it('keeps strict rows only and strips markdown from the replacement', () => {
    const rules = buildRules(ROWS)
    expect(rules.map((r) => r.term)).toEqual(['trần', 'watchdog', 'chiếu', 'phát'])
    expect(rules[1]!.use).toBe('deadline chờ <cái gì> · timer timeout')
  })

  it('does not repeat a term', () => {
    expect(buildRules([...ROWS, { avoid: 'Trần', use: 'max', strict: true }])).toHaveLength(4)
  })
})

describe('scanLine', () => {
  const rules = buildRules(ROWS)

  it('matches whole words, case-insensitive', () => {
    expect(scanLine('Giới hạn trần 10s', rules).map((r) => r.term)).toEqual(['trần'])
    expect(scanLine('Watchdog hết giờ', rules).map((r) => r.term)).toEqual(['watchdog'])
    expect(scanLine('trần nhà', rules)).toHaveLength(1)
  })

  it('does not match inside a longer word', () => {
    expect(scanLine('chiếuxạ', rules)).toEqual([])
    expect(scanLine('mywatchdogx', rules)).toEqual([])
  })

  it('skips backtick and quoted text', () => {
    expect(scanLine('gọi `watchdog` ở đây', rules)).toEqual([])
    expect(scanLine('từ "trần" bị cấm', rules)).toEqual([])
    expect(scanLine('từ “trần” bị cấm', rules)).toEqual([])
  })
})

const DIFF = `diff --git a/doc.md b/doc.md
--- a/doc.md
+++ b/doc.md
@@ -1,2 +1,4 @@
 giữ nguyên trần cũ
-bỏ dòng trần
+dòng mới có trần 5s
+dòng sạch
+watchdog ở đây
diff --git a/yarn.lock b/yarn.lock
--- a/yarn.lock
+++ b/yarn.lock
@@ -1 +1,2 @@
 a
+trần
`

describe('scanDiff', () => {
  const rules = buildRules(ROWS)

  it('reports added lines only, with new line numbers, and skips lock files', () => {
    const hits = scanDiff(parseUnifiedDiff(DIFF), rules)
    expect(hits.map((h) => [h.path, h.line, h.term, h.use])).toEqual([
      ['doc.md', 2, 'trần', 'max'],
      ['doc.md', 4, 'watchdog', 'deadline chờ <cái gì> · timer timeout'],
    ])
  })

  it('caps the number of hits and handles no rules', () => {
    expect(scanDiff(parseUnifiedDiff(DIFF), rules, 1)).toHaveLength(1)
    expect(scanDiff(parseUnifiedDiff(DIFF), [])).toEqual([])
  })
})

describe('groupHits', () => {
  it('groups by file in first-seen order', () => {
    const h = (path: string, line: number) => ({ path, line, term: 't', use: 'u', text: '' })
    expect(groupHits([h('a', 1), h('b', 2), h('a', 3)]).map((g) => [g.path, g.hits.length])).toEqual([['a', 2], ['b', 1]])
  })
})
