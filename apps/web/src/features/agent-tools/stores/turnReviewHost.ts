import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface TurnReviewRequest {
  terminalId: string
  cwd: string
}

export const useTurnReviewHostStore = defineStore('turnReviewHost', () => {
  const request = ref<TurnReviewRequest | null>(null)

  function open(terminalId: string, cwd: string | undefined): boolean {
    if (!cwd) return false
    request.value = { terminalId, cwd }
    return true
  }

  function close(): void {
    request.value = null
  }

  return { request, open, close }
})
