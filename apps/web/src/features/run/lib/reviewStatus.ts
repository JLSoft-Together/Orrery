import { reactive } from 'vue'
import type { ReviewItem, ReviewListResult, ReviewStatus } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'

interface ReviewBridge {
  releaseReviewList?: (req: { root: string }) => Promise<ReviewListResult>
  releaseReviewSet?: (req: { root: string; app: string; version: string; status: ReviewStatus | null }) => Promise<ReviewListResult>
}

const bridge = desktop as unknown as ReviewBridge | undefined
const UNAVAILABLE: ReviewListResult = { ok: false, error: 'unavailable' }
const DAY_MS = 86_400_000

export const REMIND_DAYS = 3

export const hasReview = typeof bridge?.releaseReviewList === 'function'

export const listReviews = (root: string): Promise<ReviewListResult> => bridge?.releaseReviewList?.({ root }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

export const setReview = (root: string, app: string, version: string, status: ReviewStatus | null): Promise<ReviewListResult> =>
  bridge?.releaseReviewSet?.({ root, app, version, status }).catch(() => UNAVAILABLE) ?? Promise.resolve(UNAVAILABLE)

export const reviewCache = reactive<Record<string, ReviewItem[]>>({})
const loading = new Map<string, Promise<void>>()

export function ensureReviews(root: string, force = false): Promise<void> {
  if (!force && reviewCache[root]) return Promise.resolve()
  const running = loading.get(root)
  if (running) return running
  const p = listReviews(root)
    .then((r) => {
      if (r.ok) reviewCache[root] = r.items
    })
    .finally(() => loading.delete(root))
  loading.set(root, p)
  return p
}

export async function updateReview(root: string, app: string, version: string, status: ReviewStatus | null): Promise<boolean> {
  const r = await setReview(root, app, version, status)
  if (r.ok) reviewCache[root] = r.items
  return r.ok
}

export const daysSince =(since: number, now: number): number => Math.max(0, Math.floor((now - since) / DAY_MS))

export const reviewOf = (items: readonly ReviewItem[], app: string, version: string): ReviewItem | null => items.find((i) => i.app === app && i.version === version) ?? null

export const isOverdue = (item: ReviewItem | null, now: number, days = REMIND_DAYS): boolean => !!item && (item.status === 'uploaded' || item.status === 'inReview') && daysSince(item.since, now) >= days

export function tagName(version: string): string {
  const name = version.replace(/\s*\(.*\)\s*$/, '').trim()
  return name ? `v${name.replace(/^v/i, '')}` : ''
}

export const reviewTone = (s: ReviewStatus): string => (s === 'approved' ? 'text-st-done' : s === 'rejected' ? 'text-st-error' : s === 'inReview' ? 'text-warning' : 'text-ink-muted')
