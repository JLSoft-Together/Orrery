import type { RunSession } from '@ccm/shared'
import { hasPushPhone, offerApkToPhone, useRemoteStore, type OfferApkResult } from '@features/remote'
import { i18n } from '../../../i18n'
import { useToastsStore } from '../../../core/stores/toasts'
import { hasBuildCheck, runBuildCheck } from './buildCheck'
import { inRoot } from './runUi'
import { apkPathOf, autoApk, shouldAutoOffer } from './runApk'

const offered = new Set<string>()

export function offerToastKey(res: OfferApkResult): string {
  if (res.ok) return res.sent > 0 ? 'runApk.sent' : 'runApk.none'
  return `runApk.${res.error === 'invalid' ? 'unavailable' : res.error}`
}

export async function offerSession(sessionId: string): Promise<OfferApkResult> {
  const res = await offerApkToPhone(sessionId)
  const sent = res.ok ? res.sent : 0
  useToastsStore().push({ id: 'run-apk-offer', kind: res.ok && sent > 0 ? 'info' : 'warning', text: i18n.global.t(offerToastKey(res), { n: sent }, sent), timeoutMs: 4000 })
  return res
}

export const forgetOffered = (sessionId: string): void => void offered.delete(sessionId)

async function offerChecked(next: RunSession): Promise<void> {
  const path = apkPathOf(next)
  if (hasBuildCheck && path) {
    const root = Object.values(autoApk.value).find((r) => inRoot(next.cwd, r)) ?? next.cwd
    const check = await runBuildCheck(root, path)
    if (check.ok && check.blocked) {
      useToastsStore().push({ id: 'run-apk-offer', kind: 'warning', text: i18n.global.t('buildCheck.blocked'), timeoutMs: 6000 })
      return
    }
  }
  await offerSession(next.id)
}

export function maybeAutoOffer(prev: RunSession | undefined, next: RunSession): void {
  if (!prev) return
  if (!shouldAutoOffer(prev, next, Object.values(autoApk.value), offered)) return
  offered.add(next.id)
  if (!hasPushPhone(useRemoteStore().devices)) return
  void offerChecked(next)
}
