import QRCode from 'qrcode'
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'

export const CASES = [
  'a',
  'hello',
  'HELLO WORLD',
  '0123456789',
  '12345678901234567890123456789012345678901234567890',
  'https://orrery.app/pair?code=ABCD-1234',
  'orrery://pair?host=192.168.1.20&port=4317&k=Zm9vYmFy',
  'The quick brown fox jumps over the lazy dog',
  'https://example.com/a/b/c?d=e&f=g#h',
  'xin chào Orrery',
  '日本語のテキスト',
  'ABC-123 DEF 456',
  'mailto:owner@example.com',
  'WIFI:T:WPA;S:orrery;P:secret;;',
  'x'.repeat(120),
  'AB12'.repeat(30),
  '9'.repeat(100),
  'tel:+84901234567',
  '{"v":1,"p":"abcdef0123456789","t":1700000000}',
  'noise: ~!@#$%^&*()_+{}|:"<>?`-=[]\;\',./',
]

const hexRows = (m) => {
  const w = m.size
  const rows = []
  for (let y = 0; y < w; y++) {
    let s = ''
    for (let x = 0; x < w; x += 4) {
      let n = 0
      for (let b = 0; b < 4; b++) n = (n << 1) | (x + b < w && m.data[y * w + x + b] ? 1 : 0)
      s += n.toString(16)
    }
    rows.push(s)
  }
  return rows
}

const out = CASES.map((text) => {
  const q = QRCode.create(text, { errorCorrectionLevel: 'M' })
  return { text, width: q.modules.size, version: q.version, rows: hexRows(q.modules) }
})
writeFileSync(join(dirname(fileURLToPath(import.meta.url)), 'qr.json'), JSON.stringify(out, null, 1) + '\n')
console.log(out.map((c) => `${c.width}`).join(' '))
