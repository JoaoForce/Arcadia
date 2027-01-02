import api from './api/api'
import type { NzbAnimeWatchlistRow } from './api/nzbService'
export interface CatalogCardEntry {
  position?: number | null
  key: string
  banner: string | null
  latest: string | null
  popularity: number
  hasPack: boolean
  titleGroupId: number | null
  title: string
  cover: string | null
  year: number | null
  nzbCount: number
  href: string
  aliases?: string[]
  tags: string[]
  formatLabel: string
  resolutions: string[]
  hasDualAudio: boolean
  hasPtBrAudio: boolean
  hasPtBrSubs: boolean
  hasEngSubs: boolean
  anilistId: string | null
}

export type DailyRelease = {
  id: number
  title: string
  episode: number | null
  season: number | null
  created: string
  group: string | null
  pack: boolean
  resolution: string | null
  cover: string | null
  banner: string | null
  anilistId: string | null
}
export const brZone = 'America/Sao_Paulo'
export function localDay(date = new Date()) {
  return new Intl.DateTimeFormat('sv-SE', { timeZone: brZone }).format(date)
}
export function shiftDay(day: string, amount: number) {
  const d = new Date(day + 'T12:00:00Z')
  d.setUTCDate(d.getUTCDate() + amount)
  return localDay(d)
}
export function matchesAnime(w: Pick<NzbAnimeWatchlistRow, 'anilist_id' | 'title'>, title: string, id: string | null) {
  if (w.anilist_id && id) return w.anilist_id === id
  const normalize = (s: string) => s.normalize('NFC').trim().toLowerCase()
  return normalize(w.title) === normalize(title)
}
export function getCards(offset = 0, home = false) {
  return api
    .get<{ data: (CatalogCardEntry & { id: number | null })[] }>('/api/nzb/anime/cards', { params: { offset, home: home || undefined } })
    .then((res) => res.data.data.map((r) => ({ ...r, titleGroupId: r.id })))
}
export function getDay(day: string) {
  return api.get<{ data: DailyRelease[] }>('/api/nzb/anime/cards', { params: { day } }).then((res) => res.data.data)
}

export interface Broadcast {
  mediaId: number
  airingAt: number
  episode: number
  media: { title: { romaji: string; english: string | null }; bannerImage: string | null; coverImage: { large: string | null } | null }
}
export function getBroadcasts(airing: string) {
  return api.get<{ data: { rows: Broadcast[]; more: boolean } | null }>('/api/nzb/anime/cards', { params: { airing } }).then((res) => res.data.data)
}

export function saveSpotlights(ids: number[]) {
  return api.put<{ data: number[] }>('/api/nzb/anime/spotlights', ids).then((r) => r.data.data)
}
export function readQuality() {
  return api.get<{ data: string }>('/api/nzb/anime/preference').then((r) => r.data.data)
}
export function saveQuality(preference: string) {
  return api.put<{ data: string }>('/api/nzb/anime/preference', { preference }).then((r) => r.data.data)
}

export function getStaffPage<T>(params: { kind: string; q: string; offset: number; sort: string; desc: boolean }) {
  return api.get<{ data: { total: number; items: T[] } }>('/api/nzb/staff-page', { params })
}

export function moveStaffEmoji(id: number, step: number) {
  return api.put('/api/nzb/staff-emoji', { id, step })
}

export function staffEmojiUsage(id: number) {
  return api.get<{ data: number }>('/api/nzb/staff-emoji', { params: { id } }).then((r) => r.data.data)
}
