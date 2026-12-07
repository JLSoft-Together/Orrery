import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { createI18n } from 'vue-i18n'
import v117 from '../i18n/agent-tools-v117'

const m = vi.hoisted(() => ({ gitStage: vi.fn(), gitUnstage: vi.fn(), gitCommit: vi.fn(), gitPush: vi.fn(), gitPushPreview: vi.fn(), changesStatus: vi.fn() }))
vi.mock('../../../core/lib/preview', () => m)

const { default: TurnCommitFooter } = await import('./TurnCommitFooter.vue')

const i18n = createI18n({ legacy: false, locale: 'en', fallbackLocale: 'en', missingWarn: false, fallbackWarn: false, messages: { en: v117.en } })
const mountIt = (props: Record<string, unknown>) =>
  mount(TurnCommitFooter, { props: { root: 'F:/work/x', paths: ['a.ts'], suggestion: null, summaryState: 'none', ...props }, global: { plugins: [i18n, createPinia()] } })

describe('TurnCommitFooter', () => {
  it('fills the message from the summary and commits nothing on mount', () => {
    const w = mountIt({ suggestion: 'Fix quota bar', summaryState: 'found' })
    expect((w.get('[data-turn-commit-message]').element as HTMLInputElement).value).toBe('Fix quota bar')
    expect(w.find('[data-turn-commit-nosummary]').exists()).toBe(false)
    expect(m.gitStage).not.toHaveBeenCalled()
    expect(m.gitCommit).not.toHaveBeenCalled()
  })

  it('leaves the message empty with a notice when there is no summary, buttons off', () => {
    const w = mountIt({})
    expect((w.get('[data-turn-commit-message]').element as HTMLInputElement).value).toBe('')
    expect(w.find('[data-turn-commit-nosummary]').exists()).toBe(true)
    expect(w.get('[data-turn-commit-submit]').attributes('disabled')).toBeDefined()
    expect(w.get('[data-turn-commit-push]').attributes('disabled')).toBeDefined()
  })

  it('does not overwrite what the user typed when the summary arrives late', async () => {
    const w = mountIt({ summaryState: 'loading' })
    await w.get('[data-turn-commit-message]').setValue('mine')
    await w.setProps({ suggestion: 'From summary', summaryState: 'found' })
    expect((w.get('[data-turn-commit-message]').element as HTMLInputElement).value).toBe('mine')
  })

  it('commits only when the button is pressed', async () => {
    m.gitStage.mockResolvedValue({ ok: true })
    m.gitCommit.mockResolvedValue({ ok: true, hash: 'abcdef123456', subject: 'Fix quota bar' })
    const w = mountIt({ suggestion: 'Fix quota bar', summaryState: 'found' })
    await w.get('[data-turn-commit-submit]').trigger('click')
    await vi.waitFor(() => expect(m.gitCommit).toHaveBeenCalledTimes(1))
    expect(m.gitPush).not.toHaveBeenCalled()
  })
})
