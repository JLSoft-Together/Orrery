import type { JsonMap } from '../remote/types'

export type Role = 'view' | 'chat' | 'full'

export function roleOf(hello: JsonMap | null | undefined): Role {
  const raw = hello?.role
  return raw === 'view' || raw === 'chat' ? raw : 'full'
}

export function canChat(role: Role, viewOnly: boolean): boolean {
  return !viewOnly && role !== 'view'
}

export function canFull(role: Role, viewOnly: boolean): boolean {
  return !viewOnly && role === 'full'
}

export function withRole(hello: JsonMap | null, raw: unknown): JsonMap | null {
  if (raw !== 'view' && raw !== 'chat' && raw !== 'full') return hello
  return { ...(hello ?? {}), role: raw }
}

export function deniedByRole(error: unknown): boolean {
  return typeof error === 'object' && error !== null && (error as { detail?: unknown }).detail === 'role'
}
