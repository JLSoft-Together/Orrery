<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleX, FileSearch, Info, LoaderCircle, Send, ShieldCheck } from 'lucide-vue-next'
import type { BuildEntry, ReleaseFileInfo } from '@ccm/shared'
import { hasPushPhone, useRemoteStore } from '@features/remote'
import AppSelect from '../../../core/components/AppSelect.vue'
import { useRunStore } from '../stores/run'
import { buildHistory, buildPick, entryLabel, isBlocked } from '../lib/buildCheck'
import { fileInfo } from '../lib/releaseBuild'
import { PHONE_NOTES_MAX, phoneNotes, phoneVersion, sendCaption, sendFile, targetState, usbDevices, type SendTo } from '../lib/releaseSend'
import ReviewChip from './ReviewChip.vue'

const props = defineProps<{ root: string; path: string | null }>()
const { t, te, locale } = useI18n()
const run = useRunStore()
const remote = useRemoteStore()

const entries = ref<BuildEntry[]>([])
const selected = ref<string>(props.path ?? '')
const extra = ref<string[]>(props.path ? [props.path] : [])
const info = ref<ReleaseFileInfo | null>(null)
const to = ref<SendTo>('telegram')
const device = ref<string>('')
const changelog = ref('')
const sending = ref(false)
const result = ref<{ ok: boolean; text: string } | null>(null)

onMounted(async () => {
  const r = await buildHistory(props.root)
  if (r.ok) entries.value = r.entries
  if (!selected.value) selected.value = entries.value[0]?.path ?? ''
})
watch(
  () => props.path,
  (p) => {
    if (!p) return
    if (!extra.value.includes(p)) extra.value.push(p)
    selected.value = p
  },
)

const files = computed(() => {
  const seen = new Set<string>()
  const out: { path: string; label: string; entry: BuildEntry | null }[] = []
  for (const p of extra.value) if (!seen.has(p)) (seen.add(p), out.push({ path: p, label: p.split(/[\\/]/).pop() ?? p, entry: entries.value.find((e) => e.path === p) ?? null }))
  for (const e of entries.value) if (!seen.has(e.path)) (seen.add(e.path), out.push({ path: e.path, label: `${entryLabel(e)}, ${e.name}`, entry: e }))
  return out
})
const current = computed(() => files.value.find((f) => f.path === selected.value) ?? null)

watch(
  selected,
  async (p) => {
    info.value = null
    result.value = null
    if (!p) return
    const r = await fileInfo(props.root, p)
    if (r.ok && selected.value === p) info.value = r
  },
  { immediate: true },
)

const devices = computed(() => usbDevices(run.devices))
watch(devices, (list) => {
  if (!list.some((d) => d.id === device.value)) device.value = list[0]?.id ?? ''
}, { immediate: true })

const state = computed(() => targetState(to.value, { path: selected.value, blocked: isBlocked(selected.value), hasPhone: hasPushPhone(remote.devices), devices: run.devices, device: device.value || null }))
const caption = computed(() =>
  info.value
    ? sendCaption({ name: info.value.name, versionName: info.value.versionName, versionCode: info.value.versionCode, sha256: info.value.sha256, size: info.value.size, changelog: changelog.value }, locale.value, {
        version: t('releaseTools.send.labels.version'),
        size: t('releaseTools.send.labels.size'),
        sha: t('releaseTools.send.labels.sha'),
        changes: t('releaseTools.send.labels.changes'),
      })
    : '',
)
const version = computed(() => (current.value?.entry ? entryLabel(current.value.entry) : (info.value?.versionName ?? '')))

async function pick(): Promise<void> {
  const f = await buildPick(props.root)
  if (!f) return
  if (!extra.value.includes(f)) extra.value.push(f)
  selected.value = f
}

async function send(): Promise<void> {
  if (!info.value || state.value !== 'ok' || sending.value) return
  sending.value = true
  result.value = null
  try {
    const phone = to.value === 'phone'
    const r = await sendFile({
      root: props.root,
      path: info.value.path,
      to: to.value,
      device: to.value === 'usb' ? device.value : undefined,
      caption: to.value === 'telegram' ? caption.value : undefined,
      ...(phone ? { version: phoneVersion(info.value.versionName, info.value.versionCode), changelog: phoneNotes(changelog.value) } : {}),
    })
    if (!r.ok) result.value = { ok: false, text: phone && te(`releaseTools.send.phoneErrors.${r.error}`) ? t(`releaseTools.send.phoneErrors.${r.error}`) : t('releaseTools.send.failed', { code: r.error }) }
    else if (r.to === 'phone') result.value = (r.sent ?? 0) > 0 ? { ok: true, text: t('releaseTools.send.done.phone', { n: r.sent }, r.sent ?? 0) } : { ok: false, text: t('releaseTools.send.failed', { code: 'none' }) }
    else if (r.to === 'usb') result.value = { ok: true, text: t('releaseTools.send.done.usb') }
    else result.value = { ok: true, text: t(r.uploading ? 'releaseTools.send.done.uploading' : r.linkOnly ? 'releaseTools.send.done.linkOnly' : 'releaseTools.send.done.telegram') }
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-col gap-3 text-xs" data-release-send>
    <p v-if="!files.length" class="text-ink-muted" data-release-send-empty>{{ t('releaseTools.send.empty') }}</p>
    <div class="flex flex-wrap items-end gap-2">
      <div v-if="files.length" class="flex min-w-0 flex-1 flex-col gap-1">
        <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.send.file') }}</span>
        <AppSelect v-model="selected" :options="files.map((f) => ({ value: f.path, label: f.label }))" :label="t('releaseTools.send.file')" size="sm" data-release-send-file />
      </div>
      <button type="button" class="ccm-btn" data-release-send-pick @click="pick"><FileSearch :size="13" aria-hidden="true" />{{ t('releaseTools.send.pick') }}</button>
    </div>
    <ReviewChip v-if="current && version" :root="root" :app="root" :version="version" />

    <div class="flex flex-col gap-1">
      <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.send.to') }}</span>
      <div class="ccm-seg flex w-fit" role="radiogroup" :aria-label="t('releaseTools.send.to')">
        <button v-for="k in (['telegram', 'phone', 'usb'] as const)" :key="k" type="button" role="radio" :aria-checked="to === k" class="px-2.5 py-1 text-xs" :class="to === k ? 'bg-fill text-ink' : 'text-ink-muted'" :data-release-send-to="k" @click="to = k">
          {{ t(`releaseTools.send.targets.${k}`) }}
        </button>
      </div>
    </div>
    <div v-if="to === 'usb' && devices.length" class="flex flex-col gap-1">
      <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.send.device') }}</span>
      <AppSelect v-model="device" :options="devices.map((d) => ({ value: d.id, label: d.name }))" :label="t('releaseTools.send.device')" size="sm" data-release-send-device />
    </div>
    <p v-if="selected && state !== 'ok'" class="flex items-start gap-1.5 text-warning" role="status" :data-release-send-state="state"><Info :size="13" class="mt-px shrink-0" aria-hidden="true" />{{ t(`releaseTools.send.state.${state}`) }}</p>

    <label v-if="to !== 'usb'" class="flex flex-col gap-1">
      <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.send.changelog') }}</span>
      <textarea v-model="changelog" rows="3" :maxlength="to === 'phone' ? PHONE_NOTES_MAX : 600" class="ccm-field resize-y text-xs" :placeholder="t(to === 'phone' ? 'releaseTools.send.changelogPhone' : 'releaseTools.send.changelogHint')" data-release-changelog />
    </label>
    <div v-if="caption && to === 'telegram'" class="flex flex-col gap-1">
      <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.send.caption') }}</span>
      <pre class="max-h-40 overflow-y-auto rounded-inner bg-fill p-2 font-mono text-2xs break-all whitespace-pre-wrap text-ink-muted" data-release-caption>{{ caption }}</pre>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <button type="button" class="ccm-btn ccm-btn-primary" :disabled="!info || state !== 'ok' || sending" data-release-send-go @click="send">
        <LoaderCircle v-if="sending" :size="13" class="ccm-spin" aria-hidden="true" /><Send v-else :size="13" aria-hidden="true" />{{ t(sending ? 'releaseTools.send.sending' : 'releaseTools.send.send') }}
      </button>
      <span v-if="result && result.text" class="inline-flex items-center gap-1" :class="result.ok ? 'text-st-done' : 'text-st-error'" role="status" data-release-send-result>
        <component :is="result.ok ? CircleCheck : CircleX" :size="13" aria-hidden="true" />{{ result.text }}
      </span>
    </div>
    <p class="inline-flex items-center gap-1 text-2xs text-ink-faint"><ShieldCheck :size="12" aria-hidden="true" />{{ t('releaseTools.send.safe') }}</p>
  </div>
</template>
