import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { createI18n } from 'vue-i18n'
import { TOAST_KINDS } from '@ccm/shared'
import en from '../../../i18n/en'
import vi from '../../../i18n/vi'
import v79 from '../i18n/ui-v79-settings'
import remoteV97 from '../../remote/i18n/remote-v97'
import devicesV113 from '../../devices/i18n/devices-v113'
import { useSettingsStore } from '../../../core/stores/settings'
import { NEXT_ONLY_PAGES, NOTIFY_ROWS, SETTINGS_PAGES, entries, nextEntries, pageAvailable, isSettingsPage, resolvePage, loadPage, pageVisible, savePage, searchSettings, type SettingsEnv } from './index'

const all: SettingsEnv = {
  terminals: true,
  mac: false,
  loginItem: true,
  zoom: true,
  awake: true,
  github: true,
  run: true,
  capture: true,
  agentData: true,
  phone: true,
  telegram: true,
  remote: true,
  devices: true,
  disk: true,
  updater: true,
  backup: true,
  grants: true,
  statusLine: true,
  toast: true,
  notifyData: true,
  deepseek: true,
  xmlPreview: true,
  bugReport: true,
  desktop: true,
}

function translator(locale: 'en' | 'vi') {
  const base = locale === 'en' ? en : vi
  const i18n = createI18n({ legacy: false, locale, messages: { [locale]: { ...base, ...v79[locale], ...remoteV97[locale], ...devicesV113[locale] } }, missingWarn: false, fallbackWarn: false })
  return { t: (k: string) => i18n.global.t(k), te: (k: string) => i18n.global.te(k) }
}

describe('settings metadata', () => {
  for (const locale of ['en', 'vi'] as const) {
    it(`every label and hint key resolves in ${locale}`, () => {
      const { te } = translator(locale)
      const missing = [true, false].flatMap((mac) => entries(mac).flatMap((e) => [e.labelKey, e.hintKey].filter((k): k is string => !!k && !te(k))))
      expect(missing).toEqual([])
    })
    it(`every page has a ${locale} name`, () => {
      const { te } = translator(locale)
      expect(SETTINGS_PAGES.filter((p) => !te(`settingsV79.pages.${p}`))).toEqual([])
    })
  }

  it('new messages compile and have the same keys in both languages', () => {
    const leaves = (o: Record<string, unknown>, p = ''): string[] =>
      Object.entries(o).flatMap(([k, v]) => (typeof v === 'string' ? [`${p}${k}`] : leaves(v as Record<string, unknown>, `${p}${k}.`)))
    expect(leaves(v79.vi)).toEqual(leaves(v79.en))
    for (const locale of ['en', 'vi'] as const) {
      const i18n = createI18n({ legacy: false, locale, messages: { [locale]: v79[locale] }, missingWarn: false, fallbackWarn: false })
      for (const k of leaves(v79[locale])) expect(() => i18n.global.t(k, { what: 'x', q: 'y' })).not.toThrow()
    }
  })

  it('entry ids are unique per page', () => {
    const ids = entries(false).map((e) => `${e.page}:${e.id}`)
    expect(new Set(ids).size).toBe(ids.length)
  })

  it('finds the sound row in English and Vietnamese and points at the notify page', () => {
    for (const [locale, q] of [['en', 'sound'], ['vi', 'âm'], ['vi', 'am bao']] as const) {
      const { t } = translator(locale)
      const hit = searchSettings(q, entries(false), all, t).find((h) => h.id === 'sound')
      expect(hit?.page).toBe('notify')
    }
  })

  it('an accented query matches accents exactly, a plain one ignores them', () => {
    const { t } = translator('vi')
    const ids = (q: string) => searchSettings(q, entries(false), all, t).map((h) => h.id)
    const strict = ids('âm')
    expect(strict).toContain('sound')
    expect(strict).not.toContain('dim')
    expect(strict).not.toContain('keyHints')
    expect(ids('am')).toContain('sound')
    expect(ids('thông báo').length).toBeGreaterThan(0)
    expect(ids('thong bao').length).toBeGreaterThan(0)
    expect(ids('ăăăz')).toEqual([])
  })

  it('ranks a label word start before a hint-only match', () => {
    const { t } = translator('en')
    const hits = searchSettings('sound', entries(false), all, t)
    expect(hits[0]?.id).toBe('sound')
  })

  it('requires every word and ignores case', () => {
    const { t } = translator('en')
    expect(searchSettings('AUTO save', entries(false), all, t).some((h) => h.id === 'autoSave')).toBe(true)
    expect(searchSettings('auto zzzz', entries(false), all, t)).toEqual([])
    expect(searchSettings('   ', entries(false), all, t)).toEqual([])
  })

  it('skips rows and pages the platform does not have', () => {
    const { t } = translator('en')
    const env = { ...all, terminals: false, github: false, phone: false }
    const ids = searchSettings('a', entries(false), env, t).map((h) => h.id)
    expect(ids).not.toContain('autoSave')
    expect(ids).not.toContain('github')
    expect(ids).not.toContain('phone')
    expect(pageVisible('notify', env)).toBe(true)
    expect(pageVisible('workspace', env)).toBe(true)
  })
})

describe('notification table rows', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('lists every system-alert kind exactly once', () => {
    expect(NOTIFY_ROWS.map((r) => r.kind).sort()).toEqual([...TOAST_KINDS].sort())
  })

  it('keeps all six in-app switches, each on a real settings key', () => {
    const keys = NOTIFY_ROWS.flatMap((r) => (r.inApp ? [r.inApp] : []))
    expect(keys.sort()).toEqual(['notifyContext', 'notifyDone', 'notifyLimit', 'notifyLoop', 'notifyStuck', 'notifyWaiting'])
    const store = useSettingsStore()
    for (const k of keys) expect(typeof store[k]).toBe('boolean')
  })

  it('system-alert-only kinds are hidden from search when that channel is missing', () => {
    const { t } = translator('en')
    const ids = searchSettings('forgotten', entries(false), { ...all, toast: false }, t).map((h) => h.id)
    expect(ids).not.toContain('event-idle')
    expect(searchSettings('forgotten', entries(false), all, t).map((h) => h.id)).toContain('event-idle')
  })
})

describe('remembered page', () => {
  beforeEach(() => localStorage.clear())

  it('round-trips and falls back to general', () => {
    expect(loadPage()).toBe('general')
    savePage('notify')
    expect(loadPage()).toBe('notify')
    localStorage.setItem('ccm.settings.page', 'nope')
    expect(loadPage()).toBe('general')
    expect(isSettingsPage('data')).toBe(true)
    expect(isSettingsPage('nope')).toBe(false)
  })

  it('next only pages hide in classic and show in next', () => {
    for (const p of NEXT_ONLY_PAGES) {
      expect(pageAvailable(p, all, false)).toBe(false)
      expect(pageAvailable(p, all, true)).toBe(true)
    }
    expect(pageAvailable('general', all, false)).toBe(true)
  })

  it('has 11 pages with Telegram, Remote and Devices on their own and old page ids resolve to the merged page', () => {
    expect([...SETTINGS_PAGES]).toEqual(['general', 'appearance', 'workspace', 'notify', 'telegram', 'remote', 'devices', 'accounts', 'integrations', 'data', 'about'])
    const old = { editor: 'workspace', github: 'integrations', deepseek: 'integrations', access: 'data', disk: 'data' }
    for (const [from, to] of Object.entries(old)) expect(resolvePage(from)).toBe(to)
    expect(resolvePage('nope')).toBeNull()
    localStorage.setItem('ccm.settings.page', 'remote')
    expect(loadPage()).toBe('remote')
  })

  it('the devices page shows when either flag is on and hides when both are off', () => {
    const none = { ...all, devices: false, remote: false }
    expect(pageVisible('devices', none)).toBe(false)
    expect(pageVisible('devices', { ...none, devices: true })).toBe(true)
    expect(pageVisible('devices', { ...none, remote: true })).toBe(true)
    expect(pageVisible('remote', { ...none, devices: true })).toBe(false)
    expect(pageAvailable('devices', { ...none, remote: true }, false)).toBe(true)
  })

  it('the adb row needs the devices flag while the list row follows the page', () => {
    const find = (id: string) => entries(false).find((e) => e.id === id)
    expect(find('devicesList')?.page).toBe('devices')
    expect(find('devicesAdb')?.needs).toBe('devices')
    const { t } = translator('en')
    expect(searchSettings('adb', entries(false), { ...all, devices: false }, t).some((h) => h.id === 'devicesAdb')).toBe(false)
    expect(searchSettings('adb', entries(false), all, t).some((h) => h.id === 'devicesAdb')).toBe(true)
  })

  it('every entry sits on a current page and keeps its id', () => {
    const find = (id: string) => entries(false).find((e) => e.id === id)?.page
    expect(find('remoteRelay')).toBe('remote')
    expect(find('telegram')).toBe('telegram')
    expect(find('tgPair')).toBe('telegram')
    expect(find('github')).toBe('integrations')
    expect(find('dsKey')).toBe('integrations')
    expect(find('sensitive')).toBe('data')
    expect(find('autoSave')).toBe('workspace')
    for (const e of [...entries(false), ...nextEntries(false)]) expect(SETTINGS_PAGES as readonly string[]).toContain(e.page)
  })

  it('next entries move v100 and v101 rows to their own pages with unique ids and resolvable keys', () => {
    const list = nextEntries(false)
    const page = (id: string) => list.find((e) => e.id === id)?.page
    expect(page('clickMenu')).toBe('workspace')
    expect(page('menuToast')).toBe('workspace')
    expect(page('diskMap')).toBe('data')
    expect(page('disk')).toBe('data')
    const ids = list.map((e) => `${e.page}:${e.id}`)
    expect(new Set(ids).size).toBe(ids.length)
    expect(entries(false).find((e) => e.id === 'clickMenu')?.page).toBe('workspace')
    for (const locale of ['en', 'vi'] as const) {
      const { te } = translator(locale)
      expect(list.flatMap((e) => [e.labelKey, e.hintKey].filter((k): k is string => !!k && !te(k)))).toEqual([])
    }
  })
})

describe('telegram settings search', () => {
  it('finds each Telegram option on the Telegram page, and hides them without Telegram', () => {
    for (const [locale, q, id] of [['en', 'pair', 'tgPair'], ['en', 'token', 'tgToken'], ['en', 'digest', 'tgDigest'], ['en', 'big files', 'tgBigFiles'], ['vi', 'ghép', 'tgPair'], ['vi', 'giờ yên lặng telegram', 'tgQuiet']] as const) {
      const { t } = translator(locale)
      expect(searchSettings(q, entries(false), all, t).find((h) => h.id === id)?.page).toBe('telegram')
      expect(searchSettings(q, entries(false), { ...all, telegram: false }, t).some((h) => h.id === id)).toBe(false)
    }
    expect(pageVisible('telegram', { ...all, telegram: false })).toBe(false)
  })
})
