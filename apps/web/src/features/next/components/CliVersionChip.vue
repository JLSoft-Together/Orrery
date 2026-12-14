<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RefreshCw, TriangleAlert } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { useDismiss } from '../../../core/composables/useDismiss'
import { useUiStore } from '../../../core/stores/ui'
import { useWorkspaceStore } from '../../workspace'
import { doctorCommand, updateCommand, type CliId } from '../lib/cliVersion'
import { useCliVersionsStore } from '../stores/cliVersions'

const { t } = useI18n()
const cli = useCliVersionsStore()
const ui = useUiStore()
const workspace = useWorkspaceStore()
const open = ref(false)
const popover = ref<HTMLElement | null>(null)

useDismiss({ active: open, inside: () => [popover.value], dismiss: () => (open.value = false), escape: true, ignore: '[data-cli-chip]' })

onMounted(() => void cli.load())

function typeIn(command: string): void {
  workspace.runScript(undefined, command, { typeOnly: true })
  ui.setView('workspace')
  open.value = false
}

const update = (id: CliId): void => typeIn(updateCommand(id))
const doctor = (id: CliId): void => typeIn(doctorCommand(id))
</script>

<template>
  <span v-if="cli.outdated" class="inline-flex shrink-0" data-cli-version>
    <button
      type="button"
      class="inline-flex cursor-pointer items-center gap-1 whitespace-nowrap rounded-control px-1.5 py-0.5 font-semibold text-warning outline-none transition-colors duration-(--ccm-dur-instant) hover:bg-accent-soft focus-visible:ring-2 focus-visible:ring-accent"
      :title="t('v117.cli.chipTip')"
      :aria-expanded="open"
      aria-haspopup="dialog"
      data-cli-chip
      @click="open = !open"
    >
      <TriangleAlert :size="11" aria-hidden="true" />{{ t('v117.cli.chip') }}
    </button>
    <Transition name="ccm-next-pop">
      <div
        v-if="open"
        ref="popover"
        role="dialog"
        :aria-label="t('v117.cli.title')"
        class="glass-pop absolute bottom-full right-2 z-50 mb-1 flex w-80 max-w-[calc(100vw-1rem)] flex-col gap-2 rounded-[14px] p-3 text-xs text-ink"
        data-cli-popover
      >
        <h3 class="flex items-center gap-2 text-xs font-semibold">
          {{ t('v117.cli.title') }}
          <button type="button" class="ccm-btn ml-auto inline-flex items-center gap-1 text-2xs" :disabled="cli.loading" data-cli-refresh @click="cli.load(true)">
            <RefreshCw :size="11" :class="cli.loading ? 'animate-spin' : ''" aria-hidden="true" />{{ cli.loading ? t('v117.cli.checking') : t('v117.cli.refresh') }}
          </button>
        </h3>
        <div v-for="r in cli.rows" :key="r.id" class="flex items-baseline gap-2 tabular-nums" :data-cli-row="r.id" :data-outdated="r.outdated || undefined">
          <span class="font-medium">{{ r.id }}</span>
          <b class="font-semibold" :class="r.outdated ? 'text-warning' : 'text-ink'">{{ r.installed }}</b>
          <span class="ml-auto text-2xs text-ink-muted">{{ r.outdated || r.newer ? t('v117.cli.verified', { v: r.verified }) : t('v117.cli.matches') }}</span>
        </div>
        <div class="flex flex-wrap gap-1.5">
          <button v-for="r in cli.rows" :key="`u-${r.id}`" type="button" class="ccm-btn text-2xs" :data-cli-update="r.id" @click="update(r.id)">{{ t('v117.cli.update', { cli: r.id }) }}</button>
        </div>
        <div class="flex flex-wrap gap-1.5">
          <button v-for="r in cli.rows" :key="`d-${r.id}`" type="button" class="ccm-btn text-2xs" :data-cli-doctor="r.id" @click="doctor(r.id)">{{ t('v117.cli.doctor', { cli: r.id }) }}</button>
        </div>
        <p class="text-2xs text-ink-muted">{{ t('v117.cli.hint') }}</p>
      </div>
    </Transition>
  </span>
</template>
