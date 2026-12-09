import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { i18n } from '../../../i18n'
import v117 from '../i18n/next-v117'

const bridge = vi.hoisted(() => ({ cliVersions: vi.fn() }))

vi.mock('../../../core/lib/desktop', async (orig) => ({ ...(await orig<Record<string, unknown>>()), desktop: bridge }))

import { useWorkspaceStore } from '../../workspace'
import { useCliVersionsStore } from '../stores/cliVersions'
import CliVersionChip from './CliVersionChip.vue'

i18n.global.mergeLocaleMessage('en', v117.en)
i18n.global.mergeLocaleMessage('vi', v117.vi)

async function make(versions: { claude: string | null; codex: string | null } | null) {
  bridge.cliVersions.mockResolvedValue(versions)
  const pinia = createPinia()
  setActivePinia(pinia)
  const w = mount(CliVersionChip, { global: { plugins: [pinia, i18n] } })
  await flushPromises()
  return w
}

describe('CliVersionChip', () => {
  beforeEach(() => {
    localStorage.clear()
    bridge.cliVersions.mockReset()
  })

  it('stays hidden when both CLIs match the verified build or no binary exists', async () => {
    expect((await make({ claude: '2.1.289', codex: '0.162.0' })).find('[data-cli-version]').exists()).toBe(false)
    expect((await make({ claude: null, codex: null })).find('[data-cli-version]').exists()).toBe(false)
    expect((await make(null)).find('[data-cli-version]').exists()).toBe(false)
  })

  it('stays hidden when the installed CLIs are newer than the verified build', async () => {
    expect((await make({ claude: '2.1.340', codex: '0.163.0' })).find('[data-cli-version]').exists()).toBe(false)
  })

  it('asks the core once on mount, not on a timer', async () => {
    const w = await make({ claude: '2.1.200', codex: null })
    expect(bridge.cliVersions).toHaveBeenCalledTimes(1)
    await w.find('[data-cli-chip]').trigger('click')
    expect(bridge.cliVersions).toHaveBeenCalledTimes(1)
  })

  it('shows the chip and a popover with installed and verified versions', async () => {
    const w = await make({ claude: '2.1.200', codex: '0.150.0' })
    expect(w.find('[data-cli-chip]').text()).toContain('CLI outdated')
    await w.find('[data-cli-chip]').trigger('click')
    const claude = w.find('[data-cli-row="claude"]')
    expect(claude.text()).toContain('2.1.200')
    expect(claude.text()).toContain('verified 2.1.289')
    expect(w.find('[data-cli-row="codex"]').text()).toContain('verified 0.162.0')
  })

  it('types the update command into a new shell pane without pressing Enter', async () => {
    const w = await make({ claude: '2.1.200', codex: '0.150.0' })
    const ws = useWorkspaceStore()
    await w.find('[data-cli-chip]').trigger('click')
    await w.find('[data-cli-update="claude"]').trigger('click')
    const pane = ws.panes.at(-1)!
    expect(pane.pendingCommand).toBe('claude update')
    expect(pane.pendingTypeOnly).toBe(true)
    expect(w.find('[data-cli-popover]').exists()).toBe(false)
  })

  it('doctor is typed only after the button is pressed, and for the chosen CLI', async () => {
    const w = await make({ claude: '2.1.200', codex: '0.150.0' })
    const ws = useWorkspaceStore()
    const before = ws.panes.length
    await w.find('[data-cli-chip]').trigger('click')
    expect(ws.panes.length).toBe(before)
    await w.find('[data-cli-doctor="codex"]').trigger('click')
    expect(ws.panes.at(-1)!.pendingCommand).toBe('codex doctor')
    expect(ws.panes.at(-1)!.pendingTypeOnly).toBe(true)
  })

  it('check again probes once more', async () => {
    const w = await make({ claude: '2.1.200', codex: null })
    await w.find('[data-cli-chip]').trigger('click')
    bridge.cliVersions.mockResolvedValue({ claude: '2.1.289', codex: null })
    await w.find('[data-cli-refresh]').trigger('click')
    await flushPromises()
    expect(bridge.cliVersions).toHaveBeenCalledTimes(2)
    expect(useCliVersionsStore().outdated).toBe(false)
    expect(w.find('[data-cli-version]').exists()).toBe(false)
  })
})
