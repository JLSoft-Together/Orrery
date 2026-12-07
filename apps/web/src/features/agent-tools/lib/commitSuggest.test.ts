import { describe, expect, it } from 'vitest'
import { COMMIT_SUBJECT_MAX, suggestCommitMessage } from './commitSuggest'

describe('suggestCommitMessage', () => {
  it('takes the first line of the summary', () => {
    expect(suggestCommitMessage('Fixed the quota bar render loop.\n\nChanged 3 files.')).toBe('Fixed the quota bar render loop')
  })

  it('skips blank lines, headings marks, bullets, emphasis and code fences', () => {
    expect(suggestCommitMessage('\n\n## **Fix** `quota` bar\nmore')).toBe('Fix quota bar')
    expect(suggestCommitMessage('```\ncode\n```\n- Updated [docs](http://x.y) now')).toBe('Updated docs now')
  })

  it('cuts to 72 characters at a word boundary', () => {
    const long = 'Rewrite the quota bar so it only renders when the version counter changes and never on deep watch'
    const out = suggestCommitMessage(long)
    expect(out.length).toBeLessThanOrEqual(COMMIT_SUBJECT_MAX)
    expect(long.startsWith(out)).toBe(true)
    expect(out.endsWith(' ')).toBe(false)
  })

  it('cuts a single long word hard', () => {
    expect(suggestCommitMessage('x'.repeat(200))).toHaveLength(COMMIT_SUBJECT_MAX)
  })

  it('returns empty without a summary', () => {
    expect(suggestCommitMessage(null)).toBe('')
    expect(suggestCommitMessage(undefined)).toBe('')
    expect(suggestCommitMessage('   \n\n')).toBe('')
    expect(suggestCommitMessage('```\nonly code\n```')).toBe('')
  })
})
