import { reactive, type ComputedRef, type Ref } from 'vue'
import type { PtyPreset, TerminalSession } from '@ccm/shared'
import type { MenuEntry } from '../../../../core/lib/menu'
import type { useFileHoverPreview } from '../useFileHoverPreview'
import type { TermHead } from './useTermHead'

export interface TermHeadExtras {
  preset: ComputedRef<PtyPreset>
  cwd: ComputedRef<string | undefined>
  isShell: ComputedRef<boolean>
  fileHover: ReturnType<typeof useFileHoverPreview>
  devChipUrl: ComputedRef<string | undefined>
  moreEntries: ComputedRef<MenuEntry[]>
  canAttach: ComputedRef<boolean>
  attachLabel: ComputedRef<string>
  attachOpen: ComputedRef<boolean>
  attachCount: ComputedRef<number>
  canChat: ComputedRef<boolean>
  chatOn: Ref<boolean>
  chatLabel: ComputedRef<string>
  limitHit: ComputedRef<TerminalSession['limitHit']>
  canFillQueue: ComputedRef<boolean>
}

export function termHeadVm(head: TermHead, extras: TermHeadExtras) {
  return reactive({ ...head, ...extras })
}

export type TermHeadVm = ReturnType<typeof termHeadVm>
