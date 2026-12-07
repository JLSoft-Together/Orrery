export const SESSION_NAME_MAX = 40

export function isSessionName(v: string): boolean {
  return v.length > 0 && v.trim() === v && [...v].length <= SESSION_NAME_MAX && /^[\p{L}\p{N}][\p{L}\p{N} ._()-]*$/u.test(v)
}

export const cleanSessionName = (v: string): string | undefined => {
  const name = v.trim()
  return isSessionName(name) ? name : undefined
}
