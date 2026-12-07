import { defineComponent, h, type Component } from 'vue'
import type { TerminalSession } from '@ccm/shared'
import { applyTheme } from '../../core/lib/themes'

export const NOW = Date.parse('2026-12-07T10:00:00Z')

const noopUnsub = (): (() => void) => () => undefined

export function fakeDesktop(overrides: Record<string, unknown> = {}): void {
  const bridge: Record<string, unknown> = {
    platform: 'win32',
    onAccountsLogin: noopUnsub,
    onAccountsChanged: noopUnsub,
  }
  for (const [key, value] of Object.entries(overrides)) {
    bridge[key] = typeof value === 'function' ? value : () => Promise.resolve(value)
  }
  ;(window as unknown as { ccmDesktop?: unknown }).ccmDesktop = bridge
}

export function setTheme(id: string): void {
  const root = document.documentElement
  root.setAttribute('data-ui', 'classic')
  applyTheme(root, id)
}

export function seedTerminals(n: number): TerminalSession[] {
  return Array.from({ length: n }, (_, i) => ({
    id: `term-${i + 1}`,
    title: `session ${i + 1}`,
    status: i % 2 ? 'idle' : 'busy',
    cwd: `F:\work\demo${i + 1}`,
    provider: i % 3 === 2 ? 'codex' : 'claude',
    startedAt: new Date(NOW - (n - i) * 60_000).toISOString(),
  })) as TerminalSession[]
}

export const waitFor = async (test: () => boolean, ms = 4000): Promise<void> => {
  for (let waited = 0; !test() && waited < ms; waited += 25) await new Promise((r) => setTimeout(r, 25))
  if (!test()) throw new Error('scene wait timeout')
}

export const clickSel = async (root: ParentNode, selector: string): Promise<void> => {
  await waitFor(() => !!root.querySelector(selector))
  root.querySelector<HTMLElement>(selector)!.click()
  await new Promise((r) => setTimeout(r, 60))
}

export const SAMPLE_EMAILS = { dev: 'a.dev@gmail.com', work: 'b.work@company.vn', old: 'c.old@gmail.com' } as const

export const framed = (body: Component, cls = 'mx-auto max-w-2xl p-4'): Component => defineComponent({ render: () => h('div', { class: cls }, [h(body)]) })
