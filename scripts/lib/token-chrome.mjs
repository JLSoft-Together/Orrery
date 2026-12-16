import { evalColorMix, toHex } from './css-color.mjs'

export const CHROME_PCT = {
  hairline: { light: 12, dark: 12 },
  raised: { light: 8, dark: 36 },
  floating: { light: 18, dark: 60 },
  hover: { light: 6, dark: 6 },
  selected: { light: 14, dark: 14 },
  accent: { light: 22, dark: 22 },
}

export const FRAME_CHROME = {
  elevation: {
    hairline_w: 1,
    raised_dy: 1,
    raised_blur: 2,
    raised_spread: 0,
    floating_dy: 12,
    floating_blur: 32,
    floating_spread: -8,
  },
  pane: {
    border_w: 1,
    seam_w: 1,
    card_radius_next: 12,
    tab_pad_x: 10,
    tab_gap: 2,
  },
}

const mix = (base, pct) => toHex(evalColorMix(`in srgb, ${base} ${pct}%, transparent`))

export function buildChrome(scheme, name) {
  const p = (k) => CHROME_PCT[k][name]
  return {
    elevation: {
      hairline: mix(scheme.ink, p('hairline')),
      raised: mix('#000000', p('raised')),
      floating: mix('#000000', p('floating')),
    },
    tint: {
      hover: mix(scheme.ink, p('hover')),
      selected: mix(scheme.accent, p('selected')),
      accent: mix(scheme.accent, p('accent')),
    },
  }
}
