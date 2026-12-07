import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useToastsStore } from '../../../core/stores/toasts'
import { notifyAccountMissing } from './accountMissingToast'

describe('notifyAccountMissing', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('shows one warning toast per session', () => {
    const toasts = useToastsStore()
    notifyAccountMissing('s1', 'acc-9')
    notifyAccountMissing('s1', 'acc-9')
    expect(toasts.list).toHaveLength(1)
    expect(toasts.list[0]!.text).toBe("Account acc-9 no longer exists, opened with this machine's account")
  })
})
