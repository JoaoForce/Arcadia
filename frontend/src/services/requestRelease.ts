// A numeric release ID always belongs to the active catalog. Never reinterpret a legacy URL.
export function parseReleaseId(value: string, origin: string, legacy: boolean): number | null {
  let id = value.trim()
  if (!/^\d+$/.test(id)) {
    try {
      const url = new URL(id, origin)
      if (url.origin !== origin || url.username || url.password) return null
      id = legacy ? (url.searchParams.get('torrentId') ?? '') : (url.pathname.match(/^\/nzb\/(\d+)\/?$/)?.[1] ?? '')
    } catch {
      return null
    }
  }
  return /^[1-9]\d*$/.test(id) && Number.isSafeInteger(Number(id)) ? Number(id) : null
}
