import type { Component } from 'vue'
import type { Pinia } from 'pinia'

export interface SceneCtx {
  pinia: Pinia
}

export interface SceneDef {
  id: string
  title: string
  covers?: string[]
  desktop?: Record<string, unknown>
  setup(ctx: SceneCtx): Component | Promise<Component>
  play?(root: HTMLElement): void | Promise<void>
}

export const defineScene = (scene: SceneDef): SceneDef => scene
