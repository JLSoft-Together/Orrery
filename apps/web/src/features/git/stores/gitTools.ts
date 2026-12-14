import { defineStore } from 'pinia'
import { ref } from 'vue'

export const useGitToolsStore = defineStore('gitTools', () => {
  const issueRoot = ref<string | null>(null)
  const sweepOpen = ref(false)
  const compareKeys = ref<string[] | null>(null)

  function openIssue(root: string): void {
    issueRoot.value = root
  }

  function openSweep(): void {
    sweepOpen.value = true
  }

  function openCompare(keys: string[]): void {
    compareKeys.value = [...new Set(keys)]
  }

  function close(): void {
    issueRoot.value = null
    sweepOpen.value = false
    compareKeys.value = null
  }

  return { issueRoot, sweepOpen, compareKeys, openIssue, openSweep, openCompare, close }
})
