import { nextTick, watch } from 'vue'
import { useUiStore } from '../../../core/stores/ui'
import { boardFocusTarget } from '../../map/lib/boardV95'

export function useBoardFocusReturn(): void {
  const ui = useUiStore()
  watch(
    () => ui.sessionTab,
    async (id, prev) => {
      if (id || !prev) return
      await nextTick()
      const board = document.querySelector<HTMLElement>('[data-monitor-board]')
      if (!board) return
      const cards = Array.from(board.querySelectorAll<HTMLElement>('[data-board-card]'))
      const ids = cards.map((c) => c.dataset.boardCard ?? '')
      const target = boardFocusTarget(ids, prev)
      const el = target ? cards[ids.indexOf(target)] : board
      if (!el) return
      if (el === board) board.tabIndex = -1
      el.focus({ preventScroll: false })
    },
  )
}
