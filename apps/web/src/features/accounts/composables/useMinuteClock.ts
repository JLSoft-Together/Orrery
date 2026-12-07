import { ref, type Ref } from 'vue'
import { useActiveInterval } from '../../../core/composables/usePageActive'

export function useMinuteClock(): Ref<number> {
  const now = ref(Date.now())
  useActiveInterval(() => void (now.value = Date.now()), 60_000)
  return now
}
