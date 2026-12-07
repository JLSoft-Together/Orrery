import { isAgentSessionId, type PtyPreset } from '@ccm/shared'

const NAME_MAX = 40
const SUFFIX = ' (fork)'

export const FORK_PRESETS: readonly PtyPreset[] = ['claude', 'codex']

export function canFork(preset: string | undefined, sessionId: string | undefined | null): boolean {
  return !!preset && (FORK_PRESETS as readonly string[]).includes(preset) && isAgentSessionId(sessionId)
}

export function forkName(title: string | undefined | null): string | undefined {
  const base = (title ?? '')
    .replace(/[^\p{L}\p{N} ._-]+/gu, ' ')
    .replace(/\s+/g, ' ')
    .replace(/^[^\p{L}\p{N}]+/u, '')
    .trim()
    .slice(0, NAME_MAX - SUFFIX.length)
    .trim()
  return base ? `${base}${SUFFIX}` : undefined
}
