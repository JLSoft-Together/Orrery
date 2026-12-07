import { defineStore } from 'pinia'
import { ref } from 'vue'

export const useGitToolsStore = defineStore('gitTools', () => {
  const issueRoot = ref<string | null>(null)
  const sweepOpen = ref(false)

  function openIssue(root: string): void {
    issueRoot.value = root
  }

  function openSweep(): void {
    sweepOpen.value = true
  }

  function close(): void {
    issueRoot.value = null
    sweepOpen.value = false
  }

  return { issueRoot, sweepOpen, openIssue, openSweep, close }
})
