export interface PaletteChordEvent {
  key: string
  ctrlKey: boolean
  metaKey: boolean
  altKey: boolean
  shiftKey?: boolean
}

export function isTermPaletteChord(e: PaletteChordEvent, mac: boolean): boolean {
  if (e.altKey || !e.shiftKey || e.key.toLowerCase() !== 'k') return false
  return mac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey
}
