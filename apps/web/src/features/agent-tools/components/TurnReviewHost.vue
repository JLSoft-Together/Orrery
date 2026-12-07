<script setup lang="ts">
import { defineAsyncComponent, ref, shallowRef, watch } from 'vue'
import { paneChatTarget, fetchLastReply } from '@features/chat'
import { useCheckpointsStore, useTurnChanges } from '@features/git'
import { hasCheckpoints, type Checkpoint } from '../../../core/lib/preview'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useUiStore } from '../../../core/stores/ui'
import { isTerm, useWorkspaceStore } from '../../workspace/stores/workspace'
import { latestTurnPair } from '../lib/turnReview'
import { suggestCommitMessage } from '../lib/commitSuggest'
import { useTurnReviewHostStore } from '../stores/turnReviewHost'
import TurnCommitFooter from './TurnCommitFooter.vue'

const TurnReview = defineAsyncComponent(() => import('./TurnReview.vue'))

const host = useTurnReviewHostStore()
const checkpoints = useCheckpointsStore()
const terminals = useTerminalsStore()
const workspace = useWorkspaceStore()
const turnChanges = useTurnChanges()
const ui = useUiStore()

interface Shown {
  root: string
  before: Checkpoint
  after: Checkpoint
  title: string
}

const shown = shallowRef<Shown | null>(null)
const suggestion = ref<string | null>(null)
const summaryState = ref<'loading' | 'found' | 'none'>('loading')
let seq = 0

async function replyOf(terminalId: string): Promise<string | null> {
  const term = terminals.byId[terminalId]
  const pane = workspace.panes.find((p) => isTerm(p) && p.terminalId === terminalId)
  const source = pane ?? (term?.provider ? { key: terminalId, preset: term.provider } : null)
  return fetchLastReply(paneChatTarget(source as never, term))
}

watch(
  () => host.request,
  async (req) => {
    const mine = ++seq
    shown.value = null
    suggestion.value = null
    summaryState.value = 'loading'
    if (!req) return
    const entry = hasCheckpoints ? await checkpoints.rootFor(req.cwd) : null
    if (mine !== seq) return
    const pair = entry?.on ? latestTurnPair(entry.list, req.terminalId) : null
    if (!entry || !pair) {
      host.close()
      turnChanges.open(req.terminalId, req.cwd)
      return
    }
    shown.value = { root: entry.root, ...pair }
    const text = suggestCommitMessage(await replyOf(req.terminalId))
    if (mine !== seq) return
    suggestion.value = text || null
    summaryState.value = text ? 'found' : 'none'
  },
  { immediate: true },
)

function openFile(path: string): void {
  workspace.openFile(path)
  ui.setView('workspace')
  host.close()
}
</script>

<template>
  <TurnReview v-if="shown" :root="shown.root" :before="shown.before" :after="shown.after" :title="shown.title" @close="host.close()" @open="(p: string) => openFile(p)">
    <template #commit="{ paths }">
      <TurnCommitFooter :root="shown.root" :paths="paths" :suggestion="suggestion" :summary-state="summaryState" />
    </template>
  </TurnReview>
</template>
