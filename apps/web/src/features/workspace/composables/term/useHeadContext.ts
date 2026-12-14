import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { isMac } from '../../../../core/lib/platform'
import { zoomKeys } from '../../lib/paneHead'
import { paneContextMenu } from '../../lib/paneMenu'

export interface HeadContextInputs {
  multi: () => boolean
  zoomed: () => boolean
  split: () => void
  zoom: () => void
  close: () => void
  job?: { set: () => boolean; edit: (at: DOMRect) => void; clear: () => void }
  compare?: { show: () => boolean; open: () => void }
}

export function useHeadContext(o: HeadContextInputs) {
  const { t } = useI18n()
  const open = ref<{ at: DOMRect; trigger: HTMLElement | null } | null>(null)
  const entries = computed(() => paneContextMenu({ multi: o.multi(), zoomed: o.zoomed(), zoomKeys: zoomKeys(isMac), split: true, ...(o.job ? { job: { set: o.job.set() } } : {}), ...(o.compare?.show() ? { compare: true } : {}) }, t))

  function onContext(e: MouseEvent): void {
    if ((e.target as Element | null)?.closest('input, textarea, [contenteditable]')) return
    e.preventDefault()
    open.value = { at: new DOMRect(e.clientX, e.clientY, 0, 0), trigger: e.currentTarget as HTMLElement }
  }

  function pick(id: string): void {
    const at = open.value?.at ?? new DOMRect(0, 0, 0, 0)
    open.value = null
    if (id === 'split') o.split()
    else if (id === 'zoom' || id === 'unzoom') o.zoom()
    else if (id === 'close') o.close()
    else if (id === 'job') o.job?.edit(at)
    else if (id === 'job-clear') o.job?.clear()
    else if (id === 'compare') o.compare?.open()
  }

  return { open, entries, onContext, pick }
}
