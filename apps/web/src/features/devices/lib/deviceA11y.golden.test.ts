import type { DevUiNode } from '@ccm/shared'
import { describe, expect, it } from 'vitest'
import { a11yCheck, a11yCounts, a11yPrompt, contrastRatio, estimateContrast, isBlack, nodeRef, type Pixels } from './deviceA11y'

const node = (over: Partial<DevUiNode>): DevUiNode => ({
  parent: 0,
  depth: 1,
  cls: 'android.widget.TextView',
  resId: '',
  text: '',
  desc: '',
  pkg: 'com.app',
  bounds: [0, 0, 20, 8],
  clickable: false,
  ...over,
})

const root = node({ parent: -1, depth: 0, cls: 'android.widget.FrameLayout', bounds: [0, 0, 40, 16] })

function canvas(width: number, height: number, bg: [number, number, number]): Pixels & { data: number[]; fill: (b: number[], c: [number, number, number]) => void } {
  const data: number[] = []
  for (let i = 0; i < width * height; i++) data.push(bg[0], bg[1], bg[2], 255)
  const fill = (b: number[], c: [number, number, number]): void => {
    for (let y = b[1]!; y < b[3]!; y++)
      for (let x = b[0]!; x < b[2]!; x++) {
        const o = (y * width + x) * 4
        data[o] = c[0]
        data[o + 1] = c[1]
        data[o + 2] = c[2]
      }
  }
  return { width, height, data, fill }
}

const textBars = (px: ReturnType<typeof canvas>, y0: number, y1: number, color: [number, number, number]): void => {
  for (let x = 2; x < 18; x += 4) px.fill([x, y0, x + 2, y1], color)
}

describe('a11y golden contrast', () => {
  it('computes WCAG ratios', () => {
    expect(contrastRatio([0, 0, 0], [255, 255, 255])).toBeCloseTo(21, 5)
    expect(contrastRatio([119, 119, 119], [255, 255, 255])).toBeCloseTo(4.48, 2)
    expect(contrastRatio([10, 20, 30], [10, 20, 30])).toBe(1)
  })

  it('estimates text on a background and rejects flat or tiny boxes', () => {
    const px = canvas(40, 16, [255, 255, 255])
    textBars(px, 2, 6, [170, 170, 170])
    px.fill([3, 2, 4, 6], [220, 220, 220])
    const est = estimateContrast(px, [0, 0, 20, 8])!
    expect(est.ratio).toBeCloseTo(contrastRatio([170, 170, 170], [255, 255, 255]), 1)
    expect(estimateContrast(canvas(20, 10, [30, 30, 30]), [0, 0, 20, 10])).toBeNull()
    expect(estimateContrast(px, [0, 0, 2, 2])).toBeNull()
  })

  it('detects black, light and empty screenshots', () => {
    expect(isBlack(canvas(8, 8, [0, 0, 0]))).toBe(true)
    expect(isBlack(canvas(8, 8, [250, 250, 250]))).toBe(false)
    expect(isBlack({ width: 0, height: 0, data: [] })).toBe(true)
  })
})

describe('a11y golden check', () => {
  const screen = { width: 40, height: 16 }

  it('flags low contrast text and duplicate descriptions with pixels', () => {
    const px = canvas(40, 16, [255, 255, 255])
    textBars(px, 1, 5, [200, 200, 200])
    textBars(px, 9, 13, [20, 20, 20])
    const nodes = [
      root,
      node({ text: 'Faint', bounds: [0, 0, 20, 8] }),
      node({ text: 'Strong', bounds: [0, 8, 20, 16] }),
      node({ cls: 'android.widget.ImageButton', clickable: true, desc: 'Delete', bounds: [20, 0, 30, 8] }),
      node({ cls: 'android.widget.ImageButton', clickable: true, desc: 'delete', bounds: [30, 0, 40, 8] }),
    ]
    const r = a11yCheck(nodes, { density: null, screen, pixels: px })
    expect(r.findings.map((f) => [f.kind, f.node])).toEqual([
      ['low-contrast', 1],
      ['dup-label', 4],
    ])
    expect(r.findings[0]).toMatchObject({ fg: '#c8c8c8', bg: '#ffffff' })
    expect(r.findings[1]).toMatchObject({ label: 'delete' })
    expect(r.contrast).toBe('done')
  })

  it('scales node bounds to a smaller screenshot and skips black ones', () => {
    const small = canvas(20, 8, [255, 255, 255])
    for (let x = 1; x < 9; x += 2) small.fill([x, 1, x + 1, 3], [190, 190, 190])
    const nodes = [root, node({ text: 'Scaled', bounds: [0, 0, 40, 8] })]
    const r = a11yCheck(nodes, { density: null, screen, pixels: small })
    expect(r.contrast).toBe('done')
    expect(r.findings.map((f) => f.kind)).toEqual(['low-contrast'])
    const black = a11yCheck(nodes, { density: null, screen, pixels: canvas(20, 8, [0, 0, 0]) })
    expect(black.contrast).toBe('black')
    expect(black.findings).toEqual([])
  })

  it('checks touch targets and labels without pixels', () => {
    const nodes = [
      root,
      node({ cls: 'android.widget.ImageButton', clickable: true, resId: 'com.app:id/share', bounds: [0, 0, 84, 84] }),
      node({ cls: 'android.widget.Button', clickable: true, text: 'OK', bounds: [0, 0, 200, 126] }),
      node({ cls: 'android.widget.ImageView', focusable: true, bounds: [0, 0, 30, 30] }),
      node({ cls: 'androidx.recyclerview.widget.RecyclerView', focusable: true, bounds: [0, 0, 40, 16] }),
      node({ cls: 'android.widget.ImageView', clickable: true, pkg: 'com.android.systemui', bounds: [0, 0, 20, 20] }),
    ]
    const wide = { width: 400, height: 800 }
    const r = a11yCheck(nodes, { density: 420, screen: wide, pixels: null })
    expect(r.findings.map((f) => [f.kind, f.node])).toEqual([
      ['no-label', 1],
      ['small-target', 1],
      ['no-label', 3],
      ['small-target', 3],
    ])
    expect(r.findings[1]).toMatchObject({ wDp: 32, hDp: 32 })
    expect(r.density).toBe(420)
    expect(a11yCheck(nodes, { density: 0, screen: wide, pixels: null }).density).toBeNull()
  })

  it('lets a labelled child label its parent control', () => {
    const nodes = [
      root,
      node({ cls: 'android.widget.LinearLayout', clickable: true, bounds: [0, 0, 40, 8] }),
      node({ parent: 1, depth: 2, text: 'Settings', bounds: [1, 1, 30, 7] }),
    ]
    expect(a11yCheck(nodes, { density: null, screen, pixels: null }).findings).toEqual([])
  })

  it('caps findings at 200 and reports truncation', () => {
    const many = [root, ...Array.from({ length: 205 }, () => node({ cls: 'android.widget.ImageButton', clickable: true, bounds: [0, 0, 10, 10] }))]
    const r = a11yCheck(many, { density: null, screen, pixels: null })
    expect(r.findings).toHaveLength(200)
    expect(r.truncated).toBe(true)
  })
})

describe('a11y golden prompt', () => {
  const nodes = [
    root,
    node({ cls: 'android.widget.ImageButton', clickable: true, resId: 'com.app:id/share', bounds: [0, 0, 84, 84] }),
    node({ cls: 'android.widget.ImageButton', clickable: true, resId: 'android:id/home', bounds: [0, 0, 84, 84] }),
    node({ cls: 'android.widget.TextView', text: 'Hello sk-abcdefghijklmnop', bounds: [0, 0, 10, 10] }),
    node({ cls: 'android.widget.ImageView', bounds: [1, 2, 3, 4] }),
    node({ cls: '', bounds: [5, 6, 7, 8] }),
  ]

  it('names nodes by id, text or class and bounds', () => {
    expect(nodeRef(nodes[1]!)).toBe('@id/share')
    expect(nodeRef(nodes[2]!)).toBe('@id/android:home')
    expect(nodeRef(nodes[3]!)).toBe('"Hello [redacted]"')
    expect(nodeRef(nodes[4]!)).toBe('ImageView [1,2][3,4]')
    expect(nodeRef(nodes[5]!)).toBe('view [5,6][7,8]')
    expect(nodeRef(node({ desc: 'Close' }))).toBe('"Close"')
  })

  it('builds a prompt with file hits and counts', () => {
    const r = a11yCheck(nodes.slice(0, 3), { density: 420, screen: { width: 400, height: 800 }, pixels: null })
    expect(a11yCounts(r.findings)).toMatchObject({ 'no-label': 2, 'small-target': 2 })
    const text = a11yPrompt(nodes, r.findings, 'Pixel 7', new Map([[1, ['app/src/main/res/layout/main.xml:12', 'app/Main.kt:3']]]))
    expect(text.split('\n')).toHaveLength(5)
    expect(text.split('\n')[1]).toBe('- @id/share (ImageButton), no text or contentDescription for screen readers, @app/src/main/res/layout/main.xml:12, @app/Main.kt:3')
  })

  it('describes every problem kind and skips unknown nodes', () => {
    const findings = [
      { kind: 'low-contrast' as const, node: 3, ratio: 2.5, fg: '#aaaaaa', bg: '#ffffff' },
      { kind: 'dup-label' as const, node: 1, label: 'Back' },
      { kind: 'no-label' as const, node: 99 },
    ]
    const text = a11yPrompt(nodes, findings, 'P', new Map())
    expect(text.split('\n')).toEqual([
      'Fix these accessibility problems found on P (Orrery check of the view tree and screenshot):',
      '- "Hello [redacted]" (TextView), text contrast about 2.5:1 (#aaaaaa on #ffffff, estimated from the screenshot), needs 4.5:1 (3:1 for large text)',
      '- @id/share (ImageButton), same contentDescription as a sibling: "Back"',
    ])
  })

  it('caps the prompt length', () => {
    const f = { kind: 'no-label' as const, node: 1 }
    const long = a11yPrompt(nodes, Array.from({ length: 200 }, () => f), 'P', new Map())
    expect(long.length).toBeLessThanOrEqual(6000)
    expect(long).toMatch(/… \d+ more$/)
  })
})
