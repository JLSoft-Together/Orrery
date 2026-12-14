import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface HandoffRequest {
  dir: string
  terminalId?: string
}

export const useHandoffMoveStore = defineStore('handoffMove', () => {
  const request = ref<HandoffRequest | null>(null)

  function open(dir: string | undefined, terminalId?: string): boolean {
    if (!dir) return false
    request.value = { dir, ...(terminalId ? { terminalId } : {}) }
    return true
  }

  function close(): void {
    request.value = null
  }

  return { request, open, close }
})
