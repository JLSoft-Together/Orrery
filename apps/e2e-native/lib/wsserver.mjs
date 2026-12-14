import { createHash } from 'node:crypto'
import { createServer } from 'node:http'

const GUID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11'

export function encodeFrame(text) {
  const payload = Buffer.from(text, 'utf8')
  const n = payload.length
  let head
  if (n < 126) head = Buffer.from([0x81, n])
  else if (n < 65536) head = Buffer.from([0x81, 126, n >> 8, n & 255])
  else {
    head = Buffer.alloc(10)
    head[0] = 0x81
    head[1] = 127
    head.writeBigUInt64BE(BigInt(n), 2)
  }
  return Buffer.concat([head, payload])
}

export function decodeFrames(buf) {
  const frames = []
  let off = 0
  while (buf.length - off >= 2) {
    const op = buf[off] & 0x0f
    const masked = (buf[off + 1] & 0x80) !== 0
    let len = buf[off + 1] & 0x7f
    let p = off + 2
    if (len === 126) {
      if (buf.length - p < 2) break
      len = buf.readUInt16BE(p)
      p += 2
    } else if (len === 127) {
      if (buf.length - p < 8) break
      len = Number(buf.readBigUInt64BE(p))
      p += 8
    }
    const need = (masked ? 4 : 0) + len
    if (buf.length - p < need) break
    let data = buf.subarray(p + (masked ? 4 : 0), p + need)
    if (masked) {
      const key = buf.subarray(p, p + 4)
      data = Buffer.from(data.map((b, i) => b ^ key[i % 4]))
    }
    frames.push({ op, data })
    off = p + need
  }
  return { frames, rest: buf.subarray(off) }
}

export function startWsServer({ accept, onConnection }) {
  const server = createServer((req, res) => {
    res.writeHead(426).end()
  })
  server.on('upgrade', (req, socket) => {
    const verdict = accept(req)
    if (verdict !== true) {
      const status = verdict || 403
      socket.end(`HTTP/1.1 ${status} Rejected\r\nConnection: close\r\n\r\n`)
      return
    }
    const key = req.headers['sec-websocket-key']
    const protos = String(req.headers['sec-websocket-protocol'] || '').split(',').map((s) => s.trim()).filter(Boolean)
    const accepted = createHash('sha1').update(key + GUID).digest('base64')
    const lines = ['HTTP/1.1 101 Switching Protocols', 'Upgrade: websocket', 'Connection: Upgrade', `Sec-WebSocket-Accept: ${accepted}`]
    if (protos[0]) lines.push(`Sec-WebSocket-Protocol: ${protos[0]}`)
    socket.write(`${lines.join('\r\n')}\r\n\r\n`)
    let rest = Buffer.alloc(0)
    const conn = {
      send: (obj) => socket.writable && socket.write(encodeFrame(JSON.stringify(obj))),
      close: () => socket.end(Buffer.from([0x88, 0x00])),
      onMessage: null,
      onClose: null,
    }
    socket.on('data', (chunk) => {
      const r = decodeFrames(Buffer.concat([rest, chunk]))
      rest = r.rest
      for (const f of r.frames) {
        if (f.op === 8) {
          socket.end(Buffer.from([0x88, 0x00]))
        } else if (f.op === 1) {
          conn.onMessage?.(f.data.toString('utf8'))
        }
      }
    })
    socket.on('close', () => conn.onClose?.())
    socket.on('error', () => {})
    onConnection(conn)
  })
  return new Promise((resolve) => {
    server.listen(0, '127.0.0.1', () => {
      resolve({
        port: server.address().port,
        close: () =>
          new Promise((r) => {
            server.closeAllConnections?.()
            server.close(() => r())
          }),
      })
    })
  })
}
