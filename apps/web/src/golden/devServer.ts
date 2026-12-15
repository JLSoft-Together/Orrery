import { DevServerDetector, devUrlLabel, normalizeDevUrl, stripAnsi, urlsIn } from '../features/resources/lib/devServer'

export const scanLog = (chunks: string[]): string[][] => {
  const d = new DevServerDetector()
  return chunks.map((c) => d.feed(c))
}

export const scanForget = (chunks: string[], forget: string, again: string): { before: string[]; after: string[] } => {
  const d = new DevServerDetector()
  const before = chunks.flatMap((c) => d.feed(c))
  d.forget(forget)
  return { before, after: d.feed(again) }
}

export const ansiStrip = (s: string): string => stripAnsi(s)
export const urlsOfLine = (s: string): string[] => urlsIn(s)
export const normalizeUrl = (s: string): string | null => normalizeDevUrl(s)
export const urlLabel = (s: string): string => devUrlLabel(s)
