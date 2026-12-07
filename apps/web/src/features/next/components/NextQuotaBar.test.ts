import { beforeEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { i18n } from '../../../i18n'
import { useExtrasStore } from '../../../core/stores/extras'
import { useAccountsStore } from '@features/accounts'
import { useQuotaForecastStore } from '../../quota/quotaForecast'
import { useAccountSamplesStore } from '../stores/accountSamples'
import { useUsageStore } from '@features/usage'
import v117 from '../i18n/next-v117'
import NextQuotaBar from './NextQuotaBar.vue'

i18n.global.mergeLocaleMessage('en', v117.en)
i18n.global.mergeLocaleMessage('vi', v117.vi)

const fresh = (): string => new Date(Date.now() - 60_000).toISOString()

function make() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const extras = useExtrasStore()
  const w = mount(NextQuotaBar, { global: { plugins: [pinia, i18n] } })
  return { w, extras }
}

describe('NextQuotaBar', () => {
  beforeEach(() => localStorage.clear())

  it('renders an empty footer while no agent reports', () => {
    const { w } = make()
    expect(w.find('[data-next-footer]').exists()).toBe(true)
    expect(w.findAll('[data-quota-agent]')).toHaveLength(0)
    expect(w.find('[data-quota-empty]').exists()).toBe(false)
    expect(w.find('[data-palette-hint]').exists()).toBe(true)
    expect(w.find('[data-cli-version]').exists()).toBe(false)
    expect(w.find('[data-next-footer]').text().replace(/Share|Palette|Ctrl\+Shift\+K/g, '').trim()).toBe('')
    expect(w.find('[data-share-chip]').exists()).toBe(true)
  })

  it('renders one cluster per agent with its percentages, reset time only in the tooltip', async () => {
    const { w, extras } = make()
    const reset = new Date(Date.now() + 2 * 3_600_000).toISOString()
    extras.limits = { updatedAt: fresh(), fiveHour: { usedPct: 42, resetsAt: reset }, sevenDay: { usedPct: 91 } }
    extras.codexLimits = { updatedAt: fresh(), fiveHour: { usedPct: 7 } }
    await w.vm.$nextTick()
    const agents = w.findAll('[data-quota-agent]')
    expect(agents.map((a) => a.attributes('data-quota-agent'))).toEqual(['claude', 'codex'])
    expect(agents[0]!.text()).toContain('42%')
    expect(agents[0]!.text()).toContain('91%')
    expect(agents[0]!.text()).not.toContain('reset')
    expect(agents[0]!.element.tagName).toBe('BUTTON')
    expect(agents[0]!.attributes('title')).toContain('reset')
    expect(agents[1]!.findAll('[data-quota]')).toHaveLength(1)
  })

  it('marks an agent stale and leaves a missing one out', async () => {
    const { w, extras } = make()
    extras.limits = { updatedAt: new Date(Date.now() - 40 * 60_000).toISOString(), fiveHour: { usedPct: 10 } }
    await w.vm.$nextTick()
    expect(w.findAll('[data-quota-agent]')).toHaveLength(1)
    expect(w.find('[data-quota-agent="claude"]').attributes('data-stale')).toBe('true')
    expect(w.find('[data-quota-agent="codex"]').exists()).toBe(false)
  })

  it('opens a popover with every window of every agent on click and closes on Escape and outside click', async () => {
    const { w, extras } = make()
    const reset = new Date(Date.now() + 2 * 3_600_000 + 30_000).toISOString()
    extras.limits = { updatedAt: fresh(), fiveHour: { usedPct: 42, resetsAt: reset }, sevenDay: { usedPct: 95 } }
    extras.codexLimits = { updatedAt: new Date(Date.now() - 40 * 60_000).toISOString(), fiveHour: { usedPct: 85 } }
    await w.vm.$nextTick()
    expect(w.find('[data-quota-popover]').exists()).toBe(false)
    await w.find('[data-quota-agent="claude"]').trigger('click')
    const pop = w.find('[data-quota-popover]')
    expect(pop.exists()).toBe(true)
    expect(w.find('[data-quota-agent="claude"]').attributes('aria-expanded')).toBe('true')
    expect(pop.findAll('[data-quota-window]')).toHaveLength(3)
    expect(pop.find('[data-quota-detail="claude"]').text()).toContain('Claude Code')
    expect(pop.find('[data-quota-window="5h"] [data-quota-reset]').text()).toMatch(/2 h/)
    expect(pop.find('[data-quota-window="7d"] [data-quota-level-word]').text()).toBe('Near the limit')
    expect(pop.find('[data-quota-window="5h"] [data-quota-level-word]').text()).toBe('OK')
    expect(pop.find('[data-quota-detail="codex"] [data-quota-level-word]').text()).toBe('Running low')
    expect(pop.find('[data-quota-detail-stale]').exists()).toBe(true)
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await w.vm.$nextTick()
    expect(w.find('[data-quota-popover]').exists()).toBe(false)
    await w.find('[data-quota-agent="codex"]').trigger('click')
    expect(w.find('[data-quota-popover]').exists()).toBe(true)
    document.body.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(w.find('[data-quota-popover]').exists()).toBe(false)
  })

  it('shows a short level word in the footer only for a critical window', async () => {
    const { w, extras } = make()
    extras.limits = { updatedAt: fresh(), fiveHour: { usedPct: 50 }, sevenDay: { usedPct: 95 } }
    await w.vm.$nextTick()
    expect(w.find('[data-quota="5h"] [data-quota-level]').exists()).toBe(false)
    expect(w.find('[data-quota="7d"] [data-quota-level]').exists()).toBe(true)
  })

  it('always shows the 2px track and a word for warn', async () => {
    const { w, extras } = make()
    extras.limits = { updatedAt: fresh(), fiveHour: { usedPct: 30 }, sevenDay: { usedPct: 85 } }
    await w.vm.$nextTick()
    expect(w.find('[data-quota="5h"] [data-quota-track]').classes()).not.toContain('hidden')
    expect(w.find('[data-quota="5h"] [data-quota-track]').classes()).toContain('h-0.5')
    expect(w.find('[data-quota="5h"] [data-quota-level]').exists()).toBe(false)
    expect(w.find('[data-quota="7d"] [data-quota-level]').text()).toBe('Running low')
    expect(w.find('[data-quota="5h"]').text()).toContain('30%')
  })

  it('gives the forecast icon a title', async () => {
    const { w, extras } = make()
    const q = useQuotaForecastStore()
    q.samples = { 'claude:5h': [{ at: Date.now() - 25 * 60_000, pct: 10 }, { at: Date.now() - 1000, pct: 50 }] }
    extras.limits = { updatedAt: fresh(), fiveHour: { usedPct: 50, resetsAt: new Date(Date.now() + 4 * 3_600_000).toISOString() } }
    await w.vm.$nextTick()
    const icon = w.find('[data-quota-forecast-icon]')
    expect(icon.exists()).toBe(true)
    expect(icon.attributes('title')).toContain('Runs out')
  })

  it('lists one row per account when two accounts have numbers, and says so when one has none', async () => {
    const { w, extras } = make()
    const accounts = useAccountsStore()
    accounts.groups = {
      ...accounts.groups,
      claude: {
        pick: 'auto',
        list: [
          { id: 'system', email: 'a.dev@gmail.com', plan: null, loggedIn: true, homeKey: 'system' },
          { id: 'b1', email: 'b.work@company.vn', plan: null, loggedIn: true, homeKey: 'b1' },
          { id: 'c1', email: 'c.none@company.vn', plan: null, loggedIn: true, homeKey: 'c1' },
        ],
      },
    }
    const reset = new Date(Date.now() + 3_600_000).toISOString()
    extras.limits = {
      updatedAt: fresh(),
      fiveHour: { usedPct: 24 },
      byHome: {
        system: { updatedAt: fresh(), fiveHour: { usedPct: 24 }, sevenDay: { usedPct: 41 } },
        b1: { updatedAt: fresh(), fiveHour: { usedPct: 100, resetsAt: reset }, sevenDay: { usedPct: 82 } },
      },
    }
    await w.vm.$nextTick()
    await w.find('[data-quota-agent="claude"]').trigger('click')
    const rows = w.findAll('[data-quota-account]')
    expect(rows.map((r) => r.attributes('data-quota-account'))).toEqual(['system', 'b1', 'c1'])
    expect(rows[0]!.find('[data-quota-account-email]').text()).toBe('a.dev@gmail.com')
    expect(rows[0]!.find('[data-quota-account-5h]').text()).toBe('5h 24%')
    expect(rows[0]!.find('[data-quota-account-7d]').text()).toBe('7d 41%')
    expect(rows[1]!.find('[data-quota-account-exhausted]').text()).toContain('Out of quota')
    expect(rows[2]!.find('[data-quota-account-nodata]').text()).toBe('no data yet')
    expect(w.find('[data-quota-window]').exists()).toBe(false)
    expect(accounts.limitsByHome.claude.b1!.usedPct).toBe(100)
  })

  it('shows burn rate and ETA per account from the last 60 minutes, and hides them without data', async () => {
    const { w, extras } = make()
    const accounts = useAccountsStore()
    accounts.groups = {
      ...accounts.groups,
      claude: {
        pick: 'auto',
        list: [
          { id: 'system', email: 'a.dev@gmail.com', plan: null, loggedIn: true, homeKey: 'system' },
          { id: 'b1', email: 'b.work@company.vn', plan: null, loggedIn: true, homeKey: 'b1' },
        ],
      },
    }
    const reset = new Date(Date.now() + 5 * 3_600_000).toISOString()
    extras.limits = {
      updatedAt: fresh(),
      fiveHour: { usedPct: 70, resetsAt: reset },
      byHome: {
        system: { updatedAt: fresh(), fiveHour: { usedPct: 70, resetsAt: reset } },
        b1: { updatedAt: fresh(), fiveHour: { usedPct: 31, resetsAt: reset } },
      },
    }
    useAccountSamplesStore().samples = { 'claude:system:5h': [{ at: Date.now() - 50 * 60_000, pct: 40 }, { at: Date.now() - 1000, pct: 70 }] }
    await w.vm.$nextTick()
    await w.find('[data-quota-agent="claude"]').trigger('click')
    const rows = w.findAll('[data-quota-account]')
    expect(rows[0]!.find('[data-quota-burn]').text()).toContain('36%/h')
    expect(rows[0]!.find('[data-quota-eta]').text()).toMatch(/~\s*\d+ min|~\s*\d+ h/)
    expect(rows[1]!.find('[data-quota-burn]').exists()).toBe(false)
    expect(rows[1]!.find('[data-quota-eta]').exists()).toBe(false)
    expect(rows[1]!.find('[data-quota-eta-nodata]').text()).toContain('15 min')
  })

  it('shows cost today only when the usage scan has data, and Open Usage switches view', async () => {
    const { w, extras } = make()
    extras.limits = { updatedAt: fresh(), fiveHour: { usedPct: 24 } }
    await w.vm.$nextTick()
    await w.find('[data-quota-agent="claude"]').trigger('click')
    expect(w.find('[data-quota-cost]').exists()).toBe(false)
    const usage = useUsageStore()
    usage.update([{ key: 'k', day: usage.today, model: 'claude-sonnet-4-5', project: 'F:/work/x', input: 1_000_000, output: 0, cacheWrite5m: 0, cacheWrite1h: 0, cacheRead: 0, messages: 1 }] as never)
    await w.vm.$nextTick()
    expect(w.find('[data-quota-cost]').exists()).toBe(true)
    expect(w.find('[data-quota-cost]').text()).toMatch(/\$/)
    await w.find('[data-quota-open-usage]').trigger('click')
    expect(w.find('[data-quota-popover]').exists()).toBe(false)
  })

  it('keeps the plain windows when only one account has numbers', async () => {
    const { w, extras } = make()
    extras.limits = { updatedAt: fresh(), fiveHour: { usedPct: 24 }, byHome: { system: { updatedAt: fresh(), fiveHour: { usedPct: 24 } } } }
    await w.vm.$nextTick()
    await w.find('[data-quota-agent="claude"]').trigger('click')
    expect(w.find('[data-quota-account]').exists()).toBe(false)
    expect(w.find('[data-quota-window]').exists()).toBe(true)
  })
})
