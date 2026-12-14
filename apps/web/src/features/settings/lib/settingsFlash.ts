const HIDDEN_ROWS = new Set(['disk', 'phone'])
const ADVANCED_ROWS = new Set(['office'])
const FOLD_BODY = '[data-advanced-body]'

export function foldToggleOf(row: HTMLElement, root: ParentNode = document): HTMLElement | null {
  const panel = row.closest<HTMLElement>('[data-setting-tab]')
  if (panel && panel.style.display === 'none') {
    const [bar, value] = (panel.dataset.settingTab ?? '').split(':')
    const tab = bar && value ? root.querySelector<HTMLElement>(`[data-setting-tabbar="${bar}"] [data-value="${value}"]`) : null
    if (tab) return tab
  }
  const body = row.closest<HTMLElement>(FOLD_BODY)
  if (!body || !body.id || body.style.display !== 'none') return null
  return root.querySelector<HTMLElement>(`[aria-controls="${body.id}"][aria-expanded="false"]`)
}
export const REMOTE_ADVANCED_ROWS = new Set(['remoteInstall', 'remoteRelay', 'remotePush', 'remoteBlocked', 'remoteTrusted', 'remoteAccess', 'remoteLog'])
const REMINDER_ROWS = new Set(['break', 'stuck', 'contextWarn', 'budget'])
const TRIES = 25
const EVERY_MS = 40
const FLASH_MS = 1400

function scroller(el: HTMLElement): HTMLElement | null {
  for (let p = el.parentElement; p; p = p.parentElement) {
    if (p.scrollHeight > p.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(p).overflowY)) return p
  }
  return null
}

export function centerRow(row: HTMLElement): void {
  const box = scroller(row)
  if (!box) return
  const r = row.getBoundingClientRect()
  const b = box.getBoundingClientRect()
  box.scrollTop += r.top - b.top - Math.max(0, (b.height - r.height) / 2)
}

/** Settings opens on its page a tick or two after the request, so the row is awaited rather than assumed. */
export function flashSettingRow(id: string, root: ParentNode = document): void {
  let tries = 0
  const look = (): void => {
    if (HIDDEN_ROWS.has(id)) root.querySelector<HTMLElement>('[data-notify-more][aria-expanded="false"]')?.click()
    if (ADVANCED_ROWS.has(id)) root.querySelector<HTMLElement>('[data-general-more][aria-expanded="false"]')?.click()
    const fold = REMOTE_ADVANCED_ROWS.has(id) ? root.querySelector<HTMLElement>('[data-remote-more][aria-expanded="false"]') : null
    if (fold) {
      fold.click()
      if (++tries < TRIES) window.setTimeout(look, EVERY_MS)
      return
    }
    if (REMINDER_ROWS.has(id)) root.querySelector<HTMLElement>('[data-reminders-more][aria-expanded="false"]')?.click()
    const row = root.querySelector<HTMLElement>(`[data-setting-row="${id}"]`)
    if (!row) {
      if (++tries < TRIES) window.setTimeout(look, EVERY_MS)
      return
    }
    const toggle = foldToggleOf(row, root)
    if (toggle) {
      toggle.click()
      if (++tries < TRIES) window.setTimeout(look, EVERY_MS)
      return
    }
    centerRow(row)
    row.classList.add('ccm-setting-flash')
    window.setTimeout(() => row.classList.remove('ccm-setting-flash'), FLASH_MS)
  }
  window.setTimeout(look, EVERY_MS)
}
