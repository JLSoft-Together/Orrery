import * as shared from '@ccm/shared'
import * as palette from '../features/palette/lib/paletteSearch'

export const maskSecrets = (text: string, home: string, platform: string) => shared.maskSecrets(text, home, platform)
export const maskLog = (text: string, home: string, platform: string) => shared.createLogMasker(home, platform)(text)
export const fold = (s: string) => palette.fold(s)
