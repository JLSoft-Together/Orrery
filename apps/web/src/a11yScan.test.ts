import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import { describe, expect, it } from 'vitest'

const ROOT = import.meta.dirname

function vueFiles(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const full = join(dir, name)
    if (statSync(full).isDirectory()) vueFiles(full, out)
    else if (name.endsWith('.vue')) out.push(full)
  }
  return out
}

interface Tag {
  name: string
  attrs: string
  start: number
  end: number
}

function templateRange(src: string): [number, number] {
  const open = src.search(/^<template[\s>]/m)
  if (open < 0) return [0, 0]
  const close = src.lastIndexOf('</template>')
  return [open, close < 0 ? src.length : close]
}

function openTags(src: string, from: number, to: number): Tag[] {
  const tags: Tag[] = []
  let i = from
  while (i < to) {
    const lt = src.indexOf('<', i)
    if (lt < 0 || lt >= to) break
    if (lt > 0 && !/[\s>]/.test(src[lt - 1]!)) {
      i = lt + 1
      continue
    }
    const m = /^<([A-Za-z][\w.-]*)/.exec(src.slice(lt, lt + 80))
    if (!m) {
      i = lt + 1
      continue
    }
    let j = lt + m[0].length
    let quote = ''
    while (j < to) {
      const c = src[j]
      if (quote) {
        if (c === quote) quote = ''
      } else if (c === '"' || c === "'") quote = c
      else if (c === '>') break
      j++
    }
    tags.push({ name: m[1]!, attrs: src.slice(lt + m[0].length, j), start: lt, end: j + 1 })
    i = j + 1
  }
  return tags
}

function hasAttr(attrs: string, names: string[]): boolean {
  return names.some((n) => new RegExp(`(^|\\s)(:|v-bind:)?${n}(\\s|=|$)`).test(attrs))
}

function buttonText(src: string, tag: Tag): boolean {
  if (/\/\s*$/.test(tag.attrs)) return false
  const close = src.indexOf('</button>', tag.end)
  if (close < 0) return false
  const inner = src.slice(tag.end, close)
  if (inner.includes('{{') || inner.includes('<slot')) return true
  const stripped = inner.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim()
  return stripped.length > 0
}

export function scanTitleOnlyButtons(src: string): number[] {
  const [from, to] = templateRange(src)
  const hits: number[] = []
  for (const tag of openTags(src, from, to)) {
    if (tag.name !== 'button') continue
    if (!hasAttr(tag.attrs, ['title'])) continue
    if (hasAttr(tag.attrs, ['aria-label', 'aria-labelledby']) || /(^|\s)v-bind=/.test(tag.attrs)) continue
    if (buttonText(src, tag)) continue
    hits.push(src.slice(0, tag.start).split('\n').length)
  }
  return hits
}

export function scanOutlineNone(src: string): number[] {
  const [from, to] = templateRange(src)
  const hits: number[] = []
  const tags = openTags(src, from, to)
  tags.forEach((tag, idx) => {
    if (!/(^|[\s'"`:])(focus:)?outline-none/.test(tag.attrs)) return
    if (/focus-visible|ccm-focus|ccm-bare-input/.test(tag.attrs)) return
    if (/(^|\s):?tabindex="-1"/.test(tag.attrs)) return
    const nearby = tags.slice(Math.max(0, idx - 3), idx)
    if (/^(input|textarea)$/.test(tag.name) && nearby.some((t) => /focus-within|ccm-field/.test(t.attrs))) return
    hits.push(src.slice(0, tag.start).split('\n').length)
  })
  return hits
}

function offenders(scan: (src: string) => number[]): string[] {
  const out: string[] = []
  for (const file of vueFiles(ROOT)) {
    const src = readFileSync(file, 'utf8')
    for (const line of scan(src)) out.push(`${relative(ROOT, file)}:${line}`)
  }
  return out
}

describe('a11y scan helpers', () => {
  it('flags a title-only icon button', () => {
    const src = '<template>\n<button title="x" @click="a"><Icon /></button>\n</template>'
    expect(scanTitleOnlyButtons(src)).toEqual([2])
  })
  it('accepts aria-label, visible text and bound aria-label', () => {
    const src = [
      '<template>',
      '<button title="x" aria-label="x"><Icon /></button>',
      '<button :title="t" :aria-label="t"><Icon /></button>',
      '<button title="x"><Icon /> Save</button>',
      '<button :title="t" @click="() => go()">{{ t }}</button>',
      '</template>',
    ].join('\n')
    expect(scanTitleOnlyButtons(src)).toEqual([])
  })
  it('exempts bound tabindex -1 and ignores < inside text', () => {
    const src = '<template>\n<div :tabindex="-1" class="outline-none"></div>\n<p>a<b class="outline-none"</p>\n</template>'
    expect(scanOutlineNone(src)).toEqual([])
  })
  it('flags outline-none without a focus-visible replacement', () => {
    const src = '<template>\n<input class="outline-none" />\n<input class="outline-none focus-visible:ring-2" />\n<a class="outline-none ccm-focus"></a>\n</template>'
    expect(scanOutlineNone(src)).toEqual([2])
  })
})

describe('style.css focus utilities', () => {
  const css = readFileSync(join(ROOT, 'style.css'), 'utf8')
  it('are @utility blocks, not inside @layer components', () => {
    for (const name of ['ccm-focus', 'ccm-focus-inset']) {
      const at = css.indexOf(`@utility ${name} {`)
      expect(at).toBeGreaterThan(-1)
      expect(css.includes(`.${name}:focus-visible`)).toBe(false)
    }
    const layerStart = css.indexOf('@layer components {')
    let depth = 0
    let layerEnd = layerStart
    for (let i = css.indexOf('{', layerStart); i < css.length; i++) {
      if (css[i] === '{') depth++
      else if (css[i] === '}' && --depth === 0) {
        layerEnd = i
        break
      }
    }
    for (const name of ['ccm-focus', 'ccm-focus-inset']) {
      const at = css.indexOf(`@utility ${name} {`)
      expect(at < layerStart || at > layerEnd).toBe(true)
    }
  })
})

describe('a11y rules for .vue templates', () => {
  it('every title-only button has aria-label, aria-labelledby or visible text', () => {
    expect(offenders(scanTitleOnlyButtons)).toEqual([])
  })
  it('outline-none always comes with focus-visible or ccm-focus on the same element', () => {
    expect(offenders(scanOutlineNone)).toEqual([])
  })
})
