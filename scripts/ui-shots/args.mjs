export const THEME_IDS = { dark: 'orrery-dark', light: 'orrery-light' }

export const HELP = `node scripts/ui-shots.mjs [options]
  --scene a,b        chỉ các scene này (mặc định: tất cả)
  --changed          chỉ scene có covers khớp file đổi trong git (--base=<ref> để so với ref)
  --tag <tên>        thư mục docs/qa/<tag>/ (mặc định: adhoc)
  --update-baseline  ghi đè docs/qa/baseline bằng ảnh vừa chụp
  --themes dark,light
  --widths 1280,375
  --jobs <n>         trang chụp song song, 1-4 (mặc định 2)
  --url <http://...> dùng Vite đang chạy thay vì tự mở
  --keep-server      không tắt Vite khi xong`

const VALUE = new Set(['scene', 'tag', 'themes', 'widths', 'jobs', 'url', 'base'])
const FLAG = new Set(['update-baseline', 'keep-server', 'changed', 'help', 'h'])

export function parseArgs(argv) {
  const o = { scene: null, tag: 'adhoc', updateBaseline: false, themes: ['dark', 'light'], widths: [1280, 375], keepServer: false, url: null, jobs: 2, changed: false, base: null, help: false }
  for (let i = 0; i < argv.length; i++) {
    const raw = argv[i]
    if (!raw.startsWith('--')) throw new Error(`đối số lạ: ${raw}`)
    const eq = raw.indexOf('=')
    const name = raw.slice(2, eq < 0 ? undefined : eq)
    let value = eq < 0 ? undefined : raw.slice(eq + 1)
    if (FLAG.has(name)) {
      if (name === 'help' || name === 'h') o.help = true
      if (name === 'update-baseline') o.updateBaseline = true
      if (name === 'keep-server') o.keepServer = true
      if (name === 'changed') o.changed = true
      continue
    }
    if (!VALUE.has(name)) throw new Error(`cờ lạ: --${name}`)
    if (value === undefined) value = argv[++i]
    if (value === undefined || value.startsWith('--')) throw new Error(`--${name} thiếu giá trị`)
    const list = value.split(',').map((s) => s.trim()).filter(Boolean)
    if (name === 'scene') o.scene = list
    else if (name === 'tag') o.tag = value
    else if (name === 'url') o.url = value.replace(/\/+$/, '')
    else if (name === 'base') o.base = value
    else if (name === 'themes') {
      const bad = list.filter((t) => !THEME_IDS[t])
      if (bad.length || !list.length) throw new Error(`theme không hợp lệ: ${bad.join(',') || value}`)
      o.themes = [...new Set(list)]
    } else if (name === 'widths') {
      const nums = list.map(Number)
      if (!nums.length || nums.some((n) => !Number.isInteger(n) || n < 200 || n > 4000)) throw new Error(`width không hợp lệ: ${value}`)
      o.widths = [...new Set(nums)]
    } else if (name === 'jobs') {
      const n = Number(value)
      if (!Number.isInteger(n) || n < 1) throw new Error(`jobs không hợp lệ: ${value}`)
      o.jobs = Math.min(4, n)
    }
  }
  if (!/^[A-Za-z0-9._-]+$/.test(o.tag)) throw new Error(`tag không hợp lệ: ${o.tag}`)
  return o
}

const SHARED_SCENE_FILES = /apps\/web\/src\/dev\/scenes\/(helpers|entry|registry|types|accountsData)\.ts$|apps\/web\/scene\.html$/

export function selectScenes(list, { scene, changed, changedFiles }) {
  if (scene) {
    const unknown = scene.filter((id) => !list.some((s) => s.id === id))
    if (unknown.length) throw new Error(`scene không tồn tại: ${unknown.join(',')} (có: ${list.map((s) => s.id).join(',')})`)
    return list.filter((s) => scene.includes(s.id))
  }
  if (!changed) return list
  const files = changedFiles.map((f) => f.replace(/\\/g, '/'))
  if (files.some((f) => SHARED_SCENE_FILES.test(f))) return list
  return list.filter((s) => files.some((f) => f.includes(`apps/web/src/dev/scenes/${s.id}.scene.ts`) || (s.covers ?? []).some((c) => f.includes(`apps/web/src/${c}`))))
}
