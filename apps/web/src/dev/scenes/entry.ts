import { createPinia } from 'pinia'
import { createApp, h } from 'vue'
import { fakeDesktop, setTheme } from './helpers'
import { loadScenes } from './registry'

type SceneWindow = Window & { __sceneList?: unknown; __sceneReady?: boolean; __sceneError?: string }

const w = window as SceneWindow
const params = new URLSearchParams(location.search)

async function loadStyles(): Promise<void> {
  await import('../../style.css')
  await import('../../themes.css')
  await import('../../fonts.css')
  await import('@ccm/mist-tokens/tokens.css')
  await import('../../features/next/tokens.css')
  await import('@ccm/mist-tokens/palettes.css')
}

async function boot(): Promise<void> {
  if (!import.meta.env.DEV) return
  const scenes = await loadScenes()
  const id = params.get('scene')
  if (id === '__list' || !id) {
    w.__sceneList = scenes.map((s) => ({ id: s.id, title: s.title, covers: s.covers ?? [] }))
    w.__sceneReady = true
    return
  }
  const scene = scenes.find((s) => s.id === id)
  if (!scene) throw new Error(`unknown scene ${id}`)
  fakeDesktop(scene.desktop)
  await loadStyles()
  setTheme(params.get('theme') ?? 'orrery-dark')
  const { i18n } = await import('../../i18n')
  const pinia = createPinia()
  const Body = await scene.setup({ pinia })
  const holder = document.getElementById('app')!
  createApp({ render: () => h('div', { class: 'min-h-screen overflow-x-hidden bg-canvas text-ink', 'data-scene-root': scene.id }, [h(Body)]) })
    .use(pinia)
    .use(i18n)
    .mount(holder)
  await new Promise((r) => setTimeout(r, 120))
  await scene.play?.(holder)
  await new Promise((r) => setTimeout(r, 120))
  w.__sceneReady = true
}

boot().catch((e: unknown) => {
  w.__sceneError = String((e as { message?: unknown })?.message ?? e)
  w.__sceneReady = true
})
