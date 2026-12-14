import { parseRealPaths } from './crossTouch'
import { parseHandoffList, parsePreview, type HandoffEntry } from './handoffMove'

interface HandoffBridge {
  handoffList?: (cwd: string) => Promise<unknown>
  handoffPreview?: (cwd: string, name: string) => Promise<unknown>
  realPaths?: (paths: string[]) => Promise<unknown>
}

const bridge = (): HandoffBridge | undefined => (window as unknown as { ccmDesktop?: HandoffBridge }).ccmDesktop

export const hasHandoff = (): boolean => typeof bridge()?.handoffList === 'function'

export async function loadHandoffs(cwd: string): Promise<HandoffEntry[]> {
  try {
    return parseHandoffList(await bridge()?.handoffList?.(cwd))
  } catch {
    return []
  }
}

export async function loadHandoffPreview(cwd: string, name: string): Promise<string[] | null> {
  try {
    return parsePreview(await bridge()?.handoffPreview?.(cwd, name))
  } catch {
    return null
  }
}

export async function loadRealPaths(paths: string[]): Promise<Record<string, string>> {
  try {
    return parseRealPaths(await bridge()?.realPaths?.(paths))
  } catch {
    return {}
  }
}
