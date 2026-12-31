import api from './api'

export type NzbReleaseStatus = 'pending' | 'approved' | 'rejected' | 'flagged_duplicate'

export type Availability = 'available' | 'partial' | 'unavailable' | 'unknown'
export interface NzbReleaseSummary {
  availability?: Availability | null
  availability_checked_at?: string | null
  title_aliases?: string[]
  id: number
  guid: string
  title_group_id: number | null
  edition_group_id: number | null
  title_group_name?: string | null
  cover_url?: string | null
  uploaded_by_id: number
  uploaded_by_username: string
  uploaded_as_anonymous: boolean
  status: NzbReleaseStatus
  newznab_category_id: number
  release_name: string
  clean_title: string | null
  release_group: string | null
  poster: string | null
  primary_group: string | null
  password_present: boolean
  binary_sha256_hex: string
  semantic_sha256_hex: string
  is_semantic_duplicate: boolean
  total_size_bytes: number
  file_count: number
  segment_count: number
  grab_count: number
  earliest_posted_at: string | null
  year: number | null
  resolution: string | null
  video_codec: string | null
  bit_depth: string | null
  source: string | null
  dynamic_range: string[]
  audio_codecs: string[]
  dual_audio: boolean
  multi_audio: boolean
  languages: string[]
  subtitle_languages: string[]
  season: number | null
  episode: number | null
  episode_end: number | null
  absolute_episode: number | null
  special_kind: string | null
  is_batch: boolean
  revision: number | null
  proper_or_repack: boolean
  parse_ambiguous: boolean
  imdb_id: string | null
  tmdb_id: string | null
  tvdb_id: string | null
  anidb_id?: string | null
  anilist_id: string | null
  mal_id: string | null
  kitsu_id: string | null
  created_at: string
  updated_at: string
}

export interface NzbReleaseFileRow {
  id: number
  position: number
  poster: string
  posted_at: string
  subject: string
  filename: string | null
  segment_count: number
  total_size_bytes: number
  groups: string[]
}

export interface NzbReleaseAttributeRow {
  id: number
  attr_name: string
  attr_value: string
}

export interface NzbModerationEventRow {
  id: number
  nzb_release_id: number
  actor_id: number
  actor_username: string
  action: string
  previous_status: NzbReleaseStatus | null
  new_status: NzbReleaseStatus | null
  reason: string | null
  created_at: string
}

export interface NzbReleaseDetail {
  verified_media: import('@/services/api-schema').NzbVerifiedMedia
  release: NzbReleaseSummary
  meta: Record<string, string[]>
  nfo_content: string | null
  files: NzbReleaseFileRow[]
  attributes: NzbReleaseAttributeRow[]
  moderation_events: NzbModerationEventRow[]
}

export interface UpdateNzbReleaseRequest {
  availability?: Availability
  verified_media?: import('@/services/api-schema').NzbVerifiedMedia
  clean_title?: string | null
  newznab_category_id?: number | null
  title_group_id?: number | null
  edition_group_id?: number | null
  season?: number | null
  episode?: number | null
  absolute_episode?: number | null
  imdb_id?: string | null
  tmdb_id?: string | null
  tvdb_id?: string | null
  anidb_id?: string | null
  anilist_id?: string | null
  mal_id?: string | null
  parse_ambiguous?: boolean | null
  clear_fields?: string[]
}

export interface NzbPushTargetRow {
  id: number
  slug: string
  display_name: string
  kind: 'sabnzbd' | 'nzbget' | 'infinidysk'
}

export interface PushNzbResponse {
  integration_id: number
  upstream_response: string
}

export interface NzbAnimeWatchlistRow {
  id: number
  user_id: number
  anilist_id: string | null
  title: string
  status: string
  watched_episodes: number
  total_episodes: number | null
  notify_new_releases: boolean
  matched_releases: number
  created_at: string
  updated_at: string
}

export interface UpsertAnimeWatchlistRequest {
  title: string
  anilist_id?: string | null
  status?: string
  watched_episodes?: number
  total_episodes?: number | null
  notify_new_releases?: boolean
}

export interface ApiKeyWithLimits {
  id: number
  created_at: string
  last_used_at?: string | null
  name: string
  last_four: string
  scopes: string[]
  daily_download_limit?: number | null
  daily_search_limit?: number | null
}

export interface CreatedApiKeyWithLimits {
  api_key: ApiKeyWithLimits
  value: string
}

export interface NzbSearchQuery {
  is_batch?: boolean
  release_group?: string
  mal_id?: string
  needs_review?: boolean
  q?: string
  category_id?: number
  group?: string
  resolution?: string
  video_codec?: string
  dual_audio?: boolean
  language?: string
  imdb_id?: string
  tmdb_id?: string
  tvdb_id?: string
  anidb_id?: string
  anilist_id?: string
  season?: number
  episode?: number
  status?: NzbReleaseStatus
  max_age_days?: number
  title_group_id?: number
  title_group_ids?: string
  offset?: number
  limit?: number
}

export interface NzbSearchResponse {
  total: number
  offset: number
  limit: number
  items: NzbReleaseSummary[]
}

export interface NzbDownloadHistoryRow {
  id: number
  nzb_release_id: number
  release_name: string
  newznab_category_id: number
  source: string
  downloaded_at: string
}

export interface NzbImportJobRow {
  id: number
  created_by_id: number
  status: 'queued' | 'running' | 'completed' | 'failed'
  total_items: number
  succeeded_items: number
  duplicate_items: number
  failed_items: number
  errors: Array<Record<string, unknown>>
  created_at: string
  finished_at: string | null
}

export interface NzbStatsResponse {
  total_releases: number
  approved_releases: number
  pending_releases: number
  anime_releases: number
  total_grabs: number
  total_indexed_bytes: number
  total_files: number
  total_segments: number
}

export interface NzbIntegrationRow {
  id: number
  slug: string
  display_name: string
  kind: 'sabnzbd' | 'nzbget' | 'infinidysk' | 'ether' | 'aiostreams' | 'nuvio' | 'webhook'
  base_url: string
  enabled: boolean
  allow_private_lan: boolean
  timeout_seconds: number
  max_retries: number
  secret_env_key: string | null
  options: Record<string, unknown>
  last_health_status: string | null
  last_health_error: string | null
  last_health_checked_at: string | null
  created_at: string
  updated_at: string
}

export interface UpsertNzbIntegrationRequest {
  slug: string
  display_name: string
  kind: NzbIntegrationRow['kind']
  base_url: string
  enabled: boolean
  allow_private_lan: boolean
  timeout_seconds: number
  max_retries: number
  secret_env_key?: string | null
  options?: Record<string, unknown>
}

export interface NzbIntegrationHealthResponse {
  integration_id: number
  status: string
  http_status: number | null
  duration_ms: number
  error: string | null
}

export const NEWZNAB_CATEGORIES = [
  { id: 2000, label: 'Movies' },
  { id: 2040, label: 'Movies > HD' },
  { id: 2045, label: 'Movies > UHD' },
  { id: 3000, label: 'Audio' },
  { id: 3040, label: 'Audio > Lossless' },
  { id: 4000, label: 'PC' },
  { id: 5000, label: 'TV' },
  { id: 5040, label: 'TV > HD' },
  { id: 5045, label: 'TV > UHD' },
  { id: 5070, label: 'TV > Anime' },
  { id: 7000, label: 'Books' },
  { id: 7020, label: 'Books > EBook' },
  { id: 7030, label: 'Books > Comics' },
  { id: 8000, label: 'Other' },
] as const

export function categoryLabel(categoryId: number): string {
  return NEWZNAB_CATEGORIES.find((c) => c.id === categoryId)?.label ?? `Category ${categoryId}`
}

interface Envelope<T> {
  data: T
}

export async function searchNzbReleases(query: NzbSearchQuery): Promise<NzbSearchResponse> {
  const res = await api.get<Envelope<NzbSearchResponse>>('/api/nzb', { params: query })
  return res.data.data
}

export async function getNzbDetail(id: number): Promise<NzbReleaseDetail> {
  const res = await api.get<Envelope<NzbReleaseDetail>>(`/api/nzb/${id}`)
  return res.data.data
}

export async function uploadSingleNzb(form: FormData): Promise<NzbReleaseSummary> {
  const res = await api.post<Envelope<NzbReleaseSummary>>('/api/nzb', form, {
    headers: { 'Content-Type': 'multipart/form-data' },
  })
  return res.data.data
}

export async function batchImportNzbs(form: FormData): Promise<NzbImportJobRow> {
  const res = await api.post<Envelope<NzbImportJobRow>>('/api/nzb/import', form, {
    headers: { 'Content-Type': 'multipart/form-data' },
  })
  return res.data.data
}

export async function downloadNzbFile(id: number, fallbackName: string): Promise<void> {
  const res = await api.get(`/api/nzb/${id}/download`, { responseType: 'blob' })
  const url = URL.createObjectURL(new Blob([res.data], { type: 'application/x-nzb' }))
  const link = document.createElement('a')
  link.href = url
  link.download = fallbackName.toLowerCase().endsWith('.nzb') ? fallbackName : `${fallbackName}.nzb`
  document.body.appendChild(link)
  link.click()
  link.remove()
  URL.revokeObjectURL(url)
}

export async function moderateNzbRelease(id: number, status: NzbReleaseStatus, reason?: string): Promise<NzbReleaseSummary> {
  const res = await api.post<Envelope<NzbReleaseSummary>>(`/api/nzb/${id}/moderation`, { status, reason })
  return res.data.data
}

export async function deleteNzbRelease(id: number): Promise<void> {
  await api.delete(`/api/nzb/${id}`)
}

export async function getNzbUploadHistory(limit = 25, offset = 0): Promise<NzbReleaseSummary[]> {
  const res = await api.get<Envelope<NzbReleaseSummary[]>>('/api/nzb/history/uploads', { params: { limit, offset } })
  return res.data.data
}

export async function getNzbDownloadHistory(limit = 25, offset = 0): Promise<NzbDownloadHistoryRow[]> {
  const res = await api.get<Envelope<NzbDownloadHistoryRow[]>>('/api/nzb/history/downloads', { params: { limit, offset } })
  return res.data.data
}

export async function getNzbStats(): Promise<NzbStatsResponse> {
  const res = await api.get<Envelope<NzbStatsResponse>>('/api/nzb/stats')
  return res.data.data
}

export async function listNzbIntegrations(): Promise<NzbIntegrationRow[]> {
  const res = await api.get<Envelope<NzbIntegrationRow[]>>('/api/nzb/integrations')
  return res.data.data
}

export async function upsertNzbIntegration(body: UpsertNzbIntegrationRequest): Promise<NzbIntegrationRow> {
  const res = await api.post<Envelope<NzbIntegrationRow>>('/api/nzb/integrations', body)
  return res.data.data
}

export async function deleteNzbIntegration(id: number): Promise<void> {
  await api.delete(`/api/nzb/integrations/${id}`)
}

export async function checkNzbIntegrationHealth(id: number): Promise<NzbIntegrationHealthResponse> {
  const res = await api.post<Envelope<NzbIntegrationHealthResponse>>(`/api/nzb/integrations/${id}/health`)
  return res.data.data
}

export async function updateNzbRelease(id: number, body: UpdateNzbReleaseRequest): Promise<NzbReleaseSummary> {
  const res = await api.put<Envelope<NzbReleaseSummary>>(`/api/nzb/${id}`, body)
  return res.data.data
}

export async function listNzbPushTargets(): Promise<NzbPushTargetRow[]> {
  const res = await api.get<Envelope<NzbPushTargetRow[]>>('/api/nzb/push-targets')
  return res.data.data
}

export async function pushNzbToIntegration(releaseId: number, integrationId: number): Promise<PushNzbResponse> {
  const res = await api.post<Envelope<PushNzbResponse>>(`/api/nzb/${releaseId}/push`, { integration_id: integrationId })
  return res.data.data
}

export async function listAnimeWatchlist(): Promise<NzbAnimeWatchlistRow[]> {
  const res = await api.get<Envelope<NzbAnimeWatchlistRow[]>>('/api/nzb/anime/watchlist')
  return res.data.data
}

export async function upsertAnimeWatchlist(body: UpsertAnimeWatchlistRequest): Promise<NzbAnimeWatchlistRow> {
  const res = await api.post<Envelope<NzbAnimeWatchlistRow>>('/api/nzb/anime/watchlist', body)
  return res.data.data
}

export async function deleteAnimeWatchlist(id: number): Promise<void> {
  await api.delete(`/api/nzb/anime/watchlist/${id}`)
}

export async function createApiKeyWithLimits(body: {
  name: string
  scopes: string[]
  daily_download_limit?: number | null
  daily_search_limit?: number | null
}): Promise<CreatedApiKeyWithLimits> {
  const res = await api.post<Envelope<CreatedApiKeyWithLimits>>('/api/users/api-keys', body)
  return res.data.data
}

export async function rotateApiKey(id: number): Promise<CreatedApiKeyWithLimits> {
  const res = await api.post<Envelope<CreatedApiKeyWithLimits>>(`/api/users/api-keys/${id}/rotate`)
  return res.data.data
}

export interface IntegrationEvent {
  id: number
  display_name: string
  event_type: string
  succeeded: boolean
  http_status: number | null
  duration_ms: number | null
  created_at: string
}
export async function recentIntegrationEvents(): Promise<IntegrationEvent[]> {
  const res = await api.get<Envelope<IntegrationEvent[]>>('/api/nzb/integration-events')
  return res.data.data
}

export type MalRankingKind = 'special' | 'all' | 'tv' | 'movie' | 'ova' | 'bypopularity'

export interface MalTopItem {
  mal_id: number
  anilist_id: number | null
  rank: number
  title: string
  title_english: string | null
  title_japanese: string | null
  synonyms: string[]
  media_type: string
  episodes: number | null
  score: number | null
  year: number | null
  synopsis: string
  cover_url: string | null
  banner_url: string | null
  studios: string[]
  genres: string[]
  mal_url: string
  title_group_id: number | null
  available_nzbs: number
  has_dual_audio: boolean
  has_ptbr_subs: boolean
  top_source: string | null
  top_resolution: string | null
}

export interface MalTopResponse {
  kind: MalRankingKind
  provider: string
  source_url: string
  cached_at: string
  total_items: number
  covered_items: number
  items: MalTopItem[]
}

export interface ImportMalAnimeResponse {
  title_group_id: number
  created: boolean
  mal_id: number
  anilist_id: number | null
  anidb_id?: string | null
  title: string
  aliases: string[]
  media_type: string
  episodes: number | null
  score: number | null
  year: number | null
  cover_url: string | null
  banner_url: string | null
  studios: string[]
  mal_url: string
}

export interface SyncMalCollageResponse {
  collage_id: number
  collage_name: string
  kind: string
  total_entries: number
  covered_entries: number
  imported_titles: number
}

export async function getMalTopAnime(kind: MalRankingKind = 'special', limit = 18, refresh = false): Promise<MalTopResponse> {
  const res = await api.get<Envelope<MalTopResponse>>('/api/nzb/anime/mal/top', {
    params: { kind, limit, refresh: refresh || undefined },
  })
  return res.data.data
}

export async function importMalAnime(malId: string): Promise<ImportMalAnimeResponse> {
  const res = await api.post<Envelope<ImportMalAnimeResponse>>('/api/nzb/anime/mal/import', {
    mal_id: malId,
  })
  return res.data.data
}

export async function syncMalCollage(kind: MalRankingKind = 'special', limit = 12): Promise<SyncMalCollageResponse> {
  const res = await api.post<Envelope<SyncMalCollageResponse>>('/api/nzb/anime/mal/sync-collage', {
    kind,
    limit,
  })
  return res.data.data
}

interface AnimeCrossIds {
  anidb_id: string | null
  anilist_id: string | null
  mal_id: string | null
  kitsu_id: string | null
  tvdb_id: string | null
  tmdb_id: string | null
  imdb_id: string | null
  tvdb_season: number | null
}

export interface ResolvedAnimeMetadata {
  candidate_anidb_ids?: number[]
  confidence: string
  matched_by: string
  parsed_clean_title: string
  canonical_title: string
  display_title_pt: string | null
  title_english: string | null
  title_japanese: string | null
  aliases: string[]
  synopsis: string
  format_kind: string
  episodes: number | null
  year: number | null
  release_date: string | null
  only_year_known: boolean
  mal_score: number | null
  anidb_score: number | null
  cover_url: string | null
  banner_url: string | null
  studios: string[]
  tags: string[]
  external_links: string[]
  ids: AnimeCrossIds
  episode_titles: Record<string, string>
  parsed_season: number | null
  parsed_episode: number | null
  title_group_id: number | null
  created_title_group: boolean
}

export interface NzbTitleAnimeMetadataRow {
  title_group_id: number
  anidb_id: string | null
  anilist_id: string | null
  mal_id: string | null
  tvdb_id: string | null
  tmdb_id: string | null
  imdb_id: string | null
  format_kind: string | null
  mal_score: number | null
  anidb_score: number | null
  studio_name: string | null
  total_episodes?: number | null
  aired_episodes?: number | null
  primary_season?: number | null
  season_episode_counts?: Record<string, unknown>
  episode_titles: Record<string, string>
  updated_at: string
}

export type CompletenessSlotState = 'covered' | 'season_pack' | 'missing'
export type CompletenessSeasonStatus = 'complete' | 'season_pack' | 'missing'

export interface TitleSiblingSeasonLink {
  title_group_id: number
  season_number: number
  title: string
}

export interface EpisodeCompletenessSlot {
  episode_number: number
  raw_episode_number: number | null
  title: string | null
  state: CompletenessSlotState
  release_count: number
}

export interface SeasonCompletenessRow {
  season_number: number
  name: string | null
  status: CompletenessSeasonStatus
  has_season_pack: boolean
  covered_count: number
  individual_count: number
  pack_only_count: number
  expected_count: number
  hidden_count: number
  truncated: boolean
  episodes: EpisodeCompletenessSlot[]
}

export interface TitleCompletenessResponse {
  title_group_id: number
  is_episodic: boolean
  total_loaded_releases: number
  covered_episodes: number
  expected_episodes: number
  completion_percent: number
  has_absolute_numbering: boolean
  count_source: string
  season_division_note: string | null
  sibling_seasons: TitleSiblingSeasonLink[]
  seasons: SeasonCompletenessRow[]
}

export type NzbCatalogGapKind = 'all' | 'missing_episode' | 'pack_only'

export interface NzbCatalogGapsQuery {
  kind?: NzbCatalogGapKind
  q?: string
  limit?: number
}

export interface NzbCatalogGapItem {
  title_group_id: number
  title: string
  cover_url: string | null
  year: number | null
  format_kind: string
  nzb_count: number
  covered_episodes: number
  individual_episodes: number
  expected_episodes: number
  missing_episodes: number
  completion_percent: number
  has_season_pack: boolean
  status: 'missing' | 'season_pack'
  sample_missing_codes: string[]
}

export interface NzbCatalogGapsResponse {
  total_incomplete: number
  items: NzbCatalogGapItem[]
}

export async function getTitleGroupCompleteness(titleGroupId: number): Promise<TitleCompletenessResponse | null> {
  try {
    const res = await api.get<Envelope<TitleCompletenessResponse>>(`/api/nzb/title-groups/${titleGroupId}/completeness`)
    return res.data.data
  } catch {
    return null
  }
}

export async function listNzbCatalogGaps(query: NzbCatalogGapsQuery = {}): Promise<NzbCatalogGapsResponse> {
  const res = await api.get<Envelope<NzbCatalogGapsResponse>>('/api/nzb/catalog-gaps', { params: query })
  return res.data.data
}

export async function resolveAnimeMetadata(query: string, importToCatalog = false): Promise<ResolvedAnimeMetadata> {
  const res = await api.post<Envelope<ResolvedAnimeMetadata>>('/api/nzb/anime/resolve', {
    query,
    import_to_catalog: importToCatalog,
  })
  return res.data.data
}

export async function getTitleAnimeMetadata(titleGroupId: number): Promise<NzbTitleAnimeMetadataRow | null> {
  try {
    const res = await api.get<Envelope<NzbTitleAnimeMetadataRow>>(`/api/nzb/anime/metadata/${titleGroupId}`)
    return res.data.data
  } catch {
    return null
  }
}

type Snapshot = Record<string, string | number | null>
export interface QualityRow {
  id: number
  name: string
  issues: string[]
  anidb: string | null
  anilist: string | null
  mal: string | null
  group: number | null
  season: number | null
  episode: number | null
}
export interface QualityEvent {
  id: number
  release_id: number
  actor_id: number
  created_at: string
  previous: Snapshot
  proposed: Snapshot
  reversed_id: number | null
}
export interface QualityPreview {
  before: Snapshot
  after: Snapshot
  title: string
  confidence: string
  options: number[]
}

const qualityPath = '/api/nzb/anime/quality'
export function loadAnimeQuality() {
  return api.get<Envelope<{ items: QualityRow[]; history: QualityEvent[] }>>(qualityPath)
}
export function previewAnimeCorrection(id: number, hint: string) {
  return api.post<Envelope<QualityPreview>>(qualityPath, { id, hint })
}
export function saveAnimeCorrection(body: object) {
  return api.post(qualityPath, body)
}
