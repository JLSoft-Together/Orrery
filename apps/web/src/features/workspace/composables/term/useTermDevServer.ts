import { computed, onBeforeUnmount, ref } from 'vue'
import { DevServerDetector, devUrlLabel, rememberDevUrl } from '@features/resources'
import { useSettingsStore } from '../../../../core/stores/settings'
import { devScanSlice } from '../../lib/devServerUrl'
import { DevChipGate } from '../../lib/devChipGate'
import { useWorkspaceStore } from '../../stores/workspace'
import type { TermPaneProps } from './types'

export interface TermDevInputs {
  shell: () => boolean
  cwd: () => string | undefined
  idle: () => boolean
  marksOn: () => boolean
  runningId: () => number | null
  addServer: (label: string) => void
}

export function useTermDevServer(props: TermPaneProps, o: TermDevInputs) {
  const workspace = useWorkspaceStore()
  const settings = useSettingsStore()
  const devUrls = ref<string[]>([])
  const devGate = new DevChipGate()
  let devBindTimer: ReturnType<typeof setTimeout> | null = null
  onBeforeUnmount(() => devBindTimer && clearTimeout(devBindTimer))
  const dev = new DevServerDetector()
  const decoder = new TextDecoder('utf-8')

  function feedDev(bytes: Uint8Array): void {
    if (!o.shell()) return
    const found = dev.feed(decoder.decode(devScanSlice(bytes), { stream: true }))
    if (!found.length) return
    devUrls.value = [...devUrls.value, ...found]
    bindDevGate(8)
    if (o.marksOn()) o.addServer(devUrlLabel(found[0]!))
    for (const url of found) rememberDevUrl(o.cwd() ?? '', url)
    if (settings.devPreviewAutoOpen && props.pane.state === 'running') {
      for (const url of found) workspace.autoOpenDevPreview(props.pane.key, url, o.cwd() ?? undefined)
    }
  }

  function bindDevGate(left: number): void {
    if (devBindTimer) clearTimeout(devBindTimer)
    devBindTimer = null
    const id = o.runningId()
    if (id !== null) return devGate.bind(id)
    if (left > 0) devBindTimer = setTimeout(() => bindDevGate(left - 1), 200)
  }

  function resetDev(): void {
    dev.reset()
    devGate.reset()
    if (devBindTimer) clearTimeout(devBindTimer)
    devBindTimer = null
    devUrls.value = []
  }

  function onCommandDone(id: number): void {
    if (devBindTimer !== null || devGate.endedBy(id)) resetDev()
  }

  const lastUrl = computed(() => devUrls.value[devUrls.value.length - 1])
  const devChipUrl = computed(() => (o.idle() ? undefined : lastUrl.value))

  return { devUrls, lastUrl, devChipUrl, feedDev, resetDev, onCommandDone }
}
