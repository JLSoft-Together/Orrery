import { FRAME_CHROME } from './token-chrome.mjs'
import { ALIASES, FRAME_SPEC, KEYS, kindOf } from './token-keys.mjs'

const COLOR = '^#[0-9a-f]{6}([0-9a-f]{2})?$'

const num = { type: 'number' }
const numMap = (keys) => ({ type: 'object', required: keys, additionalProperties: false, properties: Object.fromEntries(keys.map((k) => [k, num])) })

export function buildSchema() {
  const props = {}
  for (const key of KEYS) props[key] = kindOf(key) === 'color' ? { type: 'string', pattern: COLOR } : { type: 'string', minLength: 1 }
  const typeStep = { type: 'object', required: ['size', 'line'], additionalProperties: false, properties: { size: num, line: num } }
  const typeKeys = ['2xs', 'xs', 'sm', 'base', 'lg', 'xl']
  const bezier = { type: 'array', minItems: 4, maxItems: 4, items: num }
  const sceneName = { type: 'string', enum: ['light', 'dark'] }
  return {
    $schema: 'http://json-schema.org/draft-07/schema#',
    $id: 'orrery/mist-tokens/themes.schema.json',
    title: 'Orrery theme tokens',
    type: 'object',
    required: ['schema', 'frame', 'themes', 'aliases'],
    additionalProperties: false,
    properties: {
      schema: { const: 1 },
      frame: {
        type: 'object',
        required: ['radius', 'space', 'type', 'motion', 'ease', 'z', 'size', 'elevation', 'pane'],
        additionalProperties: false,
        properties: {
          radius: numMap(['window', 'card', 'control', 'inner', 'pill']),
          space: numMap(['gap_shell', 'pane_ring_w']),
          type: { type: 'object', required: typeKeys, additionalProperties: false, properties: Object.fromEntries(typeKeys.map((k) => [k, typeStep])) },
          motion: numMap(['instant', 'press', 'fast', 'base', 'slow', 'signal', 'stagger']),
          ease: { type: 'object', required: ['standard', 'enter', 'exit'], additionalProperties: false, properties: { standard: bezier, enter: bezier, exit: bezier } },
          z: numMap(Object.keys(FRAME_SPEC.z)),
          size: numMap(Object.keys(FRAME_SPEC.size)),
          elevation: numMap(Object.keys(FRAME_CHROME.elevation)),
          pane: numMap(Object.keys(FRAME_CHROME.pane)),
        },
      },
      themes: { type: 'object', minProperties: 22, maxProperties: 22, additionalProperties: { $ref: '#/definitions/theme' } },
      aliases: { type: 'object', minProperties: Object.keys(ALIASES).length, additionalProperties: { type: 'string' } },
    },
    definitions: {
      scheme: { type: 'object', required: KEYS, additionalProperties: false, properties: props },
      sky: {
        type: 'object',
        required: ['enabled', 'tiles'],
        additionalProperties: false,
        properties: {
          enabled: { type: 'boolean' },
          tiles: {
            type: 'array',
            items: {
              type: 'object',
              required: ['kind', 'size', 'layers'],
              additionalProperties: false,
              properties: { kind: { enum: ['stars', 'twinkle'] }, size: { type: 'array', minItems: 2, maxItems: 2, items: num }, layers: { type: 'array', minItems: 1, items: { type: 'string' } } },
            },
          },
        },
      },
      shape: {
        type: 'object',
        required: ['radius', 'space', 'density', 'edge', 'label'],
        additionalProperties: false,
        properties: {
          radius: numMap(['window', 'card', 'control', 'inner']),
          space: numMap(['gap_shell', 'pane_ring_w']),
          density: numMap(['row', 'tab', 'pane_head']),
          edge: { type: 'object', required: ['card_shadow'], additionalProperties: false, properties: { card_shadow: { type: 'string', minLength: 1 } } },
          label: {
            type: 'object',
            required: ['font', 'case', 'tracking_milli_em'],
            additionalProperties: false,
            properties: { font: { enum: ['sans', 'mono'] }, case: { enum: ['none', 'uppercase'] }, tracking_milli_em: num },
          },
        },
      },
      chromeScheme: {
        type: 'object',
        required: ['elevation', 'tint'],
        additionalProperties: false,
        properties: {
          elevation: { type: 'object', required: ['hairline', 'raised', 'floating'], additionalProperties: false, properties: { hairline: { type: 'string', pattern: COLOR }, raised: { type: 'string', pattern: COLOR }, floating: { type: 'string', pattern: COLOR } } },
          tint: { type: 'object', required: ['hover', 'selected', 'accent'], additionalProperties: false, properties: { hover: { type: 'string', pattern: COLOR }, selected: { type: 'string', pattern: COLOR }, accent: { type: 'string', pattern: COLOR } } },
        },
      },
      chrome: { type: 'object', additionalProperties: false, properties: { light: { $ref: '#/definitions/chromeScheme' }, dark: { $ref: '#/definitions/chromeScheme' } } },
      theme: {
        type: 'object',
        required: ['kind', 'schemes'],
        additionalProperties: false,
        properties: {
          kind: { enum: ['palette', 'legacy', 'generated'] },
          name: { type: 'string' },
          name_key: { type: 'string' },
          pair: { type: 'string' },
          default: { type: 'boolean' },
          stars: { type: 'boolean' },
          schemes: { type: 'array', minItems: 1, maxItems: 2, items: sceneName },
          sky: { $ref: '#/definitions/sky' },
          shape: { $ref: '#/definitions/shape' },
          chrome: { $ref: '#/definitions/chrome' },
          light: { $ref: '#/definitions/scheme' },
          dark: { $ref: '#/definitions/scheme' },
        },
        allOf: [
          { if: { properties: { kind: { const: 'palette' } } }, then: { required: ['name_key', 'chrome'] } },
          { if: { properties: { kind: { const: 'legacy' } } }, then: { required: ['name', 'shape', 'chrome'] } },
        ],
      },
    },
  }
}
