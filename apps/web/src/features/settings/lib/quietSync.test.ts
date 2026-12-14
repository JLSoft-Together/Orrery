import { describe, expect, it } from 'vitest'
import { DEFAULT_QUIET } from '@ccm/shared'
import { markQuietMigrated, planQuietMerge, QUIET_MIGRATED_KEY, quietMigrated, sameQuiet, telegramKinds } from './quietSync'

const on = (from: string, to: string) => ({ enabled: true, from, to })
const off = (from: string, to: string) => ({ enabled: false, from, to })

describe('planQuietMerge', () => {
  it('keeps the toast quiet hours when they are on and pushes them to Telegram', () => {
    const p = planQuietMerge(on('22:00', '07:00'), on('23:00', '06:00'))
    expect(p.quiet).toEqual(on('22:00', '07:00'))
    expect(p.pushToast).toBe(false)
    expect(p.pushTelegram).toBe(true)
  })

  it('adopts the Telegram hours when only Telegram had them on, so nothing is lost', () => {
    const p = planQuietMerge(off(DEFAULT_QUIET.from, DEFAULT_QUIET.to), on('23:30', '06:30'))
    expect(p.quiet).toEqual(on('23:30', '06:30'))
    expect(p.pushToast).toBe(true)
    expect(p.pushTelegram).toBe(false)
  })

  it('adopts custom Telegram times when both are off and the toast side is untouched', () => {
    const p = planQuietMerge({ ...DEFAULT_QUIET }, off('21:00', '05:00'))
    expect(p.quiet).toEqual(off('21:00', '05:00'))
    expect(p.pushToast).toBe(true)
  })

  it('keeps custom toast times when both are off', () => {
    const p = planQuietMerge(off('20:00', '04:00'), off('23:00', '07:00'))
    expect(p.quiet).toEqual(off('20:00', '04:00'))
    expect(p.pushToast).toBe(false)
    expect(p.pushTelegram).toBe(true)
  })

  it('does nothing when Telegram is absent or already equal', () => {
    expect(planQuietMerge(on('22:00', '07:00'), null)).toEqual({ quiet: on('22:00', '07:00'), pushToast: false, pushTelegram: false })
    const same = planQuietMerge(on('22:00', '07:00'), on('22:00', '07:00'))
    expect(same.pushToast || same.pushTelegram).toBe(false)
    expect(sameQuiet(on('1', '2'), on('1', '2'))).toBe(true)
  })
})

describe('migration marker', () => {
  it('is versioned and set once', () => {
    let v: string | null = null
    const s = { getItem: () => v, setItem: (_k: string, val: string) => void (v = val) }
    expect(QUIET_MIGRATED_KEY).toMatch(/\.v2$/)
    expect(quietMigrated(s)).toBe(false)
    markQuietMigrated(s)
    expect(quietMigrated(s)).toBe(true)
    expect(quietMigrated(null)).toBe(false)
  })
})

describe('telegramKinds', () => {
  it('lists the kinds Telegram reports', () => {
    expect(telegramKinds(null)).toEqual([])
    expect(telegramKinds({ waiting: true, alerts: false, digest: true, summary: { enabled: true } })).toEqual(['waiting', 'digest', 'summary'])
    expect(telegramKinds({ waiting: false, alerts: false, digest: false, summary: { enabled: false } })).toEqual([])
  })
})
