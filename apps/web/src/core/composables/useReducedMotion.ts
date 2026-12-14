import { readonly, ref, type Ref } from 'vue'

const MEDIA = '(prefers-reduced-motion: reduce)'
const flag = ref(false)
let started = false

export function readReducedMotion(): boolean {
  const app = typeof document === 'undefined' ? undefined : document.documentElement.dataset.motion
  if (app === 'reduced' || app === 'off') return true
  if (app === 'full') return false
  try {
    return typeof matchMedia === 'function' ? matchMedia(MEDIA).matches : true
  } catch {
    return true
  }
}

function start(): void {
  started = true
  flag.value = readReducedMotion()
  const sync = (): void => {
    flag.value = readReducedMotion()
  }
  try {
    if (typeof matchMedia === 'function') matchMedia(MEDIA).addEventListener?.('change', sync)
  } catch {
    flag.value = true
  }
  try {
    if (typeof MutationObserver === 'function' && typeof document !== 'undefined') {
      new MutationObserver(sync).observe(document.documentElement, { attributes: true, attributeFilter: ['data-motion'] })
    }
  } catch {
    flag.value = readReducedMotion()
  }
}

export function useReducedMotion(): Readonly<Ref<boolean>> {
  if (!started) start()
  return readonly(flag)
}
