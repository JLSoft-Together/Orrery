<script setup lang="ts">
import { defineAsyncComponent } from 'vue'
import { useGitToolsStore } from '../stores/gitTools'
import { hasGhIssues, hasWtSweep } from '../lib/gitTools'

const IssueOpenDialog = defineAsyncComponent(() => import('./IssueOpenDialog.vue'))
const WorktreeSweepDialog = defineAsyncComponent(() => import('./WorktreeSweepDialog.vue'))
const AgentCompareDialog = defineAsyncComponent(() => import('./AgentCompareDialog.vue'))

const tools = useGitToolsStore()
</script>

<template>
  <IssueOpenDialog v-if="hasGhIssues && tools.issueRoot" :key="tools.issueRoot" :root="tools.issueRoot" @close="tools.issueRoot = null" />
  <WorktreeSweepDialog v-if="hasWtSweep && tools.sweepOpen" @close="tools.sweepOpen = false" />
  <AgentCompareDialog v-if="tools.compareKeys" :key="tools.compareKeys.join('|')" :keys="tools.compareKeys" @close="tools.compareKeys = null" />
</template>
