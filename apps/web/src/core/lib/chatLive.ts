import { shallowRef } from 'vue'

export interface ChatLiveRequest {
  key: string
  seq: number
}

export const chatLiveRequest = shallowRef<ChatLiveRequest | null>(null)

let seq = 0

export function requestChatLive(key: string): void {
  chatLiveRequest.value = { key, seq: ++seq }
}
