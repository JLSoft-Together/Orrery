import { describe, expect, it } from 'vitest'
import { CHIP_CLIP, chipHead, clipText, elapsedParts, rowStatusOf, rowToolLine, toolLine } from './rowText'

describe('rowText', () => {
  it('maps rail states to 4 statuses', () => {
    expect(rowStatusOf('failed')).toBe('error')
    expect(rowStatusOf('asked')).toBe('waiting')
    expect(rowStatusOf('working')).toBe('working')
    expect(rowStatusOf('subagents')).toBe('working')
    expect(rowStatusOf('starting')).toBe('working')
    expect(rowStatusOf('done')).toBe('idle')
    expect(rowStatusOf('parked')).toBe('idle')
  })

  it('splits elapsed time into one unit', () => {
    expect(elapsedParts(0)).toBeNull()
    expect(elapsedParts(38_000)).toEqual({ unit: 's', n: 38 })
    expect(elapsedParts(4 * 60_000 + 20_000)).toEqual({ unit: 'm', n: 4 })
    expect(elapsedParts(3 * 3600_000)).toEqual({ unit: 'h', n: 3 })
    expect(elapsedParts(50 * 3600_000)).toEqual({ unit: 'd', n: 2 })
  })

  it('shows the tool only while working', () => {
    expect(rowToolLine({ state: 'working', tool: 'Edit src/app.ts', waitText: null, stateText: 'x' })).toBe('Edit src/app.ts')
    expect(rowToolLine({ state: 'asked', tool: null, waitText: 'Cần duyệt', stateText: null })).toBe('Cần duyệt')
    expect(rowToolLine({ state: 'idle', tool: 'Edit', waitText: null, stateText: 'Rảnh' })).toBeNull()
  })

  it('joins the tool name and its summary', () => {
    expect(toolLine('Edit', 'relay_wrangler.rs')).toBe('Edit relay_wrangler.rs')
    expect(toolLine('Bash', '  npm   test ')).toBe('Bash npm test')
    expect(toolLine('Read', 'Read')).toBe('Read')
    expect(toolLine('Grep', undefined)).toBe('Grep')
    expect(toolLine(undefined, 'cart.ts')).toBe('cart.ts')
    expect(toolLine(null, '')).toBeNull()
  })

  it('clips long text to the chip width', () => {
    expect(clipText('short')).toBe('short')
    const long = 'Bash npm run qa -- --no-e2e --jobs=2 --base=origin/master'
    const clipped = clipText(long)
    expect([...clipped]).toHaveLength(CHIP_CLIP)
    expect(clipped.endsWith('…')).toBe(true)
    expect(clipText('ừ'.repeat(45))).toHaveLength(CHIP_CLIP)
  })

  it('puts the running tool in the chip, the status word otherwise', () => {
    expect(chipHead({ state: 'working', tool: 'Edit cart.ts' }, 'Đang chạy')).toBe('Edit cart.ts')
    expect(chipHead({ state: 'working', tool: null }, 'Đang chạy')).toBe('Đang chạy')
    expect(chipHead({ state: 'asked', tool: 'Edit cart.ts' }, 'Chờ')).toBe('Chờ')
  })
})
