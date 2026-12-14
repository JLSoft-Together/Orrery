import { execFileSync } from 'node:child_process'

export const EXCLUSIVE_IDLE_SEC = 60

const WIN_PS = `Add-Type 'using System;using System.Runtime.InteropServices;public static class I{[StructLayout(LayoutKind.Sequential)]struct L{public uint s;public uint t;}[DllImport("user32.dll")]static extern bool GetLastInputInfo(ref L l);public static uint Ms(){L l=new L();l.s=8;GetLastInputInfo(ref l);return (uint)Environment.TickCount-l.t;}}';[I]::Ms()`

export function parseMacIdle(out) {
  const m = /"HIDIdleTime"\s*=\s*(\d+)/.exec(out)
  return m ? Number(m[1]) / 1e9 : null
}

export function userIdleSeconds(osPlatform = process.platform, exec = execFileSync) {
  try {
    if (osPlatform === 'darwin') return parseMacIdle(String(exec('ioreg', ['-c', 'IOHIDSystem'], { encoding: 'utf8', maxBuffer: 1 << 22 })))
    if (osPlatform === 'win32') {
      const ms = Number.parseInt(String(exec('powershell', ['-NoProfile', '-Command', WIN_PS], { encoding: 'utf8' })).trim(), 10)
      return Number.isFinite(ms) ? ms / 1000 : null
    }
  } catch {}
  return null
}

export function createIdleGuard({ probe = userIdleSeconds, minSec = EXCLUSIVE_IDLE_SEC } = {}) {
  return {
    ok() {
      const s = probe()
      return s !== null && s >= minSec
    },
    describe() {
      const s = probe()
      return s === null ? 'idle time unknown' : `user idle ${Math.round(s)}s, need ${minSec}s`
    },
  }
}
