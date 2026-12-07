export const SKY_PAUSED_CLASS = 'ccm-sky-paused'
export const SKY_BLUR_PAUSE_MS = 60_000

export function installSkyPause(doc: Document = document, win: Window = window): () => void {
  const root = doc.documentElement
  let blurTimer: ReturnType<typeof setTimeout> | null = null
  let blurLong = false

  const apply = (): void => {
    root.classList.toggle(SKY_PAUSED_CLASS, doc.hidden || blurLong)
  }
  const clearTimer = (): void => {
    if (blurTimer) clearTimeout(blurTimer)
    blurTimer = null
  }
  const onBlur = (): void => {
    clearTimer()
    blurTimer = setTimeout(() => {
      blurTimer = null
      blurLong = true
      apply()
    }, SKY_BLUR_PAUSE_MS)
  }
  const onFocus = (): void => {
    clearTimer()
    blurLong = false
    apply()
  }

  win.addEventListener('blur', onBlur)
  win.addEventListener('focus', onFocus)
  doc.addEventListener('visibilitychange', apply)
  if (typeof doc.hasFocus === 'function' && !doc.hasFocus()) onBlur()
  apply()

  return () => {
    clearTimer()
    win.removeEventListener('blur', onBlur)
    win.removeEventListener('focus', onFocus)
    doc.removeEventListener('visibilitychange', apply)
    root.classList.remove(SKY_PAUSED_CLASS)
  }
}
