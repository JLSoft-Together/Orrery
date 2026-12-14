import { nextTick, watch, type Ref } from 'vue'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import { WebglAddon } from '@xterm/addon-webgl'
import { fontEntry, termFontStack } from '../../../../core/lib/fonts'
import { useSettingsStore } from '../../../../core/stores/settings'
import { NEXT_CODE_FONT, useUiGenStore } from '../../../next/stores/uiGen'
import { HiddenOutput } from '../../lib/termBuffer'
import { webglPool } from '../../lib/webglLru'
import { viewportFits } from '../../lib/splitLayout'
import type { TermHandles, TermPaneProps } from './types'

const ANSI = ['black', 'red', 'green', 'yellow', 'blue', 'magenta', 'cyan', 'white'] as const

function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

export function useTermView(props: TermPaneProps, h: TermHandles, host: Ref<HTMLElement | null>) {
  const settings = useSettingsStore()
  const uiGen = useUiGenStore()
  const codeFontId = (): string => (uiGen.isNext && settings.codeFont === 'system' ? NEXT_CODE_FONT : settings.codeFont)
  let fit: FitAddon | null = null
  let webgl: WebglAddon | null = null
  let resizeObserver: ResizeObserver | null = null
  let refitTimer: ReturnType<typeof setTimeout> | null = null
  const output = new HiddenOutput({ write: (bytes, done) => (h.term ? h.term.write(bytes, done) : done?.()) })
  let backlog: (() => void) | null = null

  function showBacklog(): Promise<void> {
    backlog?.()
    return new Promise((resolve) => {
      const done = (): void => {
        if (backlog === done) backlog = null
        resolve()
      }
      backlog = done
      output.setVisible(true, done)
    })
  }

  function skyWell(): boolean {
    const sky = cssVar('--ccm-sky-pane')
    if (uiGen.isNext && uiGen.clearTerm) return true
    return sky !== '' && sky !== 'none'
  }

  function theme(): Terminal['options']['theme'] {
    const ansi: Record<string, string> = {}
    ANSI.forEach((name, i) => {
      ansi[name] = cssVar(`--ccm-ansi-${i}`)
      ansi[`bright${name.charAt(0).toUpperCase()}${name.slice(1)}`] = cssVar(`--ccm-ansi-${i + 8}`)
    })
    const well = cssVar('--ccm-well')
    return {
      ...ansi,
      background: skyWell() && /^#[0-9a-f]{6}$/i.test(well) ? `${well}00` : well,
      foreground: cssVar('--ccm-well-ink'),
      cursor: cssVar('--ccm-accent'),
      cursorAccent: cssVar('--ccm-well'),
      selectionBackground: cssVar('--ccm-well-selection'),
      selectionInactiveBackground: cssVar('--ccm-well-selection'),
    }
  }

  // WebGL contexts are scarce (browsers cap ~16) and heavy; only the pane on screen holds one.
  function setRenderer(on: boolean): void {
    if (!h.term) return
    if (on && !webgl) {
      try {
        webgl = new WebglAddon()
        webgl.onContextLoss(dropRenderer)
        h.term.loadAddon(webgl)
      } catch {
        webgl = null
      }
    }
    if (on && webgl) webglPool.show(props.pane.key, dropRenderer)
    else if (!on && webgl) webglPool.hide(props.pane.key)
  }

  function dropRenderer(): void {
    webglPool.drop(props.pane.key)
    webgl?.dispose()
    webgl = null
  }

  // xterm measures the cell when the option changes: the face has to be loaded first or it measures the fallback.
  async function applyCodeFont(): Promise<void> {
    const id = codeFontId()
    const size = settings.codeFontSize
    const entry = fontEntry('code', id)
    if (entry.family) await document.fonts.load(`${size}px '${entry.family}'`).catch(() => undefined)
    if (!h.term || id !== codeFontId() || size !== settings.codeFontSize) return
    const family = termFontStack(entry)
    if (h.term.options.fontFamily === family && h.term.options.fontSize === size) return
    h.term.options.fontFamily = family
    h.term.options.fontSize = size
    h.term.clearTextureAtlas()
    refit()
  }

  function refit(): void {
    if (backlog || !props.visible || !fit || !host.value?.offsetWidth || !viewportFits(window.innerWidth, window.innerHeight)) return
    try {
      const dims = fit.proposeDimensions()
      if (h.term && h.conn && dims && dims.cols < h.term.cols && h.term.buffer.active.type === 'normal') {
        h.conn.resize(dims.cols, dims.rows)
        if (refitTimer) clearTimeout(refitTimer)
        refitTimer = setTimeout(() => {
          refitTimer = null
          if (!viewportFits(window.innerWidth, window.innerHeight)) return
          try {
            fit?.fit()
          } catch {
            // pane closed meanwhile
          }
        }, 100)
        return
      }
      fit.fit()
    } catch {
      // container not laid out yet
    }
  }

  let repaintFrame = 0

  function repaint(): void {
    if (repaintFrame) return
    repaintFrame = requestAnimationFrame(() => {
      repaintFrame = 0
      const t = h.term
      if (!t || !props.visible || document.hidden || !host.value?.offsetWidth) return
      if (webgl) t.clearTextureAtlas()
      t.refresh(0, t.rows - 1)
    })
  }

  function onPageShown(): void {
    if (!document.hidden) repaint()
  }

  function loadFit(term: Terminal): void {
    fit = new FitAddon()
    term.loadAddon(fit)
  }

  function observe(el: HTMLElement): void {
    resizeObserver = new ResizeObserver(() => {
      if (refitTimer) clearTimeout(refitTimer)
      refitTimer = setTimeout(() => {
        refitTimer = null
        refit()
      }, 150)
    })
    resizeObserver.observe(el)
    document.addEventListener('visibilitychange', onPageShown)
    window.addEventListener('focus', onPageShown)
  }

  function stopObserving(): void {
    resizeObserver?.disconnect()
    if (refitTimer) clearTimeout(refitTimer)
    document.removeEventListener('visibilitychange', onPageShown)
    window.removeEventListener('focus', onPageShown)
    if (repaintFrame) cancelAnimationFrame(repaintFrame)
    repaintFrame = 0
  }

  function releaseOutput(): void {
    output.dispose()
    backlog?.()
  }

  watch(
    () => [settings.theme, settings.stars, settings.starsPanels, uiGen.isNext, uiGen.clearTerm, uiGen.nextTheme, uiGen.dark, uiGen.customScheme, uiGen.inlineVars] as const,
    async () => {
      await nextTick()
      if (!h.term) return
      h.term.options.allowTransparency = skyWell()
      h.term.options.theme = theme()
    },
  )

  watch(() => [settings.codeFont, settings.codeFontSize, uiGen.isNext] as const, () => void applyCodeFont())

  return { output, showBacklog, skyWell, theme, setRenderer, dropRenderer, applyCodeFont, refit, repaint, loadFit, observe, stopObserving, releaseOutput }
}
