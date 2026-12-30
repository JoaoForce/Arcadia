<template>
  <div class="anime-catalog-page">
    <div class="catalog-header flex flex-wrap justify-content-between align-items-end gap-2 mb-3">
      <div>
        <h1 class="catalog-heading">{{ pt ? 'Catálogo de animes' : 'Anime Catalog' }}</h1>
        <p class="catalog-subtitle">
          {{
            pt
              ? 'Explore, busque e baixe animes em NZB com qualidade e curadoria da Arcadia NZB.'
              : 'Explore, search, and download curated anime NZBs on Arcadia NZB.'
          }}
        </p>
      </div>
      <RouterLink to="/nzb" class="all-nzbs-link text-sm">
        {{ pt ? 'Busca geral NZB (Filmes, Séries, Áudio, Livros) →' : 'All NZB categories →' }}
      </RouterLink>
    </div>

    <div class="filter-bar mb-3">
      <div class="filter-selects">
        <Select v-model="selectedGenre" :options="genreOptions" option-label="label" option-value="value" size="small" class="filter-pill" />
        <Select v-model="selectedYear" :options="yearOptions" option-label="label" option-value="value" size="small" class="filter-pill" />
        <Select v-model="selectedFormat" :options="formatOptions" option-label="label" option-value="value" size="small" class="filter-pill" />
        <Select v-model="selectedAudio" :options="audioOptions" option-label="label" option-value="value" size="small" class="filter-pill" />
        <Select v-model="selectedSubs" :options="subsOptions" option-label="label" option-value="value" size="small" class="filter-pill" />
        <Select v-model="selectedRes" :options="resOptions" option-label="label" option-value="value" size="small" class="filter-pill" />
      </div>

      <div class="view-switcher">
        <span class="filter-divider" aria-hidden="true" />
        <button type="button" class="view-btn" :class="{ 'is-active': viewMode === 'cards' }" :aria-label="t('nzb.view_cards')" @click="viewMode = 'cards'">
          <i class="pi pi-th-large" />
        </button>
        <button type="button" class="view-btn" :class="{ 'is-active': viewMode === 'table' }" :aria-label="t('nzb.view_table')" @click="viewMode = 'table'">
          <i class="pi pi-list" />
        </button>
      </div>
    </div>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <div v-if="loading" class="poster-grid">
      <Skeleton v-for="idx in 12" :key="idx" height="21rem" borderRadius="14px" />
    </div>

    <p v-else-if="filteredEntries.length === 0" class="empty-msg">{{ t('nzb.empty') }}</p>

    <div v-else-if="viewMode === 'cards'" class="poster-grid">
      <article v-for="(entry, idx) in filteredEntries" :key="entry.key" class="catalog-card">
        <img :src="entry.cover || defaultCover" :alt="entry.title" class="catalog-poster" :loading="idx < 12 ? 'eager' : 'lazy'" @error="onCoverError" />
        <button
          type="button"
          class="bookmark-btn"
          :class="{ 'is-saved': isSaved(entry.title) }"
          :aria-label="pt ? `Salvar ${entry.title}` : `Bookmark ${entry.title}`"
          @click.stop="toggleWatchlist(entry)"
        >
          <i :class="isSaved(entry.title) ? 'pi pi-bookmark-fill' : 'pi pi-bookmark'" />
        </button>
        <div class="catalog-card-footer">
          <h3 class="catalog-card-title">
            <RouterLink :to="entry.href" class="card-link">{{ entry.title }}</RouterLink>
          </h3>
          <div class="catalog-card-meta">
            <span class="catalog-year">{{ entry.year ?? '—' }}</span>
            <span class="catalog-count">{{ formatNumber(entry.nzbCount) }} {{ entry.nzbCount === 1 ? 'NZB' : 'NZBs' }}</span>
          </div>
        </div>
      </article>
    </div>

    <DataTable v-else :value="filteredEntries" striped-rows tableStyle="table-layout: fixed">
      <Column :header="pt ? 'Anime' : 'Anime'">
        <template #body="{ data }">
          <div class="flex align-items-center gap-2">
            <img :src="data.cover || defaultCover" :alt="data.title" class="list-thumb" loading="lazy" @error="onCoverError" />
            <div>
              <RouterLink :to="data.href" class="font-semibold">{{ data.title }}</RouterLink>
              <div class="text-xs opacity-70">{{ data.tags.join(', ') }}</div>
            </div>
          </div>
        </template>
      </Column>
      <Column :header="pt ? 'Ano' : 'Year'" style="width: 6.5rem">
        <template #body="{ data }">{{ data.year ?? '—' }}</template>
      </Column>
      <Column :header="pt ? 'Formato' : 'Format'" style="width: 7.5rem">
        <template #body="{ data }">{{ data.formatLabel }}</template>
      </Column>
      <Column header="NZBs" style="width: 8rem">
        <template #body="{ data }">
          <span class="catalog-count">{{ formatNumber(data.nzbCount) }} {{ data.nzbCount === 1 ? 'NZB' : 'NZBs' }}</span>
        </template>
      </Column>
      <Column header="" style="width: 7rem">
        <template #body="{ data }">
          <div class="flex gap-1 justify-content-end">
            <Button
              :icon="isSaved(data.title) ? 'pi pi-bookmark-fill' : 'pi pi-bookmark'"
              size="small"
              severity="secondary"
              text
              @click="toggleWatchlist(data)"
            />
            <RouterLink :to="data.href">
              <Button icon="pi pi-arrow-right" size="small" />
            </RouterLink>
          </div>
        </template>
      </Column>
    </DataTable>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, Message, Select, Skeleton } from 'primevue'
import defaultCover from '@/assets/default_cover'
import { formatNumber } from '@/services/helpers'
import { OrderByDirection, TorrentSearchOrderByColumn, searchTorrents, type TitleGroupHierarchyLite } from '@/services/api-schema'
import {
  deleteAnimeWatchlist,
  listAnimeWatchlist,
  searchNzbReleases,
  upsertAnimeWatchlist,
  type NzbAnimeWatchlistRow,
  type NzbReleaseSummary,
} from '@/services/api/nzbService'

interface CatalogCardEntry {
  key: string
  titleGroupId: number | null
  title: string
  cover: string | null
  year: number | null
  nzbCount: number
  href: string
  tags: string[]
  formatLabel: string
  resolutions: string[]
  hasDualAudio: boolean
  hasPtBrAudio: boolean
  hasPtBrSubs: boolean
  hasEngSubs: boolean
  anilistId: string | null
}

const { t, locale } = useI18n()
const route = useRoute()
const pt = computed(() => locale.value === 'pt-BR')

const loading = ref(true)
const errorMsg = ref('')
const viewMode = ref<'cards' | 'table'>('cards')

const titleGroups = ref<TitleGroupHierarchyLite[]>([])
const nzbItems = ref<NzbReleaseSummary[]>([])
const watchlist = ref<NzbAnimeWatchlistRow[]>([])

const selectedGenre = ref('all')
const selectedYear = ref('all')
const selectedFormat = ref('all')
const selectedAudio = ref('all')
const selectedSubs = ref('all')
const selectedRes = ref('all')

function onCoverError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}

function cleanDisplayTitle(raw: string): string {
  return raw.replace(/\s+[—–-]\s*(1ª|2ª|3ª|\d+ª|Season\s*\d+|Temporada\s*\d+).*/i, '').trim()
}

const catalogEntries = computed<CatalogCardEntry[]>(() => {
  const byTg = new Map<number, NzbReleaseSummary[]>()
  const unlinked: NzbReleaseSummary[] = []
  for (const r of nzbItems.value) {
    if (r.title_group_id !== null) {
      const arr = byTg.get(r.title_group_id) ?? []
      arr.push(r)
      byTg.set(r.title_group_id, arr)
    } else {
      unlinked.push(r)
    }
  }

  const entries: CatalogCardEntry[] = []
  const animeTgs = titleGroups.value.filter(
    (tg) =>
      tg.tags.some((tag) => ['anime', 'shounen', 'seinen', 'fantasia', 'acao', 'aventura'].includes(tag.toLowerCase())) ||
      byTg.has(tg.id) ||
      tg.content_type === 'tv_show' ||
      tg.content_type === 'movie',
  )

  for (const tg of animeTgs) {
    const releases = byTg.get(tg.id) ?? []
    const yearStr = tg.original_release_date?.slice(0, 4)
    const year = yearStr && /^\d{4}$/.test(yearStr) ? Number.parseInt(yearStr, 10) : (releases[0]?.year ?? null)
    const formatLabel = tg.content_type === 'movie' ? 'Filme' : releases.some((r) => r.special_kind === 'OVA') ? 'OVA' : 'TV'
    const resolutions = Array.from(new Set(releases.map((r) => r.resolution).filter((x): x is string => Boolean(x))))
    const hasDualAudio = releases.some((r) => r.dual_audio)
    const hasPtBrAudio = releases.some((r) => r.dual_audio || r.languages.some((l) => l.toLowerCase().includes('pt')))
    const hasPtBrSubs =
      releases.length === 0 ||
      releases.some((r) => r.languages.some((l) => l.toLowerCase().includes('pt')) || r.subtitle_languages.some((l) => l.toLowerCase().includes('pt')))
    const hasEngSubs = releases.some(
      (r) => r.languages.some((l) => l.toLowerCase().includes('en')) || r.subtitle_languages.some((l) => l.toLowerCase().includes('en')),
    )
    entries.push({
      key: `tg-${tg.id}`,
      titleGroupId: tg.id,
      title: cleanDisplayTitle(tg.name),
      cover: tg.covers[0] || null,
      year,
      nzbCount: releases.length,
      href: `/title-group/${tg.id}`,
      tags: tg.tags,
      formatLabel,
      resolutions,
      hasDualAudio,
      hasPtBrAudio,
      hasPtBrSubs,
      hasEngSubs,
      anilistId: releases.find((r) => r.anilist_id)?.anilist_id ?? null,
    })
  }

  const existingByTitle = new Map<string, CatalogCardEntry>()
  for (const e of entries) {
    existingByTitle.set(e.title.toLowerCase(), e)
  }

  const groupedUnlinked = new Map<string, NzbReleaseSummary[]>()
  for (const r of unlinked) {
    const label = (r.clean_title || r.release_name).trim()
    const key = label.toLowerCase()
    const existing = existingByTitle.get(key)
    if (existing) {
      existing.nzbCount += 1
      continue
    }
    const arr = groupedUnlinked.get(key) ?? []
    arr.push(r)
    groupedUnlinked.set(key, arr)
  }
  for (const [, list] of groupedUnlinked) {
    const first = list[0]
    entries.push({
      key: `nzb-${first.id}`,
      titleGroupId: null,
      title: first.clean_title || first.release_name,
      cover: first.cover_url || null,
      year: first.year,
      nzbCount: list.length,
      href: `/nzb/${first.id}`,
      tags: ['anime'],
      formatLabel: first.special_kind?.toUpperCase() || 'TV',
      resolutions: Array.from(new Set(list.map((r) => r.resolution).filter((x): x is string => Boolean(x)))),
      hasDualAudio: list.some((r) => r.dual_audio),
      hasPtBrAudio: list.some((r) => r.dual_audio || r.languages.some((l) => l.toLowerCase().includes('pt'))),
      hasPtBrSubs: list.some((r) => r.languages.some((l) => l.toLowerCase().includes('pt'))),
      hasEngSubs: list.some((r) => r.languages.some((l) => l.toLowerCase().includes('en'))),
      anilistId: first.anilist_id,
    })
  }

  return entries
})

const genreOptions = computed(() => {
  const prefix = pt.value ? 'Gênero' : 'Genre'
  const allLabel = pt.value ? `${prefix}: Todos` : `${prefix}: All`
  const set = new Set<string>(['aventura', 'fantasia', 'acao', 'comedia', 'drama', 'sobrenatural', 'esporte', 'misterio'])
  for (const e of catalogEntries.value) {
    for (const tag of e.tags) {
      if (tag && tag.toLowerCase() !== 'anime') set.add(tag.toLowerCase())
    }
  }
  const pretty: Record<string, string> = {
    aventura: 'Aventura',
    fantasia: 'Fantasia',
    acao: 'Ação',
    comedia: 'Comédia',
    drama: 'Drama',
    sobrenatural: 'Sobrenatural',
    esporte: 'Esporte',
    misterio: 'Mistério',
  }
  return [{ label: allLabel, value: 'all' }, ...Array.from(set).map((g) => ({ label: `${prefix}: ${pretty[g] ?? g}`, value: g }))]
})

const yearOptions = computed(() => {
  const prefix = pt.value ? 'Ano' : 'Year'
  const years = Array.from(new Set(catalogEntries.value.map((e) => e.year).filter((y): y is number => y !== null))).sort((a, b) => b - a)
  return [{ label: pt.value ? `${prefix}: Todos` : `${prefix}: All`, value: 'all' }, ...years.map((y) => ({ label: `${prefix}: ${y}`, value: String(y) }))]
})

const formatOptions = computed(() => {
  const prefix = pt.value ? 'Formato' : 'Format'
  return [
    { label: pt.value ? `${prefix}: Todos` : `${prefix}: All`, value: 'all' },
    { label: `${prefix}: TV`, value: 'TV' },
    { label: `${prefix}: Filme`, value: 'Filme' },
    { label: `${prefix}: OVA`, value: 'OVA' },
  ]
})

const audioOptions = computed(() => {
  const prefix = pt.value ? 'Áudio' : 'Audio'
  return [
    { label: pt.value ? `${prefix}: Todos` : `${prefix}: All`, value: 'all' },
    { label: `${prefix}: Dual`, value: 'dual' },
    { label: `${prefix}: PT-BR`, value: 'pt-br' },
    { label: `${prefix}: JPN`, value: 'jpn' },
  ]
})

const subsOptions = computed(() => {
  const prefix = pt.value ? 'Legendas' : 'Subtitles'
  return [
    { label: pt.value ? `${prefix}: Todos` : `${prefix}: All`, value: 'all' },
    { label: `${prefix}: PT-BR`, value: 'pt-br' },
    { label: `${prefix}: Inglês`, value: 'en' },
  ]
})

const resOptions = computed(() => {
  const prefix = pt.value ? 'Resolução' : 'Resolution'
  return [
    { label: pt.value ? `${prefix}: Todas` : `${prefix}: All`, value: 'all' },
    { label: `${prefix}: 2160p`, value: '2160p' },
    { label: `${prefix}: 1080p`, value: '1080p' },
    { label: `${prefix}: 720p`, value: '720p' },
  ]
})

const searchTerm = computed(() => (typeof route.query.q === 'string' ? route.query.q.trim().toLowerCase() : ''))

const filteredEntries = computed(() =>
  catalogEntries.value.filter((e) => {
    if (searchTerm.value && !e.title.toLowerCase().includes(searchTerm.value) && !e.tags.some((t) => t.toLowerCase().includes(searchTerm.value))) {
      return false
    }
    if (selectedGenre.value !== 'all' && !e.tags.some((t) => t.toLowerCase() === selectedGenre.value)) {
      return false
    }
    if (selectedYear.value !== 'all' && String(e.year) !== selectedYear.value) {
      return false
    }
    if (selectedFormat.value !== 'all' && e.formatLabel !== selectedFormat.value) {
      return false
    }
    if (selectedAudio.value === 'dual' && !e.hasDualAudio) return false
    if (selectedAudio.value === 'pt-br' && !e.hasPtBrAudio) return false
    if (selectedSubs.value === 'pt-br' && !e.hasPtBrSubs) return false
    if (selectedSubs.value === 'en' && !e.hasEngSubs) return false
    if (selectedRes.value !== 'all' && !e.resolutions.includes(selectedRes.value)) return false
    return true
  }),
)

function findWatchlistRow(title: string): NzbAnimeWatchlistRow | undefined {
  const norm = title.toLowerCase()
  return watchlist.value.find((w) => w.title.toLowerCase().includes(norm) || norm.includes(w.title.toLowerCase()))
}

function isSaved(title: string): boolean {
  return Boolean(findWatchlistRow(title))
}

function toggleWatchlist(entry: CatalogCardEntry) {
  const existing = findWatchlistRow(entry.title)
  if (existing) {
    deleteAnimeWatchlist(existing.id)
      .then(() => loadWatchlist())
      .catch(() => {})
    return
  }
  upsertAnimeWatchlist({
    title: entry.title,
    anilist_id: entry.anilistId,
    notify_new_releases: true,
  })
    .then(() => loadWatchlist())
    .catch(() => {})
}

function loadWatchlist() {
  listAnimeWatchlist()
    .then((rows) => {
      watchlist.value = rows
    })
    .catch(() => {})
}

function loadAll() {
  loading.value = true
  errorMsg.value = ''
  const emptyTgs: TitleGroupHierarchyLite[] = []
  const emptyNzbs: NzbReleaseSummary[] = []
  Promise.all([
    searchTorrents({
      page: 1,
      page_size: 100,
      title_group_include_empty_groups: true,
      order_by_column: TorrentSearchOrderByColumn.TorrentCreatedAt,
      order_by_direction: OrderByDirection.Asc,
    }).catch(() => ({ results: emptyTgs, total_items: 0, page: 1, page_size: 100 })),
    searchNzbReleases({ category_id: 5070, limit: 100, offset: 0 }).catch(() => ({ total: 0, offset: 0, limit: 100, items: emptyNzbs })),
  ])
    .then(([tgRes, nzbRes]) => {
      titleGroups.value = tgRes.results
      nzbItems.value = nzbRes.items
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      loading.value = false
    })
}

watch(
  () => route.query.q,
  () => {
    // reactive filtering via searchTerm computed
  },
)

onMounted(() => {
  loadAll()
  loadWatchlist()
})
</script>

<style scoped>
.catalog-heading {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.catalog-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
}

.all-nzbs-link {
  color: var(--color-secondary);
  font-weight: 500;
}

.filter-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.65rem 0.9rem;
  border-radius: 0.75rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.filter-selects {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  flex: 1;
}

.filter-pill {
  min-width: 9.2rem;
}

.view-switcher {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.filter-divider {
  width: 1px;
  height: 1.5rem;
  background-color: var(--color-border);
  margin-right: 0.25rem;
}

.view-btn {
  width: 2.15rem;
  height: 2.15rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  color: var(--p-text-muted-color);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.view-btn.is-active {
  background-color: var(--color-primary);
  border-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
}

.poster-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1rem;
}

@media (width >= 576px) {
  .poster-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

@media (width >= 992px) {
  .poster-grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

@media (width >= 1200px) {
  .poster-grid {
    grid-template-columns: repeat(6, minmax(0, 1fr));
  }
}

.catalog-card {
  position: relative;
  display: flex;
  flex-direction: column;
  border-radius: 0.85rem;
  overflow: hidden;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  transition:
    transform 0.16s ease,
    border-color 0.16s ease;
}

.catalog-card:hover {
  transform: translateY(-2px);
  border-color: var(--color-primary);
}

.catalog-poster {
  width: 100%;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  display: block;
  background-color: var(--color-background-primary);
}

.bookmark-btn {
  position: absolute;
  top: 0.55rem;
  right: 0.55rem;
  z-index: 1;
  width: 2rem;
  height: 2rem;
  border-radius: 0.45rem;
  border: 1px solid color-mix(in srgb, var(--p-surface-0) 16%, transparent);
  background-color: color-mix(in srgb, var(--p-surface-950) 76%, transparent);
  color: var(--p-surface-0);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.bookmark-btn.is-saved {
  color: var(--p-primary-400);
  border-color: var(--p-primary-400);
}

.catalog-card-footer {
  padding: 0.65rem 0.75rem 0.7rem;
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.catalog-card-title {
  margin: 0;
  font-size: 0.95rem;
  font-weight: 700;
  line-height: 1.25;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-link {
  color: var(--p-text-color);
  text-decoration: none;
}

.card-link::after {
  content: '';
  position: absolute;
  inset: 0;
}

.catalog-card-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 0.8rem;
}

.catalog-year {
  color: var(--p-text-muted-color);
}

.catalog-count {
  color: var(--color-primary);
  font-weight: 700;
}

.list-thumb {
  width: 2.5rem;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  border-radius: 0.35rem;
}

.empty-msg {
  color: var(--p-text-muted-color);
  padding: 2rem 0;
  text-align: center;
}
</style>
