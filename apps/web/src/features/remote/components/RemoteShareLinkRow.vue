<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleDashed, Eye } from 'lucide-vue-next'
import { now } from '../../../core/lib/format'
import { linkPaneNames, linkState, timeLeft, type GuestLink } from '../lib/remoteGuest'

const props = defineProps<{ link: GuestLink; titles: ReadonlyMap<string, string> }>()
const emit = defineEmits<{ revoke: [id: string] }>()
const { t } = useI18n()

const asking = ref(false)
const busy = ref(false)

const state = computed(() => linkState(props.link))
const names = computed(() => linkPaneNames(props.link, props.titles))
const left = computed(() => timeLeft(props.link.exp, now.value))
const leftText = computed(() => {
  if (left.value.expired) return t('remoteShare.expired')
  return left.value.h > 0 ? t('remoteShare.leftHm', { h: left.value.h, m: left.value.m }) : t('remoteShare.leftM', { m: left.value.m })
})
const icon = computed(() => (state.value === 'live' ? Eye : state.value === 'closed' ? CircleCheck : CircleDashed))
const tone = computed(() => (state.value === 'live' ? 'bg-success-soft text-success' : 'bg-fill text-ink-muted'))

function confirm(): void {
  busy.value = true
  emit('revoke', props.link.id)
}
</script>

<template>
  <div class="flex min-h-12 items-center gap-3 px-3 py-2" :data-share-link="link.id" :data-share-state="state">
    <div class="min-w-0 flex-1">
      <p class="truncate text-sm font-medium" data-share-link-panes data-share-hide>
        {{ names.names.join(', ') }}<span v-if="names.more" class="text-ink-muted">{{ t('remoteShare.more', { n: names.more }) }}</span>
      </p>
      <p class="mt-0.5 flex flex-wrap items-center gap-x-2 text-2xs text-ink-faint">
        <span>{{ t('remoteShare.paneCount', { n: link.panes.length }) }}</span>
        <span data-share-left>{{ leftText }}</span>
      </p>
    </div>
    <Transition name="ccm-fade" mode="out-in">
      <div v-if="!asking" key="state" class="flex shrink-0 items-center gap-2">
        <span class="inline-flex h-5 items-center gap-1 rounded-inner px-1.5 text-2xs font-medium" :class="tone" data-share-state-chip>
          <component :is="icon" :size="12" aria-hidden="true" />
          {{ t(`remoteShare.state.${state}`) }}
        </span>
        <button type="button" class="ccm-btn ccm-btn-danger" :aria-label="t('remoteShare.revokeLabel', { names: names.names.join(', ') })" data-share-revoke @click="asking = true">{{ t('remoteShare.revoke') }}</button>
      </div>
      <div v-else key="ask" class="flex shrink-0 items-center gap-2" role="group" :aria-label="t('remoteShare.revokeAsk')">
        <span class="hidden text-xs text-ink-muted sm:inline">{{ t('remoteShare.revokeAsk') }}</span>
        <button type="button" class="ccm-btn ccm-btn-danger" :disabled="busy" data-share-revoke-yes @click="confirm">{{ t('remoteShare.revokeYes') }}</button>
        <button type="button" class="ccm-btn" :disabled="busy" data-share-revoke-no @click="asking = false">{{ t('remoteV97.cancel') }}</button>
      </div>
    </Transition>
  </div>
</template>
