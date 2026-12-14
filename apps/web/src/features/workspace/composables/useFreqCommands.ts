import { computed, ref, watch } from 'vue'
import { loadCmdHistory, type CmdEntry } from '../lib/cmdHistory'
import { FREQ_KEY, FREQ_LEGACY_KEY, clearHidden, emptyPrefs, hideCmd, parseStore, pickStoreRaw, rankCommands, togglePin, withPrefs, type FreqPrefs } from '../lib/freqCommands'

export interface FreqHost {
  project: () => string
  active: () => boolean
}

function readStore(): ReturnType<typeof parseStore> {
  try {
    return parseStore(pickStoreRaw(localStorage.getItem(FREQ_KEY), localStorage.getItem(FREQ_LEGACY_KEY)))
  } catch {
    return {}
  }
}

function writeStore(project: string, prefs: FreqPrefs): void {
  try {
    localStorage.setItem(FREQ_KEY, JSON.stringify(withPrefs(readStore(), project, prefs)))
  } catch {
    return
  }
}

export function useFreqCommands(host: FreqHost) {
  const history = ref<CmdEntry[]>([])
  const prefs = ref<FreqPrefs>(emptyPrefs())
  let seq = 0

  const chips = computed(() => rankCommands(history.value, prefs.value))
  const hiddenCount = computed(() => prefs.value.hidden.length)

  async function refresh(): Promise<void> {
    const project = host.project()
    if (!host.active() || !project) {
      history.value = []
      return
    }
    prefs.value = readStore()[project] ?? emptyPrefs()
    const mine = ++seq
    const items = await loadCmdHistory(project)
    if (mine === seq && project === host.project()) history.value = items
  }

  function update(next: FreqPrefs): void {
    prefs.value = next
    writeStore(host.project(), next)
  }

  watch([() => host.active(), () => host.project()], () => void refresh(), { immediate: true })

  return {
    chips,
    hiddenCount,
    refresh,
    pin: (cmd: string) => update(togglePin(prefs.value, cmd)),
    hide: (cmd: string) => update(hideCmd(prefs.value, cmd)),
    showHidden: () => update(clearHidden(prefs.value)),
  }
}
