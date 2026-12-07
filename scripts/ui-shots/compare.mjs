import { createHash } from 'node:crypto'
import { createRequire } from 'node:module'

const require = createRequire(import.meta.url)
let PNG = null
try {
  PNG = require('pngjs').PNG
} catch {
  PNG = null
}

export const hasPixelDiff = () => PNG !== null
export const sha256 = (buf) => createHash('sha256').update(buf).digest('hex')

export function compareImages(cur, base, tolerance = 4) {
  if (!base) return { status: 'new' }
  if (sha256(cur) === sha256(base)) return { status: 'same' }
  if (!PNG) return { status: 'changed', diffPixels: null, diff: null }
  const a = PNG.sync.read(cur)
  const b = PNG.sync.read(base)
  if (a.width !== b.width || a.height !== b.height) return { status: 'changed', diffPixels: -1, diff: null }
  const out = new PNG({ width: a.width, height: a.height })
  let diffPixels = 0
  for (let i = 0; i < a.data.length; i += 4) {
    const d = Math.max(Math.abs(a.data[i] - b.data[i]), Math.abs(a.data[i + 1] - b.data[i + 1]), Math.abs(a.data[i + 2] - b.data[i + 2]), Math.abs(a.data[i + 3] - b.data[i + 3]))
    if (d > tolerance) {
      diffPixels++
      out.data[i] = 255
      out.data[i + 1] = 0
      out.data[i + 2] = 60
    } else {
      const g = Math.round((a.data[i] + a.data[i + 1] + a.data[i + 2]) / 12 + 170)
      out.data[i] = g
      out.data[i + 1] = g
      out.data[i + 2] = g
    }
    out.data[i + 3] = 255
  }
  if (diffPixels === 0) return { status: 'same' }
  return { status: 'changed', diffPixels, diff: PNG.sync.write(out) }
}
