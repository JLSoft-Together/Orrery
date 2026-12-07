import { describe, expect, it } from 'vitest'
import { errorPrompt } from './prAgent'

describe('errorPrompt', () => {
  it('wraps the log lines in a fence under a one line head', () => {
    expect(errorPrompt('CI failed', 'test', 'feat/x', ['FAIL a', 'expected 200'])).toBe('CI failed test (feat/x)\n```\nFAIL a\nexpected 200\n```\n')
  })
  it('uses a longer fence when the log has backticks', () => {
    const out = errorPrompt('CI failed', 'lint', 'b', ['```ts', 'x', '```'])
    expect(out.startsWith('CI failed lint (b)\n````\n')).toBe(true)
    expect(out.endsWith('\n````\n')).toBe(true)
  })
  it('drops trailing blank lines and normalises CRLF', () => {
    expect(errorPrompt('H', 'j', 'b', ['a\r\n', '', ''])).toBe('H j (b)\n```\na\n```\n')
  })
})

import { fixPrompt, tailLines } from './prAgent'

describe('tailLines', () => {
  it('keeps the last lines and drops trailing blanks', () => {
    const lines = Array.from({ length: 100 }, (_, i) => `l${i}`)
    const out = tailLines([...lines, '', ' '], 80)
    expect(out).toHaveLength(80)
    expect(out[0]).toBe('l20')
    expect(out.at(-1)).toBe('l99')
  })
  it('splits embedded newlines and returns [] for an empty log', () => {
    expect(tailLines(['a\r\nb', 'c'])).toEqual(['a', 'b', 'c'])
    expect(tailLines([])).toEqual([])
    expect(tailLines(['', '  '])).toEqual([])
  })
})

describe('fixPrompt', () => {
  it('puts the head above a fenced log', () => {
    expect(fixPrompt('Fix failing check "t".', ['FAIL a'])).toBe('Fix failing check "t".\n```\nFAIL a\n```\n')
  })
})
