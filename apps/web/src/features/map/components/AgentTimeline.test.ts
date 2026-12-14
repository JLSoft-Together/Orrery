import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createI18n } from 'vue-i18n'
import type { Agent, TerminalSession } from '@ccm/shared'
import en from '../../../i18n/en'
import viMessages from '../../../i18n/vi'
import { useAgentsStore } from '../../../core/stores/agents'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useToolSpansStore } from '../../../core/stores/toolSpans'

const findTurnAt = vi.fn(async () => 4096)

vi.mock('../../chat', () => ({
  hasChatView: true,
  findTurnAt: (...a: unknown[]) => (findTurnAt as unknown as (...x: unknown[]) => Promise<number | null>)(...a),
  ChatView: { props: ['target', 'focusTurn', 'active', 'agentLabel'], template: '<div data-chat-stub :data-turn="focusTurn" />' },
}))

import AgentTimeline from './AgentTimeline.vue'

const i18n = createI18n({ legacy: false, locale: 'en', messages: { en, vi: viMessages } })
const T0 = Date.parse('2026-12-15T10:00:00.000Z')
const iso = (s: number) => new Date(T0 + s * 1000).toISOString()

function seed(withSession = true) {
  const agents = useAgentsStore()
  const terminals = useTerminalsStore()
  const spans = useToolSpansStore()
  terminals.upsert({ id: 't1', status: 'working', cwd: '/w', provider: 'claude', ...(withSession ? { claudeSessionId: 'sid-1' } : {}) } as TerminalSession)
  agents.replaceAll([
    { id: 'm', terminalId: 't1', role: 'main', status: 'working', startedAt: iso(0) } as Agent,
    { id: 's1', terminalId: 't1', parentId: 'm', role: 'subagent', status: 'completed', type: 'Explore', description: 'scan the repo', startedAt: iso(10), completedAt: iso(130) } as Agent,
    { id: 's2', terminalId: 't1', parentId: 'm', role: 'subagent', status: 'error', type: 'Plan', startedAt: iso(20), completedAt: iso(60) } as Agent,
  ])
  spans.upsert({ id: 'x1', terminalId: 't1', agentId: 's1', tool: 'Edit', start: iso(20), end: iso(21), path: '/w/a.ts', access: 'edit' })
  spans.upsert({ id: 'x2', terminalId: 't1', agentId: 's1', tool: 'Read', start: iso(22), end: iso(23), path: '/w/b.ts', access: 'read' })
}

const mountIt = () => mount(AgentTimeline, { props: { terminalId: 't1' }, global: { plugins: [i18n], stubs: { Teleport: true } }, attachTo: document.body })

describe('AgentTimeline', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    findTurnAt.mockClear()
    document.body.innerHTML = ''
  })

  it('draws one bar per sub-agent with status text and no token numbers', async () => {
    seed()
    const w = mountIt()
    const bars = w.findAll('[data-timeline-bar]')
    expect(bars.map((b) => b.attributes('data-timeline-bar'))).toEqual(['s1', 's2'])
    expect(bars[0]!.attributes('aria-label')).toContain('Explore')
    expect(bars[1]!.attributes('aria-label')).toMatch(/Plan, .+, /)
    expect(bars[1]!.attributes('data-status')).toBe('error')
    expect(w.text().toLowerCase()).not.toContain('token')
  })

  it('shows duration, calls and files on hover', async () => {
    seed()
    const w = mountIt()
    await w.find('[data-timeline-bar="s1"]').trigger('mouseenter')
    const tip = w.find('[data-timeline-tip]')
    expect(tip.exists()).toBe(true)
    expect(tip.text()).toContain('2 tool calls')
    expect(tip.text()).toContain('/w/a.ts')
    expect(tip.text()).toContain('scan the repo')
    await w.find('[data-timeline-bar="s1"]').trigger('mouseleave')
    expect(w.find('[data-timeline-tip]').exists()).toBe(false)
  })

  it('opens the transcript at the resolved turn when a bar is clicked', async () => {
    seed()
    const w = mountIt()
    await w.find('[data-timeline-bar="s1"]').trigger('click')
    await flushPromises()
    expect(findTurnAt).toHaveBeenCalledWith(expect.objectContaining({ agent: 'claude', session: 'sid-1', cwd: '/w' }), T0 + 10_000)
    expect(document.body.querySelector('[data-chat-stub]')?.getAttribute('data-turn')).toBe('4096')
  })

  it('does nothing on click when the session has no transcript id', async () => {
    seed(false)
    const w = mountIt()
    await w.find('[data-timeline-bar="s1"]').trigger('click')
    await flushPromises()
    expect(findTurnAt).not.toHaveBeenCalled()
    expect(w.find('[data-timeline-bar="s1"]').attributes('aria-disabled')).toBe('true')
  })

  it('shows the empty message without sub-agents', () => {
    useAgentsStore().replaceAll([{ id: 'm', terminalId: 't1', role: 'main', status: 'idle', startedAt: iso(0) } as Agent])
    const w = mountIt()
    expect(w.find('[data-timeline-empty]').exists()).toBe(true)
  })
})
