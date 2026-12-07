<script setup lang="ts">
import { computed, inject, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Plus } from 'lucide-vue-next'
import { withViewTransition } from '../../../../core/lib/motion'
import { useRail } from '../../../rail/composables/useRail'
import { leaves } from '../../lib/splitLayout'
import { stageList } from '../../lib/stageList'
import { WS_VIEW } from '../../composables/view/useWorkspaceView'
import { useStageDrag } from '../../composables/stage/useStageDrag'
import { usePaneInfo } from '../../composables/usePaneInfo'
import { useStageStore } from '../../stores/stage'
import { useWorkspaceStore, type Pane } from '../../stores/workspace'
import LaunchPicker from '../LaunchPicker.vue'
import PaneIcon from '../PaneIcon.vue'
import StageRow from './StageRow.vue'

const { t } = useI18n()
const ctx = inject(WS_VIEW)!
const workspace = useWorkspaceStore()
const stage = useStageStore()
const rail = useRail()
const info = usePaneInfo()

const tabPanes = computed(() => new Map(workspace.tabs.map((tab) => [tab.key, leaves(tab.root)])))
const list = computed(() => stageList(rail.clusters.value, (k) => tabPanes.value.get(k) ?? []))
const shown = computed(() => new Set(ctx.stageShown.value))
const beside = computed(() => !ctx.stageSingle.value && workspace.panes.length > 1)
const paneOf = (key: string): Pane | undefined => workspace.panes.find((p) => p.key === key)
const said = ref('')

function speak(text: string): void {
  said.value = ''
  void nextTick(() => (said.value = text))
}

function focusPane(): void {
  void nextTick(() => ctx.focusActivePane())
}

function activate(key: string): void {
  workspace.activate(key)
  focusPane()
}

function pick(key: string, side: boolean): void {
  if (side && beside.value) return openSide(key)
  if (workspace.activeKey === key) return focusPane()
  withViewTransition(() => activate(key))
}

function openSide(key: string): void {
  if (!beside.value) return pick(key, false)
  withViewTransition(() => stage.openSide(key))
  const pane = paneOf(key)
  if (pane) speak(t('stageV118.said.two', { name: info.titleOf(pane) }))
}

const { start: grab, cancel: cancelDrag } = useStageDrag({ canvas: () => ctx.canvas.value, drop: openSide })
function onGrab(e: PointerEvent, key: string, name: string): void {
  if (beside.value) grab(e, key, name)
}

function newAgent(dir: string | null): void {
  withViewTransition(() => workspace.launch(workspace.preset, dir ?? undefined))
}

const addOpen = ref(false)
const addBtn = ref<HTMLButtonElement | null>(null)
const addPop = ref<HTMLElement | null>(null)
const addPicker = ref<{ focusFirst: () => void } | null>(null)

async function toggleAdd(): Promise<void> {
  addOpen.value = !addOpen.value
  if (!addOpen.value) return
  await nextTick()
  addPicker.value?.focusFirst()
}

function closeAdd(focus = true): void {
  if (!addOpen.value) return
  addOpen.value = false
  if (focus) addBtn.value?.focus()
}

function onOutside(e: PointerEvent): void {
  const target = e.target as Node
  if (!addPop.value?.contains(target) && !addBtn.value?.contains(target)) closeAdd(false)
}

function onAddKey(e: KeyboardEvent): void {
  if (e.key !== 'Escape') return
  e.stopPropagation()
  closeAdd()
}

watch(addOpen, (open) => {
  if (open) document.addEventListener('pointerdown', onOutside, true)
  else document.removeEventListener('pointerdown', onOutside, true)
})
onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', onOutside, true)
  cancelDrag()
})

function launchFrom(cwd: string | undefined): void {
  closeAdd(false)
  withViewTransition(() => workspace.launch(workspace.preset, cwd))
}

function run(fn: () => void): void {
  closeAdd(false)
  fn()
}
</script>

<template>
  <nav class="ccm-panel relative flex h-full w-full flex-col gap-1.5 rounded-card p-1.5" :aria-label="t('stageV118.list')" data-stage-list>
    <button
      ref="addBtn"
      type="button"
      class="ccm-btn-plain inline-flex h-8 w-full shrink-0 cursor-pointer items-center gap-1.5 rounded-inner px-2 text-left text-xs font-medium text-ink hover:bg-fill"
      :aria-expanded="addOpen"
      aria-haspopup="dialog"
      :title="t('stageV118.addProjectHint')"
      data-stage-add
      @click="toggleAdd"
    >
      <Plus :size="14" class="shrink-0 text-accent-ink" aria-hidden="true" />{{ t('stageV118.addProject') }}
    </button>
    <Transition name="ccm-menu">
      <div
        v-if="addOpen"
        ref="addPop"
        class="ccm-menu absolute top-11 left-1.5 z-40 w-[min(360px,calc(100vw-32px))] rounded-card p-1.5"
        role="dialog"
        :aria-label="t('stageV118.addProject')"
        data-stage-add-pop
        @keydown="onAddKey"
      >
        <LaunchPicker
          ref="addPicker"
          @launch="launchFrom"
          @resumed="closeAdd(false)"
          @browser="(url) => run(() => ctx.openBrowserTab(url))"
          @open-file="run(() => ctx.openFileTab())"
          @changes="run(() => ctx.openChangesTab())"
          @log="run(() => ctx.openLogTab())"
        />
      </div>
    </Transition>

    <div class="ccm-scroll flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto">
      <p v-if="!list.projects.length" class="px-2 py-3 text-xs text-ink-faint" data-stage-empty>{{ t('stageV118.noProject') }}</p>

      <section v-if="list.needs.length" class="flex flex-col gap-0.5 rounded-inner bg-st-waiting-soft p-1" :aria-label="t('stageV118.needs')" data-stage-needs>
        <h3 class="flex items-center gap-1.5 px-1 pb-0.5 text-2xs font-semibold text-st-waiting">
          <span>{{ t('stageV118.needs') }}</span>
          <span class="tabular-nums">{{ list.needs.length }}</span>
        </h3>
        <StageRow
          v-for="n in list.needs"
          :key="n.row.paneKey"
          :row="n.row"
          :project="n.project"
          :shown="shown.has(n.row.paneKey)"
          :focused="n.row.paneKey === workspace.activeKey"
          :beside="beside"
          @pick="pick"
          @side="openSide"
          @grab="onGrab"
        />
      </section>

      <section v-for="p in list.projects" :key="p.key" class="flex flex-col gap-0.5" :aria-label="p.name" :data-stage-project="p.key">
        <h3 class="group/head flex h-7 items-center gap-1.5 pr-0.5 pl-2 text-xs font-semibold" :class="p.active ? 'text-ink' : 'text-ink-muted'">
          <span class="min-w-0 truncate" :title="p.dir ?? p.name">{{ p.name }}</span>
          <span class="shrink-0 text-2xs font-medium text-ink-faint tabular-nums" :title="t('stageV118.agents', { n: p.rows.length }, p.rows.length)">{{ p.rows.length }}</span>
          <span class="flex-1" />
          <button
            type="button"
            class="inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-inner text-ink-muted hover:bg-fill-strong hover:text-ink"
            :title="t('stageV118.newAgent', { name: p.name })"
            :aria-label="t('stageV118.newAgent', { name: p.name })"
            data-stage-new
            @click="newAgent(p.dir)"
          >
            <Plus :size="13" aria-hidden="true" />
          </button>
        </h3>
        <StageRow
          v-for="r in p.rows"
          :key="r.paneKey"
          :row="r"
          :shown="shown.has(r.paneKey)"
          :focused="r.paneKey === workspace.activeKey"
          :beside="beside"
          @pick="pick"
          @side="openSide"
          @grab="onGrab"
        />
        <div v-if="p.chips.length" class="flex flex-wrap gap-1 px-2 pt-0.5" role="group" :aria-label="t('stageV118.others', { name: p.name })" data-stage-chips>
          <template v-for="k in p.chips" :key="k">
            <button
              v-if="paneOf(k)"
              type="button"
              class="inline-flex h-6 max-w-[10rem] min-w-0 cursor-pointer items-center gap-1 rounded-inner border px-1.5 text-2xs"
              :class="shown.has(k) ? 'border-accent bg-accent-soft text-ink' : 'border-line text-ink-muted hover:bg-fill hover:text-ink'"
              :aria-pressed="shown.has(k)"
              :title="info.titleOf(paneOf(k)!)"
              :data-stage-chip="k"
              @pointerdown="onGrab($event, k, info.titleOf(paneOf(k)!))"
              @click="pick(k, $event.ctrlKey || $event.metaKey)"
            >
              <PaneIcon :pane="paneOf(k)!" :size="12" class="shrink-0" />
              <span class="min-w-0 truncate">{{ info.titleOf(paneOf(k)!) }}</span>
            </button>
          </template>
        </div>
      </section>
    </div>
    <span class="sr-only" aria-live="polite">{{ said }}</span>
  </nav>
</template>
