// The NZB build is the default. Legacy tools require an explicit build-time opt-in.
// This is presentation only. API permissions remain enforced by the server.
export const legacyTracker = import.meta.env.VITE_LEGACY_TRACKER === 'true'
