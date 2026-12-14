<script setup lang="ts">
import { ChevronDown, ChevronLeft, FolderTree, Link2Off, Signal, StopCircle, Eye } from 'lucide-vue-next'
import { computed, onBeforeUnmount, reactive, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import InputBar from '../components/InputBar.vue'
import KeyBar from '../components/KeyBar.vue'
import PaneSwitchSheet from '../components/PaneSwitchSheet.vue'
import PermissionBar from '../components/PermissionBar.vue'
import RoleChip from '../components/RoleChip.vue'
import StatusChip from '../components/StatusChip.vue'
import TerminalSurface, { type SurfaceState } from '../components/TerminalSurface.vue'
import { preferChat } from '../lib/chatInbox'
import { clearPushOpen, DEEP_LINK_WAIT_MS, deepLinkView, pendingPushOpen } from '../lib/deepLink'
import { parseSessions } from '../lib/monitorModel'
import { findPane, parseWorkspace } from '../lib/workspaceModel'
import { RemoteCommandError } from '../remote/types'
import { back, navigate } from '../router'
import { useHubStore } from '../stores/hub'
import { keySequence, type KeyId } from '../terminal/keys'
import { StickyModifiers } from '../terminal/modifiers'
import ViewerPage from './ViewerPage.vue'

const props = defineProps<{ machine: string; pane: string; embedded?: boolean }>()
const { t } = useI18n()
const hub = useHubStore()
const mods = reactive(new StickyModifiers())
const surface = ref<InstanceType<typeof TerminalSurface> | null>(null)
const direct = ref(false)
const state = ref<SurfaceState>('attaching')
const detail = ref<string | null>(null)
const sheet = ref(false)
const viewer = ref(false)
const toast = ref<string | null>(null)
const waitedOut = ref(false)
const scrolled = ref(false)
const askOpen = ref(false)
const unsent = ref(0)
const SLOW_MS = 150
const WAIT_LINES = [62, 84, 45, 71, 90, 38, 66, 52]
let toastTimer: ReturnType<typeof setTimeout> | null = null
const waitTimer = setTimeout(() => {
  waitedOut.value = true
}, DEEP_LINK_WAIT_MS)

const known = computed(() => hub.machines.some((m) => m.id === props.machine))
const view = computed(() => hub.viewOf(props.machine))
const tabs = computed(() => parseWorkspace(view.value.workspace, parseSessions(view.value.snapshot)))
const found = computed(() => findPane(tabs.value, props.pane))
const online = computed(() => hub.linkOf(props.machine).status === 'ready')
const viewOnly = computed(() => hub.isViewOnly(props.machine))
const role = computed(() => hub.roleOf(props.machine))
const canType = computed(() => hub.canFull(props.machine) && state.value === 'live')
const fresh = ref(online.value && view.value.workspace !== null && !view.value.fromCache)
const rtt = computed(() => hub.rtt[props.machine])
const slow = computed(() => online.value && rtt.value !== undefined && rtt.value > SLOW_MS)

function sendUnsent(): void {
  surface.value?.sendUnsent()
}

function dropUnsent(): void {
  surface.value?.dropUnsent()
}
watch(
  () => view.value.workspace,
  (next, prev) => {
    if (next && next !== prev && online.value) fresh.value = true
  },
)
const linkView = computed(() => deepLinkView({ known: known.value, found: found.value !== null, fresh: fresh.value, waitedOut: waitedOut.value }))
const gone = computed(() => linkView.value === 'gone')
const waiting = computed(() => linkView.value === 'waiting')
const overlay = computed(() => {
  if (found.value && !found.value.pane.canAttach) return { icon: StopCircle, text: t('term.notTerminal') }
  if (state.value === 'error') return { icon: Link2Off, text: detail.value === 'limit' ? t('term.attachLimit') : t(`err.${detail.value ?? 'internal'}`) }
  if (state.value === 'ended') return { icon: StopCircle, text: detail.value === null ? t('term.lost') : t('term.ended', { code: detail.value }) }
  return null
})

function say(text: string): void {
  toast.value = text
  if (toastTimer) clearTimeout(toastTimer)
  toastTimer = setTimeout(() => {
    toast.value = null
  }, 4000)
}

function errorText(error: unknown): string {
  return t(`err.${error instanceof RemoteCommandError ? error.code : 'internal'}`)
}

function onState(next: SurfaceState, info: string | null): void {
  state.value = next
  detail.value = info
}

function onKey(key: KeyId): void {
  const taken = mods.take()
  surface.value?.sendKey(keySequence({ key, ctrl: taken.ctrl, alt: taken.alt }))
}

async function answer(keys: string): Promise<void> {
  const pane = found.value?.pane
  if (!pane) return
  try {
    await hub.command(props.machine, 'ws.keys', { paneKey: pane.key, keys, since: pane.since ?? 0 })
  } catch (error) {
    say(errorText(error))
  }
}

function onScrolled(value: boolean): void {
  scrolled.value = value
  if (!value) askOpen.value = false
}

function toggleDirect(): void {
  direct.value = !direct.value
}

function pick(key: string): void {
  sheet.value = false
  if (key !== props.pane) navigate({ name: 'workspace', machine: props.machine, pane: key }, { replace: true })
}

function toWorkspace(): void {
  navigate({ name: 'workspace', machine: props.machine }, { replace: true })
}

watch(
  () => [view.value.hello, view.value.workspace] as const,
  ([hello, workspace]) => {
    if (!pendingPushOpen(props.machine, props.pane) || !hello || !workspace) return
    clearPushOpen()
    const target = preferChat({ name: 'workspace', machine: props.machine, pane: props.pane }, hello, tabs.value)
    if (target.name === 'chat') navigate(target, { replace: true })
  },
  { immediate: true },
)

watch(
  () => props.pane,
  () => {
    mods.reset()
    direct.value = false
    scrolled.value = false
    askOpen.value = false
  },
)

onBeforeUnmount(() => {
  clearTimeout(waitTimer)
  if (toastTimer) clearTimeout(toastTimer)
})
</script>

<template>
  <section class="page" data-testid="terminal-view" :data-machine="machine" :data-pane="pane" :data-state="state">
    <template v-if="!known">
      <div class="gap">
        <Link2Off :size="32" :stroke-width="1.8" aria-hidden="true" />
        <h2 data-testid="deeplink-unpaired">{{ t('deeplink.unpaired') }}</h2>
        <button type="button" class="btn btn-primary" data-testid="deeplink-pair" @click="navigate({ name: 'pair' }, { replace: true })">{{ t('deeplink.pair') }}</button>
        <button type="button" class="btn" @click="navigate({ name: 'home' }, { replace: true })">{{ t('deeplink.toMachines') }}</button>
      </div>
    </template>
    <template v-else-if="gone">
      <div class="gap">
        <StopCircle :size="32" :stroke-width="1.8" aria-hidden="true" />
        <h2 data-testid="deeplink-gone">{{ t('deeplink.gone') }}</h2>
        <button type="button" class="btn btn-primary" @click="toWorkspace">{{ t('deeplink.toWorkspace') }}</button>
      </div>
    </template>
    <template v-else>
      <header class="head">
        <button v-if="!embedded" type="button" class="icon" :aria-label="t('common.back')" data-testid="back" @click="back()">
          <ChevronLeft :size="24" :stroke-width="2" aria-hidden="true" />
        </button>
        <button type="button" class="pick" :disabled="!found" data-testid="pane-pick" @click="sheet = true">
          <span v-if="found" class="dot" :class="`p-${found.pane.provider}`" aria-hidden="true" />
          <span class="pick-text">{{ found ? `${t(`provider.${found.pane.provider}`)}, ${found.tab.name}` : t('term.loading') }}</span>
          <ChevronDown :size="18" :stroke-width="2" aria-hidden="true" />
        </button>
        <span v-if="slow" class="lat" data-testid="term-latency"><Signal :size="13" :stroke-width="2.2" aria-hidden="true" />{{ t('chat.slow', { ms: rtt }) }}</span>
        <StatusChip v-else-if="found" :rail="found.pane.rail" :lost="!online" />
        <RoleChip :role="role" />
        <button type="button" class="icon" :aria-label="t('viewer.open')" :disabled="!found?.pane.cwd" data-testid="open-viewer" @click="viewer = true">
          <FolderTree :size="22" :stroke-width="2" aria-hidden="true" />
        </button>
      </header>
      <p v-if="viewOnly" class="banner view-only" role="status" data-testid="view-only"><Eye :size="16" :stroke-width="2.2" aria-hidden="true" />{{ role === 'view' ? t('role.viewHint') : t('term.viewOnly') }}</p>
      <p v-else-if="!online" class="banner offline" role="status" data-testid="term-offline"><Link2Off :size="16" :stroke-width="2.2" aria-hidden="true" />{{ t('term.offline') }}</p>
      <div v-if="unsent > 0" class="banner unsent" role="status" data-testid="term-unsent">
        <Link2Off :size="16" :stroke-width="2.2" aria-hidden="true" />
        <span class="grow">{{ t('term.unsent', { n: unsent }, unsent) }}</span>
        <button type="button" class="mini" :disabled="!online" data-testid="term-unsent-send" @click="sendUnsent">{{ t('term.sendUnsent') }}</button>
        <button type="button" class="mini" data-testid="term-unsent-drop" @click="dropUnsent">{{ t('term.dropUnsent') }}</button>
      </div>
      <PermissionBar v-if="found?.pane.asked" :text="found.pane.waitText" :enabled="online && !viewOnly" :collapsed="scrolled && !askOpen" @keys="answer" @expand="askOpen = true" />
      <div class="stage">
        <div v-if="waiting" class="wait" role="status" :aria-label="t('deeplink.waiting')" data-testid="deeplink-wait">
          <span v-for="w in WAIT_LINES" :key="w" class="wait-line" :style="{ width: `${w}%` }" aria-hidden="true" />
        </div>
        <TerminalSurface v-if="found?.pane.canAttach" ref="surface" :key="found.pane.sessionId ?? ''" :machine="machine" :session-id="found.pane.sessionId" :mods="mods" :direct="direct" @state="onState" @scrolled="onScrolled" @unsent="(n) => (unsent = n)" />
        <p v-if="overlay" class="overlay" role="status" data-testid="term-overlay"><component :is="overlay.icon" :size="18" :stroke-width="2.2" aria-hidden="true" />{{ overlay.text }}</p>
        <p v-if="toast" class="toast" role="status" data-testid="term-toast">{{ toast }}</p>
      </div>
      <div class="dock" data-testid="dock">
        <KeyBar :ctrl="mods.ctrl" :alt="mods.alt" :disabled="!canType" @key="onKey" @ctrl="mods.toggleCtrl()" @alt="mods.toggleAlt()" />
        <InputBar :enabled="canType" :direct="direct" @direct="toggleDirect" @send="(text) => surface?.sendLine(text)" />
      </div>
      <PaneSwitchSheet v-if="sheet && found" :title="t('term.panesIn', { tab: found.tab.name })" :panes="found.tab.panes" :current="pane" @pick="pick" @close="sheet = false" />
      <ViewerPage v-if="viewer && found?.pane.cwd" :machine="machine" :root="found.pane.cwd" :title="found.pane.title" @close="viewer = false" />
    </template>
  </section>
</template>

<style scoped>
.page {
  position: relative;
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
}

.head {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 56px;
  padding: 0 8px 0 4px;
  flex: none;
}

.icon {
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  border: 0;
  background: transparent;
  color: var(--ccm-ink);
  flex: none;
}

.icon:disabled {
  color: var(--ccm-ink-faint);
}

.pick {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
  min-height: 44px;
  padding: 0 14px;
  border-radius: var(--radius-chip);
  border: 1px solid var(--ccm-line-strong);
  background: var(--ccm-control);
  font-weight: 600;
}

.pick-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
}

.dot {
  width: 9px;
  height: 9px;
  flex: none;
  border-radius: 50%;
  background: var(--ccm-agent-claude);
}

.dot.p-codex {
  background: var(--ccm-agent-codex);
}

.dot.p-shell {
  background: var(--ccm-agent-shell);
}

.banner {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0;
  padding: 8px 16px;
  font-size: 0.875rem;
  font-weight: 600;
  flex: none;
}

.unsent {
  color: var(--ccm-warning);
  background: var(--ccm-warning-soft);
  padding-top: 2px;
  padding-bottom: 2px;
}

.grow {
  flex: 1;
  min-width: 0;
}

.mini {
  min-height: 40px;
  padding: 0 12px;
  border: 0;
  border-radius: 20px;
  background: transparent;
  color: var(--ccm-ink);
  font-weight: 700;
}

.mini:disabled {
  color: var(--ccm-ink-faint);
}

.lat {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex: none;
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--ccm-warning);
  font-variant-numeric: tabular-nums;
}

.view-only {
  color: var(--ccm-waiting);
  background: color-mix(in srgb, var(--ccm-waiting) 10%, var(--ccm-surface));
}

.wait {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px 16px;
  background: var(--ccm-term-bg);
}

.wait-line {
  height: 12px;
  border-radius: 6px;
  background: color-mix(in srgb, var(--ccm-term-faint) 28%, transparent);
  animation: wait-pulse 1.4s ease-in-out infinite;
}

.wait-line:nth-child(even) {
  animation-delay: 0.2s;
}

@keyframes wait-pulse {
  50% {
    opacity: 0.45;
  }
}

@media (prefers-reduced-motion: reduce) {
  .wait-line {
    animation: none;
  }
}

.offline {
  color: var(--ccm-ink-muted);
  background: var(--ccm-raised);
}

.stage {
  position: relative;
  display: flex;
  flex: 1;
  min-height: 0;
  flex-direction: column;
  margin: 4px 12px 10px;
  overflow: hidden;
  border: 1px solid var(--ccm-term-line);
  border-radius: var(--radius-card);
  background: var(--ccm-term-bg);
}

.dock {
  flex: none;
  padding-top: 6px;
  background: var(--ccm-material);
  border-top: 1px solid var(--ccm-line);
  -webkit-backdrop-filter: none;
  backdrop-filter: none;
}

.overlay,
.toast {
  position: absolute;
  top: 12px;
  left: 12px;
  right: 12px;
  z-index: 2;
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0;
  padding: 8px 12px;
  border-radius: 12px;
  background: rgba(0, 0, 0, 0.78);
  color: #ffffff;
}

.toast {
  top: auto;
  bottom: 12px;
}

.gap {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 64px 24px;
  text-align: center;
  color: var(--ccm-ink-muted);
}

.gap h2 {
  margin: 0;
  font-size: 1.125rem;
  color: var(--ccm-ink);
}
</style>
