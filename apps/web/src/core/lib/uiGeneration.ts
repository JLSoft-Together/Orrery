import { isNextPaletteId, NEXT_PALETTE_DEFAULT, nextSchemeFor, type NextPaletteId } from '@ccm/mist-tokens'

export type NextMotion = 'full' | 'reduced' | 'off'
export type NextGlass = 'reduced'
export type RailGroup = 'project' | 'status' | 'job'

export const NEXT_KEYS = {
  theme: 'ccm.nextTheme',
  railGroup: 'ccm.next.railGroup',
  explorerPinned: 'ccm.next.explorerPinned',
  explorerWidth: 'ccm.next.explorerWidth',
  clearTerm: 'ccm.next.clearTerm',
  motion: 'ccm.next.motion',
  custom: 'ccm.next.custom',
  random: 'ccm.next.randomPalette',
} as const

export const isNextMotion = (v: unknown): v is NextMotion => v === 'full' || v === 'reduced' || v === 'off'
export const isRailGroup = (v: unknown): v is RailGroup => v === 'project' || v === 'status' || v === 'job'

export const parseNextTheme = (v: string | null): NextPaletteId => (isNextPaletteId(v) ? v : NEXT_PALETTE_DEFAULT)

export function effectiveMotion(stored: string | null, prefersReduced: boolean): NextMotion {
  return isNextMotion(stored) ? stored : prefersReduced ? 'reduced' : 'full'
}

export interface NextStart {
  theme: NextPaletteId
  dark: boolean
  glass: NextGlass
  motion: NextMotion
}

export function startNext(theme: string | null, systemDark: boolean, motion: string | null, reducedMotion: boolean): NextStart {
  const id = parseNextTheme(theme)
  const dark = nextSchemeFor(id, systemDark ? 'dark' : 'light') === 'dark'
  return { theme: id, dark, glass: 'reduced', motion: effectiveMotion(motion, reducedMotion) }
}
