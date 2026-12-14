<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, Info, LoaderCircle, Plus, UserRound } from 'lucide-vue-next'
import { SettingEmbed, flashSettingRow, SettingHint } from '@features/settings'
import type { Rect } from '../../../core/lib/menu'
import { useExtrasStore } from '../../../core/stores/extras'
import { useUiStore } from '../../../core/stores/ui'
import { AUTO_PICK, PROVIDERS, autoTarget, canAuto, rowTags, selectedId } from '../lib/accountView'
import type { AccountProvider } from '../lib/bridge'
import { useMinuteClock } from '../composables/useMinuteClock'
import { useAccountsStore } from '../stores/accounts'
import AccountMenu from './AccountMenu.vue'
import AccountRow from './AccountRow.vue'

const { t } = useI18n()
const store = useAccountsStore()
const extras = useExtrasStore()
const ui = useUiStore()
const clock = useMinuteClock()

const menu = ref<{ provider: AccountProvider; id: string; at: Rect; trigger: HTMLElement | null } | null>(null)
const confirming = ref<{ provider: AccountProvider; id: string } | null>(null)

onMounted(() => {
  store.startWatching()
  void store.load()
})

const firstLoad = computed(() => store.loading && !store.loaded)
const noneSignedIn = (provider: AccountProvider): boolean => store.groups[provider].list.every((a) => !a.loggedIn)
const emailOfMenu = computed(() => {
  const m = menu.value
  return m ? (store.groups[m.provider].list.find((a) => a.id === m.id)?.email ?? null) : null
})
const emailOfConfirm = computed(() => {
  const c = confirming.value
  return c ? (store.groups[c.provider].list.find((a) => a.id === c.id)?.email ?? t('accounts.thisMachine')) : ''
})
const showBridge = (provider: AccountProvider): boolean =>
  provider === 'claude' && canAuto(store.groups.claude) && !extras.statusLineCommand && autoTarget(store.groups.claude, store.limitsByHome.claude) === null

function openBridge(): void {
  ui.settingsPage = 'integrations'
  flashSettingRow('statusLine')
}

function openMenu(provider: AccountProvider, id: string, at: Rect, trigger: HTMLElement | null): void {
  menu.value = { provider, id, at, trigger }
}

function menuRelogin(): void {
  const m = menu.value
  menu.value = null
  if (m) void store.relogin(m.provider, m.id)
}

function menuRemove(): void {
  const m = menu.value
  menu.value = null
  if (m) confirming.value = { provider: m.provider, id: m.id }
}

async function confirmRemove(): Promise<void> {
  const c = confirming.value
  confirming.value = null
  if (!c) return
  const n = store.paneCountByAccount[c.provider][c.id] ?? 0
  await store.remove(c.provider, c.id, Array.from({ length: n }, () => `${c.provider}:${c.id}`))
}

const failedText = (reason: string | null): string => (reason === 'listener' ? t('accounts.failed.listener') : reason === 'timeout' ? t('accounts.failed.timeout') : t('accounts.failed.other'))
</script>

<template>
  <div data-settings-accounts>
    <SettingEmbed id="accountsList">
     <div>
      <h3 class="text-sm font-semibold text-ink">{{ t('accounts.title') }}</h3>
      <SettingHint class="mt-0.5 text-xs text-ink-muted" :text="t('stHint.accounts')" :info="t('accounts.intro')" />

      <div v-if="store.loadFailed" class="mt-3 flex flex-wrap items-center gap-2 rounded-control bg-warning-soft px-3 py-2 text-xs text-warning" role="alert" data-accounts-error>
        <CircleAlert :size="14" class="shrink-0" aria-hidden="true" />
        <span class="min-w-0 flex-1 text-ink">{{ t('accounts.loadFailed') }}</span>
        <button type="button" class="ccm-btn" data-accounts-retry @click="store.load()">{{ t('accounts.retry') }}</button>
      </div>

      <p v-if="firstLoad" class="mt-3 flex items-center gap-2 text-xs text-ink-muted" role="status" data-accounts-loading>
        <LoaderCircle :size="14" class="shrink-0 animate-spin motion-reduce:animate-none" aria-hidden="true" />
        {{ t('accounts.loading') }}
      </p>

      <section v-for="provider in PROVIDERS" :key="provider" class="mt-4" :aria-label="t('accounts.list', { provider: t(`accounts.group.${provider}`) })" :data-accounts-group="provider">
        <div class="mb-1.5 flex items-center gap-3">
          <h4 class="min-w-0 flex-1 text-xs font-medium text-ink-muted">{{ t(`accounts.group.${provider}`) }}</h4>
          <button type="button" class="ccm-btn" :disabled="store.pending[provider]?.state === 'waiting'" :data-accounts-add="provider" @click="store.add(provider)">
            <Plus :size="13" aria-hidden="true" />
            {{ t('accounts.add') }}
          </button>
        </div>

        <div class="ccm-group overflow-hidden">
          <div role="radiogroup" :aria-label="t('accounts.list', { provider: t(`accounts.group.${provider}`) })" class="divide-y divide-line">
            <AccountRow
              v-if="canAuto(store.groups[provider])"
              auto
              :email="null"
              :auto-email="autoTarget(store.groups[provider], store.limitsByHome[provider])?.email ?? null"
              :selected="selectedId(store.groups[provider]) === AUTO_PICK"
              @pick="store.pick(provider, AUTO_PICK)"
            />
            <AccountRow
              v-for="a in store.groups[provider].list"
              :key="a.id"
              :email="a.email"
              :tags="rowTags(a, store.paneCountByAccount[provider][a.id] ?? 0, store.limitsByHome[provider], clock)"
              :selected="selectedId(store.groups[provider]) === a.id"
              @pick="store.pick(provider, a.id)"
              @relogin="store.relogin(provider, a.id)"
              @menu="(at, trigger) => openMenu(provider, a.id, at, trigger)"
            />
          </div>

          <div v-if="confirming && confirming.provider === provider" class="flex flex-wrap items-center gap-2 border-t border-line bg-fill/40 px-3 py-2" role="alertdialog" :aria-label="t('accounts.removeConfirm')" data-account-confirm>
            <CircleAlert :size="14" class="shrink-0 text-danger" aria-hidden="true" />
            <p class="min-w-0 flex-1 basis-48 text-xs text-ink break-words">{{ t('accounts.removeAsk', { email: emailOfConfirm }) }}</p>
            <button type="button" class="ccm-btn" @click="confirming = null">{{ t('accounts.cancel') }}</button>
            <button type="button" class="ccm-btn ccm-btn-primary" data-account-confirm-remove @click="confirmRemove">{{ t('accounts.removeConfirm') }}</button>
          </div>

          <div v-if="store.pending[provider]?.state === 'waiting'" class="flex flex-wrap items-center gap-2 border-t border-line px-3 py-2 text-xs" role="status" data-account-waiting>
            <LoaderCircle :size="14" class="shrink-0 animate-spin text-warning motion-reduce:animate-none" aria-hidden="true" />
            <span class="min-w-0 flex-1 basis-40 text-warning">{{ t('accounts.waiting') }}</span>
            <button type="button" class="ccm-btn" data-account-cancel @click="store.cancel(provider)">{{ t('accounts.cancel') }}</button>
          </div>

          <div v-else-if="store.pending[provider]?.state === 'failed'" class="flex flex-wrap items-center gap-2 border-t border-line px-3 py-2 text-xs" role="alert" data-account-failed>
            <CircleAlert :size="14" class="shrink-0 text-danger" aria-hidden="true" />
            <span class="min-w-0 flex-1 basis-40 text-ink">{{ failedText(store.pending[provider]?.reason ?? null) }}</span>
            <button v-if="store.pending[provider]?.reason === 'listener'" type="button" class="ccm-btn ccm-btn-primary" data-account-login-pane @click="store.openLoginPane(provider)">{{ t('accounts.openLoginPane') }}</button>
            <button type="button" class="ccm-btn" @click="store.dismiss(provider)">{{ t('accounts.dismiss') }}</button>
          </div>
        </div>

        <p v-if="store.loaded && !store.loadFailed && noneSignedIn(provider)" class="mt-2 flex items-start gap-2 text-xs text-ink-muted" data-accounts-empty>
          <UserRound :size="14" class="mt-px shrink-0" aria-hidden="true" />
          {{ t('accounts.empty') }}
        </p>

        <p v-if="showBridge(provider)" class="mt-2 flex flex-wrap items-center gap-2 text-xs text-ink-muted" data-accounts-bridge>
          <Info :size="14" class="shrink-0" aria-hidden="true" />
          <span class="min-w-0 flex-1 basis-48">{{ t('accounts.bridge') }}</span>
          <button type="button" class="ccm-btn" @click="openBridge">{{ t('accounts.bridgeOpen') }}</button>
        </p>
      </section>
     </div>
    </SettingEmbed>

    <AccountMenu v-if="menu" :at="menu.at" :trigger="menu.trigger" :account-id="menu.id" :email="emailOfMenu" @relogin="menuRelogin" @remove="menuRemove" @close="menu = null" />
  </div>
</template>
