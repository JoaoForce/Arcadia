// The NZB build is the default. Legacy tools require an explicit build-time opt-in.
// This is presentation only. API permissions remain enforced by the server.
export const legacyTracker = import.meta.env.VITE_LEGACY_TRACKER === 'true'

// Restrict the editor's view while retaining hidden entries in PUT payloads.
export function visibleSetting(key: string): boolean {
  return (
    legacyTracker ||
    !/(?:torrent(?!_request)|snatch|seed|leech|hit_and_run|^ratio$|_ratio$|^(?:real_|required_)?(?:uploaded|downloaded)$|^upload_amount$)/.test(key)
  )
}

export function mergeSettings<T extends string>(original: T[], selected: T[]): T[] {
  return [...original.filter((value) => !visibleSetting(value)), ...selected.filter(visibleSetting)]
}
