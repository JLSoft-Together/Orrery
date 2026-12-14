<script setup lang="ts">
import { computed, onMounted, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, CircleCheck, CircleOff, LoaderCircle } from 'lucide-vue-next'
import type { RemoteStatus } from '@ccm/shared'
import { SettingAdvanced, SettingEmbed, SettingHint, SettingSection, useOpenSetting } from '@features/settings'
import { hasPushSetup, hasRelaySetup } from '../composables/useRemoteSetupIpc'
import { useRemoteGuard } from '../composables/useRemoteGuard'
import { hasRemoteGuard } from '../lib/remoteGuard'
import { useRemoteStore } from '../stores/remote'
import RemoteAccessLog from './RemoteAccessLog.vue'
import RemoteGuardBlocked from './RemoteGuardBlocked.vue'
import RemoteGuardTrust from './RemoteGuardTrust.vue'
import RemoteInstallCard from './RemoteInstallCard.vue'
import RemoteLogList from './RemoteLogList.vue'
import RemotePushSetup from './RemotePushSetup.vue'
import RemoteRelaySetup from './RemoteRelaySetup.vue'

const { t } = useI18n()
const remote = useRemoteStore()
const guard = useRemoteGuard()
const openSetting = useOpenSetting()

const status = computed(() => remote.status)
const enabled = computed(() => !!status.value?.enabled)
const address = computed(() => (status.value?.addresses ?? []).map((a) => `${a}:${status.value?.port}`).join(', '))

type Tone = { icon: Component; cls: string; spin?: boolean }
const LISTEN_TONE: Record<'on' | 'off', Tone> = {
  on: { icon: CircleCheck, cls: 'text-success' },
  off: { icon: CircleAlert, cls: 'text-warning' },
}
const RELAY_TONE: Record<RemoteStatus['relay'], Tone> = {
  off: { icon: CircleOff, cls: 'text-ink-muted' },
  connecting: { icon: LoaderCircle, cls: 'text-ink-muted', spin: true },
  online: { icon: CircleCheck, cls: 'text-success' },
  error: { icon: CircleAlert, cls: 'text-warning' },
}
const listen = computed(() => LISTEN_TONE[status.value?.listening ? 'on' : 'off'])
const relay = computed(() => RELAY_TONE[status.value?.relay ?? 'off'])

const awakeOn = computed(() => status.value?.keepAwake ?? true)

onMounted(() => {
  if (hasRemoteGuard) void guard.refresh()
})
</script>

<template>
  <div data-remote-advanced>
    <SettingAdvanced page="remote" :title="t('v113Connect.advanced.title')" :hint="t('v113Connect.advanced.tag')" data-remote-more>
      <div data-remote-advanced-body>
        <SettingSection id="remote-port">
          <div class="flex items-start gap-2 px-3 py-2 text-sm" data-remote-listener :data-state="status?.listening ? 'on' : 'off'">
            <component :is="listen.icon" :size="16" class="mt-0.5 shrink-0" :class="listen.cls" aria-hidden="true" />
            <div class="min-w-0 flex-1">
              <p>{{ status?.listening ? t('remoteV97.listener.on') : t('remoteV97.listener.off') }}</p>
              <p v-if="status?.listening && address" class="mt-0.5 font-mono text-2xs break-all text-ink-muted" data-remote-address>{{ address }}</p>
            </div>
          </div>
          <div class="flex items-center gap-2 border-t border-line px-3 py-2 text-sm" data-remote-relay :data-state="status?.relay">
            <component :is="relay.icon" :size="16" class="shrink-0" :class="[relay.cls, relay.spin ? 'animate-spin' : '']" aria-hidden="true" />
            <p class="min-w-0 flex-1">{{ t(`remoteV97.relay.${status?.relay ?? 'off'}`) }}</p>
          </div>
          <SettingHint class="border-t border-line px-3 py-2 text-2xs text-ink-faint" data-remote-firewall :text="t('stHint.firewall', { port: status?.port ?? '' })" :info="t('remoteV97.firewall', { port: status?.port ?? '' })" :what="t('v113Connect.advanced.title')" />
        </SettingSection>

        <SettingEmbed id="remoteInstall">
          <SettingSection id="remote-install" :title="t('v106Install.title')">
            <RemoteInstallCard />
          </SettingSection>
        </SettingEmbed>

        <SettingEmbed v-if="hasRelaySetup" id="remoteRelay">
          <SettingSection id="remote-relay" :title="t('remoteV97.relaySetup.title')">
            <RemoteRelaySetup />
          </SettingSection>
        </SettingEmbed>

        <SettingEmbed v-if="hasPushSetup" id="remotePush">
          <SettingSection id="remote-push" :title="t('remoteV97.pushSetup.title')">
            <RemotePushSetup />
          </SettingSection>
        </SettingEmbed>

        <SettingSection id="remote-awake">
          <div class="flex items-center gap-3 px-3 py-(--ccm-density-set-py)" data-remote-awake-summary>
            <p class="min-w-0 flex-1 text-sm">{{ t('stSet.remoteAwake', { state: awakeOn ? t('stSet.remoteAwakeOn') : t('stSet.remoteAwakeOff') }) }}</p>
            <button type="button" class="ccm-btn" data-remote-awake-edit @click="openSetting('general', 'remoteAwake')">{{ t('stSet.editInGeneral') }}</button>
          </div>
        </SettingSection>

        <template v-if="hasRemoteGuard">
          <SettingEmbed id="remoteBlocked">
            <SettingSection id="remote-blocked" :title="t('remoteV98.guard.blockedTitle')">
              <RemoteGuardBlocked :blocked="remote.blocked" :busy="guard.busy.value" :error="guard.error.value" @run="guard.run" />
            </SettingSection>
          </SettingEmbed>

          <SettingEmbed id="remoteTrusted">
            <SettingSection id="remote-trusted" :title="t('remoteV98.guard.trustedTitle')">
              <RemoteGuardTrust :trusted="guard.state.value.trusted" :busy="guard.busy.value" @run="guard.run" />
            </SettingSection>
          </SettingEmbed>

          <SettingEmbed id="remoteAccess">
            <SettingSection id="remote-access" :title="t('remoteV98.guard.logTitle')">
              <RemoteAccessLog :log="guard.state.value.log" :busy="guard.busy.value" @refresh="guard.refresh" @run="guard.run" />
            </SettingSection>
          </SettingEmbed>
        </template>

        <SettingEmbed id="remoteLog">
          <SettingSection id="remote-log" :title="t('remoteV97.log.title')">
            <RemoteLogList />
          </SettingSection>
        </SettingEmbed>
      </div>
    </SettingAdvanced>
  </div>
</template>
