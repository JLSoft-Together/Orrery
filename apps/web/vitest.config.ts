import { mergeConfig } from 'vitest/config'
import base from './vite.config'

const golden = process.env.ORRERY_GOLDEN === 'write' || process.env.ORRERY_GOLDEN === 'check'

export default mergeConfig(base, {
  test: { setupFiles: golden ? ['./src/golden/setup.ts'] : [] },
})
