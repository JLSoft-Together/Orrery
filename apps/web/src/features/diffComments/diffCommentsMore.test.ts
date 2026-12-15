import { describe, expect, it } from 'vitest'
import { parseUnifiedDiff } from '../git/lib/diff'
import { addComment, buildPrompt, COMMENTS_MAX, parseComments, PROMPT_MAX, reconcile, snippetOf, type DiffComment } from './diffComments'

const file = (body: string) => parseUnifiedDiff(`diff --git a/src/a.ts b/src/a.ts\n--- a/src/a.ts\n+++ b/src/a.ts\n${body}`)[0]!
const base = file(`@@ -1,6 +1,7 @@\n line one\n-old two\n+new two\n+new three\n line four\n line five\n+line six\n line seven\n`)
const moved = file(`@@ -1,8 +1,9 @@\n extra a\n extra b\n line one\n-old two\n+new two\n+new three\n line four\n line five\n+line six\n line seven\n`)
const gone = file(`@@ -1,3 +1,3 @@\n line one\n-old two\n+other\n line four\n`)
const labels = { head: 'Review:', removed: '(removed)', more: (n: number) => `${n} more` }
const mk = (over: Partial<DiffComment>): DiffComment => ({ id: 'a', path: 'src/a.ts', side: 'new', from: 2, to: 2, code: 'new two', text: 'note', stale: false, at: 1, ...over })

describe('snippets', () => {
  it('cuts a long range to four lines and an ellipsis', () => {
    expect(snippetOf(base, 'new', 1, 7)).toMatchInlineSnapshot(`
      "line one
      new two
      new three
      line four
      …"
    `)
  })
  it('cuts very long lines at 200 columns', () => {
    const wide = file(`@@ -1 +1 @@\n-x\n+${'é'.repeat(260)}\n`)
    expect(snippetOf(wide, 'new', 1, 1)).toMatchInlineSnapshot(`"éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé…"`)
  })
  it('returns empty text for lines outside the diff or a reversed range', () => {
    expect(snippetOf(base, 'new', 20, 21)).toMatchInlineSnapshot(`""`)
    expect(snippetOf(base, 'new', 3, 2)).toMatchInlineSnapshot(`""`)
    expect(snippetOf(base, 'old', 3, 3)).toMatchInlineSnapshot(`"line four"`)
  })
})

describe('reconcile', () => {
  it('returns null when nothing for that path changed', () => {
    expect(reconcile([mk({})], 'other.ts', base)).toMatchInlineSnapshot(`null`)
    expect(reconcile([mk({})], 'src/a.ts', base)).toMatchInlineSnapshot(`null`)
    expect(reconcile([], 'src/a.ts', base)).toMatchInlineSnapshot(`null`)
  })
  it('follows a unique move of the same code', () => {
    expect(reconcile([mk({})], 'src/a.ts', moved)).toMatchInlineSnapshot(`
      [
        {
          "at": 1,
          "code": "new two",
          "from": 4,
          "id": "a",
          "path": "src/a.ts",
          "side": "new",
          "stale": false,
          "text": "note",
          "to": 4,
        },
      ]
    `)
    expect(reconcile([mk({ from: 2, to: 3, code: 'new two\nnew three' })], 'src/a.ts', moved)).toMatchInlineSnapshot(`
      [
        {
          "at": 1,
          "code": "new two
      new three",
          "from": 4,
          "id": "a",
          "path": "src/a.ts",
          "side": "new",
          "stale": false,
          "text": "note",
          "to": 5,
        },
      ]
    `)
  })
  it('marks a comment stale when its code is gone and clears the flag when it returns', () => {
    expect(reconcile([mk({})], 'src/a.ts', gone)).toMatchInlineSnapshot(`
      [
        {
          "at": 1,
          "code": "new two",
          "from": 2,
          "id": "a",
          "path": "src/a.ts",
          "side": "new",
          "stale": true,
          "text": "note",
          "to": 2,
        },
      ]
    `)
    expect(reconcile([mk({ stale: true })], 'src/a.ts', base)).toMatchInlineSnapshot(`
      [
        {
          "at": 1,
          "code": "new two",
          "from": 2,
          "id": "a",
          "path": "src/a.ts",
          "side": "new",
          "stale": false,
          "text": "note",
          "to": 2,
        },
      ]
    `)
    expect(reconcile([mk({ stale: true })], 'src/a.ts', gone)).toMatchInlineSnapshot(`null`)
  })
  it('keeps comments on the old side and skips comments without code', () => {
    expect(reconcile([mk({ side: 'old', from: 2, to: 2, code: 'old two' }), mk({ id: 'b', code: '' })], 'src/a.ts', base)).toMatchInlineSnapshot(`null`)
    expect(reconcile([mk({ side: 'old', from: 2, to: 2, code: 'old two' })], 'src/a.ts', gone)).toMatchInlineSnapshot(`null`)
  })
  it('does not move when the code appears twice', () => {
    const twice = file(`@@ -1,4 +1,5 @@\n+dup\n line one\n+dup\n line two\n line three\n`)
    expect(reconcile([mk({ from: 9, to: 9, code: 'dup' })], 'src/a.ts', twice)).toMatchInlineSnapshot(`null`)
  })
})

describe('list and prompt limits', () => {
  it('keeps the newest hundred comments', () => {
    const list = Array.from({ length: COMMENTS_MAX }, (_, i) => mk({ id: `c${i}`, at: i }))
    const next = addComment(list, mk({ id: 'last', at: 999 }))
    expect({ n: next.length, first: next[0]!.id, last: next.at(-1)!.id }).toMatchInlineSnapshot(`
      {
        "first": "c1",
        "last": "last",
        "n": 100,
      }
    `)
  })
  it('stops at the prompt limit with a count of the rest', () => {
    const many = Array.from({ length: 80 }, (_, i) => mk({ id: `c${i}`, from: i + 1, to: i + 1, code: 'x'.repeat(60), text: 'y'.repeat(40) }))
    const out = buildPrompt(many, labels)
    expect({ len: out.length, max: PROMPT_MAX, tail: out.slice(-24) }).toMatchInlineSnapshot(`
      {
        "len": 5975,
        "max": 6000,
        "tail": "yyyyyyyyyyyyyyy

      37 more",
      }
    `)
  })
  it('sorts by path, new before old, line and time', () => {
    const out = buildPrompt(
      [mk({ id: '1', path: 'b.ts' }), mk({ id: '2', path: 'a.ts', side: 'old', code: '' }), mk({ id: '3', path: 'a.ts', from: 5, to: 5, code: '' }), mk({ id: '4', path: 'a.ts', from: 5, to: 5, code: '', at: 0, text: 'earlier' }), mk({ id: '5', path: 'Ä.ts', code: '' })],
      labels,
    )
    expect(out).toMatchInlineSnapshot(`
      "Review:

      1. a.ts:5
         earlier

      2. a.ts:5
         note

      3. a.ts:2 (removed)
         note

      4. Ä.ts:2
         note

      5. b.ts:2
         \`\`\`
         new two
         \`\`\`
         note"
    `)
  })
  it('indents CRLF text and keeps blank lines empty', () => {
    expect(buildPrompt([mk({ code: 'a\r\n\r\nb', text: ' one\r\n\r\ntwo ' })], labels)).toMatchInlineSnapshot(`
      "Review:

      1. src/a.ts:2
         \`\`\`
         a

         b
         \`\`\`
         one

         two"
    `)
  })
  it('returns an empty prompt when every comment is blank', () => {
    expect(buildPrompt([mk({ text: ' ' }), mk({ text: '' })], labels)).toMatchInlineSnapshot(`""`)
    expect(buildPrompt([], labels)).toMatchInlineSnapshot(`""`)
  })
})

describe('parseComments', () => {
  it('reads nothing from empty, broken or non array input', () => {
    expect(parseComments(null)).toMatchInlineSnapshot(`[]`)
    expect(parseComments('')).toMatchInlineSnapshot(`[]`)
    expect(parseComments('{')).toMatchInlineSnapshot(`[]`)
    expect(parseComments('{"a":1}')).toMatchInlineSnapshot(`[]`)
  })
  it('skips malformed entries and normalises the rest', () => {
    const raw = JSON.stringify([
      null,
      1,
      { id: 'a', path: 'p', text: 't', from: 3, to: 1 },
      { id: 'b', path: 'p', text: 't', from: 0, to: 4 },
      { id: 'c', path: 'p', text: 't', from: 1.5, to: 2 },
      { id: 'd', path: 'p', text: 't', from: 2, to: 2, side: 'old', code: 5, stale: 'yes', at: 'x' },
      { id: 'e', path: 'p', text: 't', from: 2, to: 2, side: 'old', code: 'c', stale: true, at: 7 },
      { path: 'p', text: 't', from: 2, to: 2 },
      { id: 'f', path: 'p', text: 9, from: 2, to: 2 },
      { id: 'g', path: 'p', text: 't', from: 4, to: 0 },
    ])
    expect(parseComments(raw)).toMatchInlineSnapshot(`
      [
        {
          "at": 0,
          "code": "",
          "from": 1,
          "id": "a",
          "path": "p",
          "side": "new",
          "stale": false,
          "text": "t",
          "to": 3,
        },
        {
          "at": 0,
          "code": "",
          "from": 2,
          "id": "d",
          "path": "p",
          "side": "old",
          "stale": false,
          "text": "t",
          "to": 2,
        },
        {
          "at": 7,
          "code": "c",
          "from": 2,
          "id": "e",
          "path": "p",
          "side": "old",
          "stale": true,
          "text": "t",
          "to": 2,
        },
        {
          "at": 0,
          "code": "",
          "from": 0,
          "id": "g",
          "path": "p",
          "side": "new",
          "stale": false,
          "text": "t",
          "to": 4,
        },
      ]
    `)
  })
  it('keeps only the newest hundred', () => {
    const raw = JSON.stringify(Array.from({ length: 130 }, (_, i) => ({ id: `c${i}`, path: 'p', text: 't', from: 1, to: 1 })))
    const out = parseComments(raw)
    expect({ n: out.length, first: out[0]!.id }).toMatchInlineSnapshot(`
      {
        "first": "c30",
        "n": 100,
      }
    `)
  })
})
