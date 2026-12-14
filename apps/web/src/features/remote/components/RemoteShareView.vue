<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Check, Copy, TriangleAlert } from 'lucide-vue-next'
import { SettingSection } from '@features/settings'
import { useShareablePanes } from '../composables/useShareablePanes'
import { canCreate, GUEST_MAX_PANES, GUEST_TTL_DEFAULT, GUEST_TTLS, guestCreate, guestList, guestRevoke, pickRows, toggleKey, ttlLabelKey, type GuestLink } from '../lib/remoteGuest'
import { useRemoteStore } from '../stores/remote'
import RemoteShareLinkRow from './RemoteShareLinkRow.vue'

const { t } = useI18n()
const remote = useRemoteStore()
const tabs = useShareablePanes()

const links = ref<GuestLink[]>([])
const picked = ref<string[]>([])
const ttl = ref(GUEST_TTL_DEFAULT)
const busy = ref(false)
const error = ref<string | null>(null)
const url = ref('')
const copied = ref(false)

const rows = computed(() => pickRows(tabs.value))
const titles = computed(() => new Map(rows.value.map((r) => [r.key, r.title])))
const enabled = computed(() => !!remote.status?.enabled)
const relayReady = computed(() => !!remote.status?.relayUrl || remote.status?.relay === 'online')
const ready = computed(() => canCreate({ enabled: enabled.value, relayReady: relayReady.value, picked: picked.value.length, links: links.value.length }))
const blocker = computed(() => (!enabled.value ? 'off' : !relayReady.value ? 'no_relay' : links.value.length >= 5 ? 'full' : null))
const ttlText = (s: number): string => {
  const l = ttlLabelKey(s)
  return t(l.unit === 'm' ? 'remoteShare.ttlM' : 'remoteShare.ttlH', { n: l.n })
}

async function reload(): Promise<void> {
  const r = await guestList()
  if (r.ok) links.value = r.links
}

async function create(): Promise<void> {
  if (!ready.value || busy.value) return
  busy.value = true
  error.value = null
  const r = await guestCreate(picked.value, ttl.value)
  busy.value = false
  links.value = r.links.length || r.ok ? r.links : links.value
  if (!r.ok || !r.url) {
    error.value = r.error ?? 'internal'
    return
  }
  url.value = r.url
  copied.value = false
  picked.value = []
}

async function revoke(id: string): Promise<void> {
  const r = await guestRevoke(id)
  if (r.ok || r.links.length) links.value = r.links
  if (!r.ok) error.value = r.error ?? 'internal'
}

async function copy(): Promise<void> {
  try {
    await navigator.clipboard.writeText(url.value)
    copied.value = true
  } catch {
    copied.value = false
  }
}

function dismiss(): void {
  url.value = ''
  copied.value = false
}

watch(() => remote.status?.guestRev, () => void reload())

onMounted(() => void reload())
</script>

<template>
  <SettingSection id="remote-share" :title="t('remoteShare.title')">
    <div class="space-y-3 px-3 py-2" data-remote-share>
      <p class="flex items-start gap-2 text-xs text-ink-muted" data-share-warning>
        <TriangleAlert :size="14" class="mt-0.5 shrink-0 text-warning" aria-hidden="true" />
        <span class="min-w-0">{{ t('remoteShare.warning') }}</span>
      </p>

      <div v-if="url" class="space-y-1.5 rounded-control bg-fill p-2" data-share-created role="status">
        <p class="text-xs font-medium">{{ t('remoteShare.created') }}</p>
        <div class="flex items-center gap-2">
          <input type="text" readonly class="ccm-field min-w-0 flex-1 text-xs" :value="url" :aria-label="t('remoteShare.urlLabel')" data-share-url data-share-hide @focus="($event.target as HTMLInputElement).select()" />
          <button type="button" class="ccm-btn ccm-btn-primary" data-share-copy @click="copy">
            <component :is="copied ? Check : Copy" :size="13" aria-hidden="true" />
            {{ t(copied ? 'remoteShare.copied' : 'remoteShare.copy') }}
          </button>
          <button type="button" class="ccm-btn" data-share-dismiss @click="dismiss">{{ t('remoteShare.done') }}</button>
        </div>
        <p class="text-2xs text-ink-faint">{{ t('remoteShare.onlyNow') }}</p>
      </div>

      <div>
        <p class="mb-1 text-xs font-medium" id="share-panes-label">{{ t('remoteShare.panes', { n: picked.length, max: GUEST_MAX_PANES }) }}</p>
        <p v-if="!rows.length" class="text-2xs text-ink-faint" data-share-no-panes>{{ t('remoteShare.noPanes') }}</p>
        <ul v-else class="max-h-48 divide-y divide-line overflow-y-auto overflow-x-hidden rounded-control border border-line" role="group" aria-labelledby="share-panes-label" data-share-panes>
          <li v-for="r in rows" :key="r.key">
            <label class="flex min-h-9 cursor-pointer items-center gap-2 px-2 py-1 text-sm">
              <input type="checkbox" class="shrink-0" :checked="picked.includes(r.key)" :disabled="!picked.includes(r.key) && picked.length >= GUEST_MAX_PANES" :data-share-pane="r.key" @change="picked = toggleKey(picked, r.key)" />
              <span class="min-w-0 flex-1 truncate" data-share-hide>{{ r.title }}</span>
              <span v-if="r.group" class="max-w-[40%] shrink-0 truncate text-2xs text-ink-faint" data-share-hide>{{ r.group }}</span>
            </label>
          </li>
        </ul>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <span class="text-xs font-medium">{{ t('remoteShare.duration') }}</span>
        <div class="ccm-seg inline-flex gap-0.5 rounded-control p-0.5" role="radiogroup" :aria-label="t('remoteShare.duration')" data-share-ttl>
          <button
            v-for="s in GUEST_TTLS"
            :key="s"
            type="button"
            role="radio"
            :aria-checked="ttl === s"
            :data-share-ttl-value="s"
            class="inline-flex h-6 shrink-0 cursor-pointer items-center rounded-inner px-2 text-2xs font-medium whitespace-nowrap transition-colors duration-(--ccm-dur-fast) ease-out-quint"
            :class="ttl === s ? 'ccm-seg-thumb ccm-seg-on' : 'text-ink-muted hover:text-ink'"
            @click="ttl = s"
          >
            {{ ttlText(s) }}
          </button>
        </div>
        <button type="button" class="ccm-btn ccm-btn-primary ml-auto" :disabled="!ready || busy" data-share-create @click="create">{{ t('remoteShare.create') }}</button>
      </div>

      <p v-if="blocker" class="text-2xs text-ink-faint" data-share-blocker>{{ t(`remoteShare.error.${blocker}`) }}</p>
      <p v-if="error" class="flex items-start gap-1.5 text-xs text-warning" role="alert" data-share-error>
        <TriangleAlert :size="13" class="mt-0.5 shrink-0" aria-hidden="true" />
        {{ t(`remoteShare.error.${error}`) }}
      </p>
    </div>

    <div v-if="links.length" class="divide-y divide-line border-t border-line" data-share-links>
      <RemoteShareLinkRow v-for="l in links" :key="l.id" :link="l" :titles="titles" @revoke="revoke" />
    </div>
    <p v-else class="px-3 pb-2 text-2xs text-ink-faint" data-share-empty>{{ t('remoteShare.empty') }}</p>
  </SettingSection>
</template>
