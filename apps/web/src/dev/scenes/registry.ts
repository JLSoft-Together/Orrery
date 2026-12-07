import type { SceneDef } from './types'

const modules = import.meta.glob<{ default: SceneDef }>('./*.scene.ts')

export async function loadScenes(): Promise<SceneDef[]> {
  const all = await Promise.all(Object.values(modules).map((load) => load().then((m) => m.default)))
  return all.sort((a, b) => a.id.localeCompare(b.id))
}
