import { ref } from 'vue'

export interface StageDragState {
  key: string
  name: string
  x: number
  y: number
  over: boolean
}

const MOVE_PX = 6

const state = ref<StageDragState | null>(null)

export function useStageDrag(o: { canvas: () => HTMLElement | null; drop: (key: string) => void }) {
  let abort: (() => void) | null = null

  function overRight(x: number, y: number): boolean {
    const r = o.canvas()?.getBoundingClientRect()
    return !!r && r.width > 0 && x >= r.left + r.width / 2 && x <= r.right && y >= r.top && y <= r.bottom
  }

  function start(e: PointerEvent, key: string, name: string): void {
    if (e.button !== 0 || e.ctrlKey || e.metaKey || e.shiftKey) return
    const x0 = e.clientX
    const y0 = e.clientY
    const move = (ev: PointerEvent): void => {
      if (!state.value && Math.hypot(ev.clientX - x0, ev.clientY - y0) < MOVE_PX) return
      state.value = { key, name, x: ev.clientX, y: ev.clientY, over: overRight(ev.clientX, ev.clientY) }
    }
    const stop = (): void => {
      abort = null
      window.removeEventListener('pointermove', move, true)
      window.removeEventListener('pointerup', up, true)
      window.removeEventListener('pointercancel', cancel, true)
      window.removeEventListener('keydown', esc, true)
    }
    const cancel = (): void => {
      state.value = null
      stop()
    }
    const up = (ev: PointerEvent): void => {
      const s = state.value
      stop()
      if (!s) return
      state.value = null
      ev.preventDefault()
      const swallow = (c: MouseEvent): void => {
        c.stopPropagation()
        c.preventDefault()
      }
      window.addEventListener('click', swallow, { capture: true, once: true })
      setTimeout(() => window.removeEventListener('click', swallow, true), 0)
      if (overRight(ev.clientX, ev.clientY)) o.drop(s.key)
    }
    const esc = (ev: KeyboardEvent): void => {
      if (ev.key !== 'Escape' || !state.value) return
      ev.stopPropagation()
      state.value = null
      stop()
    }
    abort = cancel
    window.addEventListener('pointermove', move, true)
    window.addEventListener('pointerup', up, true)
    window.addEventListener('pointercancel', cancel, true)
    window.addEventListener('keydown', esc, true)
  }

  const cancel = (): void => abort?.()

  return { drag: state, start, cancel }
}

export const stageDrag = state
