import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { sanitizePaneLinks, type PtyPreset } from '@ccm/shared'

describe('Telegram typed by main and pane links', () => {
  let onEvent: ((e: unknown) => void) | null = null

  async function boot() {
    vi.resetModules()
    setActivePinia(createPinia())
    onEvent = null
    ;(window as unknown as { ccmDesktop: unknown }).ccmDesktop = {
      platform: 'win32',
      onOrrery: () => undefined,
      telegramPanes: async () => true,
      onTelegram: (h: (e: unknown) => void) => {
        onEvent = h
        return () => undefined
      },
    }
    const mod = await import('./useTelegramInbound')
    const store = await import('../../workspace/stores/workspace')
    const toasts = await import('../../../core/stores/toasts')
    mod.installTelegramInbound()
    return { mod, ws: store.useWorkspaceStore(), toasts: toasts.useToastsStore() }
  }

  let ctx: Awaited<ReturnType<typeof boot>>

  beforeEach(async () => {
    localStorage.clear()
    sessionStorage.clear()
    ctx = await boot()
  })

  function pane(preset: PtyPreset, id: string) {
    const p = ctx.ws.open(preset, 'C:\\work\\A')
    ctx.ws.update(p.key, { sessionId: `pty-${id}`, terminalId: `term-${id}`, state: 'running', agentSessionId: '0f8fad5b-d9cb-469f-a165-70867728950e' })
    return ctx.ws.panes.find((x) => x.key === p.key)!
  }

  it('links carry the preset and a busy flag while a prompt is pending', () => {
    const a = pane('claude', 'a')
    expect(ctx.mod.paneLinks(ctx.ws.panes)[0]).toMatchObject({ pane: 'pty-a', terminal: 'term-a', preset: 'claude' })
    expect(ctx.mod.paneLinks(ctx.ws.panes)[0]?.busy).toBeUndefined()
    ctx.ws.update(a.key, { prefill: 'hi' })
    expect(ctx.mod.paneLinks(ctx.ws.panes)[0]?.busy).toBe(true)
    expect(sanitizePaneLinks(ctx.mod.paneLinks(ctx.ws.panes))?.[0]).toMatchObject({ preset: 'claude', busy: true })
    expect(sanitizePaneLinks([{ agent: '0f8fad5b-d9cb-469f-a165-70867728950e', preset: 'evil', busy: 'yes' }])?.[0]).toEqual({ agent: '0f8fad5b-d9cb-469f-a165-70867728950e' })
  })

  it('a message main typed into a pane shows a toast', () => {
    pane('claude', 'b')
    expect(onEvent).not.toBeNull()
    onEvent!({ typed: { terminalId: 'term-b', pane: 'pty-b', name: 'A', from: 'Jin', text: 'fix the bug' } })
    expect(ctx.toasts.list.some((t) => t.detail === 'fix the bug')).toBe(true)
    onEvent!({ state: {} })
  })

  it('a shell pane counts as an agent pane while claude or codex typed in it is live', () => {
    const sh = pane('shell', 'c')
    expect(ctx.mod.paneLinks(ctx.ws.panes)).toEqual([])
    expect(ctx.ws.sessionPanes('C:\\work\\A')).toEqual([])
    ctx.ws.update(sh.key, { agent: 'claude' })
    expect(ctx.mod.paneLinks(ctx.ws.panes)[0]).toMatchObject({ pane: 'pty-c', terminal: 'term-c', preset: 'claude' })
    expect(ctx.ws.sessionPanes('C:\\work\\A').map((p) => p.key)).toEqual([sh.key])
    ctx.ws.update(sh.key, { agent: 'codex' })
    expect(ctx.mod.paneLinks(ctx.ws.panes)[0]).toMatchObject({ preset: 'codex' })
    ctx.ws.update(sh.key, { agent: undefined })
    expect(ctx.mod.paneLinks(ctx.ws.panes)).toEqual([])
    expect(ctx.ws.sessionPanes('C:\\work\\A')).toEqual([])
  })
})
