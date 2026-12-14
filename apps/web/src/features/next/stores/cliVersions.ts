import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { desktop } from '../../../core/lib/desktop'
import { anyOutdated, cliRows, type CliVersions } from '../lib/cliVersion'

export const useCliVersionsStore = defineStore('cliVersions', () => {
  const versions = ref<CliVersions | null>(null)
  const loading = ref(false)
  let asked = false

  async function load(force = false): Promise<void> {
    const probe = desktop?.cliVersions
    if (!probe || loading.value || (asked && !force)) return
    asked = true
    loading.value = true
    try {
      versions.value = await probe()
    } catch {
      versions.value = null
    } finally {
      loading.value = false
    }
  }

  const rows = computed(() => cliRows(versions.value))
  const outdated = computed(() => anyOutdated(rows.value))

  return { versions, loading, rows, outdated, load }
})
