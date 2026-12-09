import { ref } from 'vue'

export const PREFS_HELD = '__ccmPrefsHeld'
export const PREFS_HELD_EVENT = 'ccm-prefs-held'

type HeldBox = { held?: unknown; notice?: unknown }

export const prefsHeld = ref<string[]>([])

const keysOf = (v: unknown): string[] => (Array.isArray(v) ? v.filter((k): k is string => typeof k === 'string') : [])

export function watchPrefsHeld(onNotice: (keys: string[]) => void, target: Window = window): () => void {
  const read = (): void => {
    const box = (target as unknown as Record<string, HeldBox | undefined>)[PREFS_HELD]
    if (!box || typeof box !== 'object') return
    prefsHeld.value = keysOf(box.held)
    const notice = keysOf(box.notice)
    box.notice = []
    if (notice.length) onNotice(notice)
  }
  read()
  target.addEventListener(PREFS_HELD_EVENT, read)
  return () => target.removeEventListener(PREFS_HELD_EVENT, read)
}
