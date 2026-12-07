<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Check, CircleCheck, Plus, Sparkles, TriangleAlert } from 'lucide-vue-next'
import { AUTO_PICK, PROVIDERS, canAuto, chipLabel, limitPct, selectedId } from '../lib/accountView'
import type { AccountInfo, AccountProvider } from '../lib/bridge'
import { loginExpiry, type LoginExpiry } from '../lib/loginExpiry'
import { useMinuteClock } from '../composables/useMinuteClock'
import { useAccountsStore } from '../stores/accounts'
import ExpiryChip from './ExpiryChip.vue'

const { t } = useI18n()
const store = useAccountsStore()

const open = ref<AccountProvider | null>(null)
const panel = ref<HTMLElement | null>(null)
const style = ref<Record<string, string>>({})
let trigger: HTMLElement | null = null

onMounted(() => store.startWatching())

const clock = useMinuteClock()
const expiryOf = (a: AccountInfo): LoginExpiry | null => (a.loggedIn ? loginExpiry(a.loginExpiresAt, clock.value) : null)
const providerName =(p: AccountProvider): string => t(`accounts.group.${p}`)
const labelOf = (p: AccountProvider): string => {
  const l = chipLabel(store.groups[p], store.limitsByHome[p])
  const email = l.email ?? t('accounts.footer.noEmail')
  if (l.kind === 'auto') return l.email ? t('accounts.autoLabel', { email }) : t('accounts.auto')
  return t('accounts.footer.chip', { provider: providerName(p), email })
}
const ariaOf = (p: AccountProvider): string => {
  const l = chipLabel(store.groups[p], store.limitsByHome[p])
  if (l.kind === 'auto') return t('accounts.footer.autoAria', { provider: providerName(p) })
  return t('accounts.footer.chipAria', { provider: providerName(p), email: l.email ?? t('accounts.footer.noEmail') })
}
const limitOf = (p: AccountProvider, homeKey: string): string => {
  const l = store.limitsByHome[p][homeKey]
  return l ? t('accounts.limit', { pct: limitPct(l) }) : ''
}

function place(): void {
  const r = trigger?.getBoundingClientRect()
  if (!r) return
  style.value = { left: `${Math.max(8, Math.min(r.left, window.innerWidth - 328))}px`, bottom: `${Math.max(8, window.innerHeight - r.top + 6)}px` }
}

function close(back = false): void {
  if (!open.value) return
  open.value = null
  if (back) trigger?.focus()
}

function toggle(p: AccountProvider, e: MouseEvent): void {
  if (open.value === p) return close()
  trigger = e.currentTarget as HTMLElement
  place()
  store.ackAuto(p)
  open.value = p
  void nextTick(() => panel.value?.querySelector<HTMLElement>('button')?.focus())
}

function choose(p: AccountProvider, id: string): void {
  close(true)
  void store.pick(p, id)
}

function signAgain(p: AccountProvider, id: string): void {
  close(true)
  void store.relogin(p, id)
}

function addAccount(p: AccountProvider): void {
  close(true)
  void store.add(p)
}

function onPointer(e: PointerEvent): void {
  const el = e.target as Node
  if (panel.value?.contains(el) || trigger?.contains(el)) return
  close()
}

function onKey(e: KeyboardEvent): void {
  if (e.key !== 'Escape' || !open.value) return
  e.preventDefault()
  close(true)
}

onMounted(() => {
  document.addEventListener('pointerdown', onPointer, true)
  document.addEventListener('keydown', onKey, true)
  window.addEventListener('resize', place)
})
onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', onPointer, true)
  document.removeEventListener('keydown', onKey, true)
  window.removeEventListener('resize', place)
})

const chip =
  'ccm-press inline-flex h-full shrink-0 cursor-pointer items-center gap-1 rounded-inner px-1.5 whitespace-nowrap transition-colors duration-(--ccm-dur-fast) hover:bg-fill focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent @max-[520px]:hidden'
const item =
  'ccm-press flex min-h-8 w-full cursor-pointer items-start gap-2 rounded-inner px-2 py-1.5 text-left text-xs text-ink hover:bg-fill focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent'
</script>

<template>
  <template v-for="p in PROVIDERS" :key="p">
    <button
      v-if="store.switcher[p]"
      type="button"
      :class="[chip, store.autoChanged(p) ? 'text-accent-ink' : '']"
      :aria-label="ariaOf(p)"
      :aria-expanded="open === p"
      aria-haspopup="menu"
      :data-ws-footer-account="p"
      @click="toggle(p, $event)"
    >
      <Sparkles v-if="selectedId(store.groups[p]) === AUTO_PICK" :size="12" class="shrink-0" aria-hidden="true" />
      <span class="tabular-nums">{{ labelOf(p) }}</span>
    </button>
  </template>
  <Teleport to="body">
    <div v-if="open" ref="panel" class="ccm-sheet fixed z-50 flex w-80 max-w-[calc(100vw-16px)] flex-col gap-0.5 p-1" :style="style" role="menu" :aria-label="t('accounts.footer.menu', { provider: providerName(open) })" data-account-switch-menu>
      <button v-if="canAuto(store.groups[open])" type="button" role="menuitemradio" :aria-checked="selectedId(store.groups[open]) === AUTO_PICK" :class="item" data-account-switch="auto" @click="choose(open, AUTO_PICK)">
        <Sparkles :size="13" class="mt-0.5 shrink-0 text-accent-ink" aria-hidden="true" />
        <span class="min-w-0 flex-1">
          <span class="block">{{ t('accounts.auto') }}</span>
          <span class="block text-2xs text-ink-muted">{{ t('accounts.autoHint') }}</span>
        </span>
        <Check v-if="selectedId(store.groups[open]) === AUTO_PICK" :size="13" class="mt-0.5 shrink-0 text-accent-ink" aria-hidden="true" />
      </button>
      <div v-if="canAuto(store.groups[open])" class="mx-2 my-0.5 border-t border-line" role="separator" />
      <template v-for="a in store.groups[open].list" :key="a.id">
      <button type="button" role="menuitemradio" :aria-checked="selectedId(store.groups[open]) === a.id" :class="item" :data-account-switch="a.id" @click="choose(open, a.id)">
        <TriangleAlert v-if="!a.loggedIn" :size="13" class="mt-0.5 shrink-0 text-warning" aria-hidden="true" />
        <CircleCheck v-else :size="13" class="mt-0.5 shrink-0 text-success" aria-hidden="true" />
        <span class="min-w-0 flex-1 break-all">{{ a.email ?? t('accounts.thisMachine') }}</span>
        <span v-if="!a.loggedIn" class="mt-0.5 shrink-0 text-2xs font-medium text-warning">{{ t('accounts.relogin') }}</span>
        <ExpiryChip v-else-if="expiryOf(a)" :expiry="expiryOf(a)!" />
        <span v-else-if="limitOf(open, a.homeKey)" class="mt-0.5 shrink-0 text-2xs text-ink-muted tabular-nums">{{ limitOf(open, a.homeKey) }}</span>
        <Check v-if="selectedId(store.groups[open]) === a.id" :size="13" class="mt-0.5 shrink-0 text-accent-ink" aria-hidden="true" />
      </button>
      <button v-if="expiryOf(a)" type="button" role="menuitem" :class="item" :data-account-expiry-relogin="a.id" @click="signAgain(open, a.id)">
        <span class="w-[13px] shrink-0" aria-hidden="true" />
        <span class="min-w-0 flex-1 font-medium text-accent-ink">{{ t('accountsExpiry.signAgainFor', { email: a.email ?? t('accounts.thisMachine') }) }}</span>
      </button>
      </template>
      <div class="mx-2 my-0.5 border-t border-line" role="separator" />
      <button type="button" role="menuitem" :class="item" data-account-switch-add @click="addAccount(open)">
        <Plus :size="13" class="mt-0.5 shrink-0 text-ink-muted" aria-hidden="true" />
        {{ t('accounts.add') }}
      </button>
    </div>
  </Teleport>
</template>
