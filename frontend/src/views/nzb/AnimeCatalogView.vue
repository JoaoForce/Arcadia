<template>
  <div class="anime-catalog-page">
    <div class="catalog-header flex flex-wrap justify-content-between align-items-end gap-2 mb-3">
      <div>
        <h1 class="catalog-heading">
          {{
            activeSection === 'mal'
              ? pt
                ? 'Top MyAnimeList — Curadoria NZB'
                : 'Top MyAnimeList — NZB Curation'
              : activeSection === 'gaps'
                ? t('nzb.completeness.gaps_heading')
                : pt
                  ? 'Catálogo de animes'
                  : 'Anime Catalog'
          }}
        </h1>
        <p class="catalog-subtitle">
          {{
            activeSection === 'mal'
              ? pt
                ? 'Rankings oficiais do MyAnimeList cruzados em tempo real com os releases NZB disponíveis na Arcadia.'
                : 'Official MyAnimeList rankings cross-referenced live with available Arcadia NZB releases.'
              : activeSection === 'gaps'
                ? t('nzb.completeness.gaps_subtitle')
                : pt
                  ? 'Explore, busque e baixe animes em NZB com qualidade e curadoria da Arcadia NZB.'
                  : 'Explore, search, and download curated anime NZBs on Arcadia NZB.'
          }}
        </p>
      </div>
      <div class="flex flex-wrap align-items-center gap-3">
        <div class="section-tablist" role="tablist" :aria-label="pt ? 'Modo do catálogo de animes' : 'Anime catalog mode'">
          <button
            id="tab-catalog-local"
            type="button"
            role="tab"
            class="section-tab-btn"
            :aria-selected="activeSection === 'catalog'"
            @click="switchSection('catalog')"
          >
            <i class="pi pi-th-large" aria-hidden="true" />
            <span>{{ pt ? 'Acervo Arcadia' : 'Arcadia Library' }}</span>
          </button>
          <button id="tab-catalog-mal" type="button" role="tab" class="section-tab-btn" :aria-selected="activeSection === 'mal'" @click="switchSection('mal')">
            <i class="pi pi-star-fill" aria-hidden="true" />
            <span>{{ pt ? 'Top MyAnimeList' : 'Top MyAnimeList' }}</span>
          </button>
          <button
            id="tab-catalog-gaps"
            type="button"
            role="tab"
            class="section-tab-btn"
            :aria-selected="activeSection === 'gaps'"
            @click="switchSection('gaps')"
          >
            <i class="pi pi-th-large" aria-hidden="true" />
            <span>{{ t('nzb.completeness.gaps_tab') }}</span>
          </button>
        </div>
        <RouterLink to="/nzb" class="all-nzbs-link text-sm">
          {{ pt ? 'Busca geral NZB (Filmes, Séries, Áudio, Livros) →' : 'All NZB categories →' }}
        </RouterLink>
      </div>
    </div>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <!-- PANEL 1: ACERVO ARCADIA -->
    <div v-if="activeSection === 'catalog'" role="tabpanel" aria-labelledby="tab-catalog-local">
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

      <div v-if="loading" class="poster-grid">
        <Skeleton v-for="idx in 12" :key="idx" height="21rem" borderRadius="14px" />
      </div>

      <p v-else-if="filteredEntries.length === 0" class="empty-msg">{{ t('nzb.no_matches') }}</p>

      <div v-else-if="viewMode === 'cards'" class="poster-grid">
        <article v-for="(entry, idx) in filteredEntries" :key="entry.key" class="catalog-card">
          <img
            :src="entry.cover || defaultCover"
            :alt="entry.title"
            class="catalog-poster"
            :fetchpriority="idx < 2 ? 'high' : undefined"
            :loading="idx < 12 ? undefined : 'lazy'"
            @error="onCoverError"
          />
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
                <div class="text-xs opacity-70">{{ formatCatalogTagsDisplay(data.tags) }}</div>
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

    <!-- PANEL 2: TOP MYANIMELIST (ESPECIAIS & RANKINGS) -->
    <div v-else-if="activeSection === 'mal'" role="tabpanel" aria-labelledby="tab-catalog-mal">
      <div class="mal-toolbar mb-3">
        <div class="mal-kind-tablist" role="tablist" :aria-label="pt ? 'Categorias do ranking MyAnimeList' : 'MyAnimeList ranking categories'">
          <button
            v-for="tab in malKindTabs"
            :key="tab.value"
            type="button"
            role="tab"
            class="mal-kind-tab"
            :aria-selected="malKind === tab.value"
            @click="selectMalKind(tab.value)"
          >
            <span>{{ tab.label }}</span>
          </button>
        </div>

        <div class="mal-toolbar-actions">
          <div class="mal-coverage-pills" role="group" :aria-label="pt ? 'Filtro de cobertura NZB' : 'NZB coverage filter'">
            <button
              v-for="opt in coverageFilterOptions"
              :key="opt.value"
              type="button"
              class="coverage-pill-btn"
              :class="{ 'is-active': malCoverageFilter === opt.value }"
              @click="malCoverageFilter = opt.value"
            >
              {{ opt.label }}
            </button>
          </div>

          <span v-if="malData" class="mal-coverage-stat"> {{ malData.covered_items }}/{{ malData.total_items }} {{ pt ? 'com NZB' : 'with NZB' }} </span>

          <a v-if="malData" :href="malData.source_url" target="_blank" rel="noopener noreferrer" class="mal-source-ext"> MyAnimeList ↗ </a>

          <Button
            v-if="canSyncCollage"
            type="button"
            size="small"
            icon="pi pi-sync"
            :loading="syncingCollage"
            :label="pt ? 'Sincronizar Coleção Oficial' : 'Sync Official Collage'"
            @click="onSyncMalCollage"
          />
        </div>
      </div>

      <Message v-if="syncedCollage" severity="success" class="mb-3">
        <div class="flex flex-wrap align-items-center gap-2">
          <span>
            {{
              pt
                ? `Coleção "${syncedCollage.collage_name}" sincronizada (${syncedCollage.total_entries} títulos, ${syncedCollage.covered_entries} com NZB).`
                : `Collage "${syncedCollage.collage_name}" synced (${syncedCollage.total_entries} titles, ${syncedCollage.covered_entries} with NZB).`
            }}
          </span>
          <RouterLink :to="`/collage/${syncedCollage.collage_id}`" class="font-bold">
            {{ pt ? 'Abrir coleção →' : 'Open collage →' }}
          </RouterLink>
        </div>
      </Message>

      <div v-if="malLoading" class="mal-rank-grid">
        <Skeleton v-for="idx in 6" :key="idx" height="11.5rem" borderRadius="14px" />
      </div>

      <p v-else-if="filteredMalItems.length === 0" class="empty-msg">
        {{ pt ? 'Nenhum título encontrado para este filtro no ranking MyAnimeList.' : 'No titles match this MyAnimeList ranking filter.' }}
      </p>

      <div v-else class="mal-rank-grid">
        <article v-for="(item, idx) in filteredMalItems" :key="item.mal_id" class="mal-rank-card">
          <div class="mal-poster-col">
            <img
              :src="item.cover_url || defaultCover"
              :alt="item.title"
              class="mal-poster-img"
              :fetchpriority="idx < 2 ? 'high' : undefined"
              :loading="idx < 6 ? undefined : 'lazy'"
              @error="onCoverError"
            />
            <span class="mal-rank-badge" :class="{ 'is-podium': item.rank <= 3 }">#{{ item.rank }}</span>
          </div>

          <div class="mal-card-body">
            <div class="mal-meta-top">
              <span v-if="item.score !== null" class="mal-score-pill">★ {{ item.score.toFixed(2) }} MAL</span>
              <span class="mal-meta-text">
                {{ ' ' }}{{ formatMalMediaType(item.media_type) }}
                <template v-if="item.year"> · {{ item.year }}</template>
                <template v-if="item.episodes"> · {{ item.episodes }} {{ item.episodes === 1 ? 'ep' : 'eps' }}</template>
                <template v-if="item.studios.length > 0"> · {{ item.studios[0] }}</template>
              </span>
              <span class="mal-ext-pills">
                <a v-if="item.anilist_id" :href="`https://anilist.co/anime/${item.anilist_id}`" target="_blank" rel="noopener noreferrer" class="mal-mini-ext">
                  AniList ↗
                </a>
                <a :href="item.mal_url" target="_blank" rel="noopener noreferrer" class="mal-mini-ext"> MAL ↗ </a>
              </span>
            </div>

            <h3 class="mal-card-title">
              <RouterLink v-if="item.title_group_id" :to="`/title-group/${item.title_group_id}`" class="mal-title-link">
                {{ item.title }}
              </RouterLink>
              <a v-else :href="item.mal_url" target="_blank" rel="noopener noreferrer" class="mal-title-link">
                {{ item.title }}
              </a>
            </h3>

            <div v-if="secondaryMalTitle(item)" class="mal-alias-line">
              {{ secondaryMalTitle(item) }}
            </div>

            <p v-if="item.synopsis" class="mal-synopsis">{{ item.synopsis }}</p>

            <div class="mal-card-bottom">
              <div class="flex flex-wrap align-items-center gap-2">
                <span v-if="item.available_nzbs > 0" class="mal-status-available">
                  <i class="pi pi-check-circle" aria-hidden="true" />
                  <span>
                    {{ formatNumber(item.available_nzbs) }}
                    {{ item.available_nzbs === 1 ? (pt ? 'NZB no catálogo' : 'NZB in catalog') : pt ? 'NZBs no catálogo' : 'NZBs in catalog' }}
                  </span>
                </span>
                <span v-else class="mal-status-missing">
                  <i class="pi pi-clock" aria-hidden="true" />
                  <span>{{ pt ? 'Faltando no acervo' : 'Missing in library' }}</span>
                </span>
                <span v-if="item.has_dual_audio" class="mal-quality-chip">Dual Áudio</span>
                <span v-if="item.has_ptbr_subs" class="mal-quality-chip">PT-BR</span>
              </div>

              <div class="mal-actions-row">
                <RouterLink
                  v-if="item.available_nzbs > 0"
                  :to="item.title_group_id ? `/title-group/${item.title_group_id}` : `/nzb?mal_id=${item.mal_id}`"
                  class="mal-btn-mint"
                >
                  {{ pt ? 'Ver NZBs' : 'View NZBs' }}
                </RouterLink>

                <button v-else type="button" class="mal-btn-outline" :disabled="busyMalId === item.mal_id" @click="onRequestMalAnime(item)">
                  {{ pt ? '+ Pedir NZB' : '+ Request NZB' }}
                </button>

                <button
                  v-if="!item.title_group_id && canImportMal"
                  type="button"
                  class="mal-btn-ghost"
                  :disabled="busyMalId === item.mal_id"
                  @click="onImportMalCard(item)"
                >
                  {{ busyMalId === item.mal_id ? '...' : pt ? 'Importar ficha' : 'Import entry' }}
                </button>

                <RouterLink v-if="canImportMal" :to="`/nzb/upload?mal=${item.mal_id}`" class="mal-btn-ghost">
                  {{ pt ? '+ Enviar NZB' : '+ Upload NZB' }}
                </RouterLink>
              </div>
            </div>
          </div>
        </article>
      </div>
    </div>

    <!-- PANEL 3: LACUNAS DO CATÁLOGO -->
    <div v-else role="tabpanel" aria-labelledby="tab-catalog-gaps">
      <div class="mal-toolbar mb-3">
        <div class="mal-coverage-pills" role="group" :aria-label="t('nzb.completeness.gaps_heading')">
          <button
            v-for="opt in gapsKindOptions"
            :key="opt.value"
            type="button"
            class="coverage-pill-btn"
            :class="{ 'is-active': gapsKind === opt.value }"
            :aria-pressed="gapsKind === opt.value"
            @click="selectGapsKind(opt.value)"
          >
            {{ opt.label }}
          </button>
        </div>

        <div class="mal-toolbar-actions">
          <form class="gaps-search-form" @submit.prevent="loadCatalogGaps()">
            <label for="gaps-search-input" class="sr-only">{{ t('nzb.completeness.gaps_search_placeholder') }}</label>
            <input
              id="gaps-search-input"
              v-model="gapsSearch"
              type="search"
              class="gaps-search-input"
              :placeholder="t('nzb.completeness.gaps_search_placeholder')"
            />
            <button type="submit" class="mal-btn-ghost">{{ t('nzb.search') }}</button>
          </form>

          <span class="mal-coverage-stat gaps-total-stat">
            {{ t('nzb.completeness.gaps_total', { count: gapsTotal }, gapsTotal) }}
          </span>
        </div>
      </div>

      <div v-if="gapsTotal > 4" class="flex align-items-center justify-content-end flex-wrap gap-2">
        <label for="gap-size">{{ t('nzb.completeness.per_page') }}</label>
        <select id="gap-size" v-model.number="gapSize" class="gaps-search-input gap-size" @change="loadCatalogGaps()">
          <option v-for="n in [4, 12, 24, 48]" :key="n" :value="n">{{ n }}</option>
        </select>
        <Button
          id="gap-prev"
          icon="pi pi-angle-left"
          :aria-label="t('nzb.completeness.previous')"
          :disabled="gapsLoading || gapOffset === 0"
          @click="loadCatalogGaps(Math.max(0, gapOffset - gapSize))"
        />
        <span aria-live="polite">{{ gapOffset + 1 }}–{{ gapOffset + gapsItems.length }} / {{ gapsTotal }}</span>
        <Button
          id="gap-next"
          icon="pi pi-angle-right"
          :aria-label="t('nzb.completeness.next')"
          :disabled="gapsLoading || gapOffset + gapSize >= gapsTotal"
          @click="loadCatalogGaps(gapOffset + gapSize)"
        />
      </div>
      <div v-if="gapsLoading" class="mal-rank-grid">
        <Skeleton v-for="idx in 6" :key="idx" height="10.5rem" borderRadius="14px" />
      </div>

      <p v-else-if="gapsItems.length === 0" class="empty-msg">
        {{ t('nzb.completeness.gaps_empty') }}
      </p>

      <div v-else class="mal-rank-grid">
        <article v-for="item in gapsItems" :key="item.title_group_id" class="mal-rank-card gap-card">
          <div class="mal-poster-col">
            <img :src="item.cover_url || defaultCover" :alt="item.title" class="mal-poster-img" loading="lazy" @error="onCoverError" />
          </div>

          <div class="mal-card-body">
            <div class="mal-meta-top">
              <span class="gap-percent-pill" :class="`is-${item.status}`"
                >{{ item.completion_percent }}% ({{ item.covered_episodes }}/{{ item.expected_episodes }})</span
              >
              <span class="mal-meta-text">
                {{ item.format_kind }}<template v-if="item.year"> · {{ item.year }}</template> · {{ item.nzb_count }}
                {{ item.nzb_count === 1 ? 'NZB' : 'NZBs' }}
              </span>
            </div>

            <h3 class="mal-card-title">
              <RouterLink :to="`/title-group/${item.title_group_id}`" class="mal-title-link">
                {{ item.title }}
              </RouterLink>
            </h3>

            <div class="gap-progress-track" aria-hidden="true">
              <div class="gap-progress-fill" :class="`is-${item.status}`" :style="{ width: `${Math.min(100, Math.max(0, item.completion_percent))}%` }" />
            </div>

            <div class="gap-codes-row">
              <span v-if="item.missing_episodes > 0" class="gap-status-chip is-missing">
                {{ t('nzb.completeness.gaps_missing_count', { count: item.missing_episodes }) }}
              </span>
              <span v-else-if="item.has_season_pack" class="gap-status-chip is-season-pack">
                {{ t('nzb.completeness.gaps_pack_only_badge') }}
              </span>

              <button
                v-for="code in item.sample_missing_codes"
                :key="code"
                type="button"
                class="gap-code-chip"
                :aria-label="t('nzb.completeness.gaps_request_code', { code })"
                @click="onRequestGapCode(item.title_group_id, code)"
              >
                {{ code }}
              </button>
            </div>

            <div class="mal-card-bottom">
              <div class="mal-actions-row">
                <RouterLink :to="`/title-group/${item.title_group_id}`" class="mal-btn-mint">
                  {{ t('nzb.completeness.gaps_view_matrix') }}
                </RouterLink>
                <RouterLink to="/nzb/upload" class="mal-btn-ghost">
                  {{ t('nzb.completeness.gaps_upload_nzb') }}
                </RouterLink>
              </div>
            </div>
          </div>
        </article>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, Message, Select, Skeleton } from 'primevue'
import defaultCover from '@/assets/default_cover'
import { formatNumber } from '@/services/helpers'
import { useUserStore } from '@/stores/user'
import { useTitleGroupStore } from '@/stores/titleGroup'
import { ContentType, OrderByDirection, TorrentSearchOrderByColumn, searchTorrents, type TitleGroupHierarchyLite } from '@/services/api-schema'
import {
  deleteAnimeWatchlist,
  getMalTopAnime,
  importMalAnime,
  listAnimeWatchlist,
  listNzbCatalogGaps,
  searchNzbReleases,
  syncMalCollage,
  upsertAnimeWatchlist,
  type ImportMalAnimeResponse,
  type MalRankingKind,
  type MalTopItem,
  type MalTopResponse,
  type NzbAnimeWatchlistRow,
  type NzbCatalogGapItem,
  type NzbCatalogGapKind,
  type NzbReleaseSummary,
  type SyncMalCollageResponse,
} from '@/services/api/nzbService'

interface CatalogCardEntry {
  key: string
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

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const titleGroupStore = useTitleGroupStore()
const pt = computed(() => locale.value === 'pt-BR')

const activeSection = ref<'catalog' | 'mal' | 'gaps'>(
  route.query.tab === 'mal' || typeof route.query.mal === 'string' ? 'mal' : route.query.tab === 'gaps' ? 'gaps' : 'catalog',
)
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

const malKind = ref<MalRankingKind>('special')
const malCoverageFilter = ref<'all' | 'available' | 'missing'>('all')
const malLoading = ref(false)
const malData = ref<MalTopResponse | null>(null)
const busyMalId = ref<number | null>(null)
const syncingCollage = ref(false)
const syncedCollage = ref<SyncMalCollageResponse | null>(null)

const gapsKind = ref<NzbCatalogGapKind>('all')
const gapsSearch = ref('')
const gapsLoading = ref(false)
const gapsLoaded = ref(false)
const gapsTotal = ref(0)
const gapsItems = ref<NzbCatalogGapItem[]>([])

const gapsKindOptions = computed<Array<{ label: string; value: NzbCatalogGapKind }>>(() => [
  { label: t('nzb.completeness.gaps_filter_all'), value: 'all' },
  { label: t('nzb.completeness.gaps_filter_missing'), value: 'missing_episode' },
  { label: t('nzb.completeness.gaps_filter_pack_only'), value: 'pack_only' },
])

const canImportMal = computed(() => userStore.permissions.includes('upload_nzb') || userStore.permissions.includes('edit_title_group'))
const canSyncCollage = computed(() => userStore.permissions.includes('moderate_nzb') || userStore.permissions.includes('edit_collage'))

const malKindTabs = computed<Array<{ label: string; value: MalRankingKind }>>(() => [
  { label: pt.value ? '★ Top Especiais' : '★ Top Specials', value: 'special' },
  { label: pt.value ? 'Top Geral' : 'Top All Anime', value: 'all' },
  { label: pt.value ? 'Séries TV' : 'TV Series', value: 'tv' },
  { label: pt.value ? 'Filmes' : 'Movies', value: 'movie' },
  { label: 'OVAs', value: 'ova' },
  { label: pt.value ? 'Mais Populares' : 'Most Popular', value: 'bypopularity' },
])

const coverageFilterOptions = computed<Array<{ label: string; value: 'all' | 'available' | 'missing' }>>(() => [
  { label: pt.value ? 'Todos' : 'All', value: 'all' },
  { label: pt.value ? 'Disponíveis' : 'Available', value: 'available' },
  { label: pt.value ? 'Faltando' : 'Missing', value: 'missing' },
])

function onCoverError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}

function cleanDisplayTitle(raw: string): string {
  return raw.replace(/\s+[—–-]\s*(1ª|2ª|3ª|\d+ª|Season\s*\d+|Temporada\s*\d+).*/i, '').trim()
}

function detectFormatLabel(tg: TitleGroupHierarchyLite, releases: NzbReleaseSummary[]): string {
  if (tg.content_type === 'movie') return 'Filme'
  const lowerTags = tg.tags.map((tag) => tag.toLowerCase())
  if (lowerTags.includes('especial') || lowerTags.includes('special') || releases.some((r) => r.special_kind?.toLowerCase() === 'special')) {
    return 'Especial'
  }
  if (lowerTags.includes('ova') || (releases.length > 0 && releases.every((r) => r.special_kind?.toUpperCase() === 'OVA'))) {
    return 'OVA'
  }
  return 'TV'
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
      tg.tags.some((tag) => ['anime', 'shounen', 'seinen', 'fantasia', 'acao', 'aventura', 'myanimelist'].includes(tag.toLowerCase())) ||
      byTg.has(tg.id) ||
      tg.content_type === 'tv_show' ||
      tg.content_type === 'movie',
  )

  for (const tg of animeTgs) {
    const releases = byTg.get(tg.id) ?? []
    const yearStr = tg.original_release_date?.slice(0, 4)
    const year = yearStr && /^\d{4}$/.test(yearStr) ? Number.parseInt(yearStr, 10) : (releases[0]?.year ?? null)
    const formatLabel = detectFormatLabel(tg, releases)
    const resolutions = Array.from(new Set(releases.map((r) => r.resolution).filter((x): x is string => Boolean(x))))
    const hasDualAudio = releases.some((r) => r.dual_audio)
    const hasPtBrAudio = releases.some((r) => r.dual_audio || r.languages.some((l) => l.toLowerCase().includes('pt')))
    const hasPtBrSubs = releases.some((r) => r.subtitle_languages.some((l) => l.toLowerCase().includes('pt')))
    const hasEngSubs = releases.some((r) => r.subtitle_languages.some((l) => l.toLowerCase().includes('en')))
    entries.push({
      key: `tg-${tg.id}`,
      titleGroupId: tg.id,
      title: cleanDisplayTitle(tg.name),
      cover: tg.covers[0] || null,
      year,
      nzbCount: releases.length,
      href: `/title-group/${tg.id}`,
      aliases: releases[0]?.title_aliases,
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
      formatLabel: first.special_kind?.toLowerCase() === 'special' ? 'Especial' : first.special_kind?.toUpperCase() || 'TV',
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

const TAG_LABELS_PT: Record<string, string> = {
  aventura: 'Aventura',
  adventure: 'Aventura',
  fantasia: 'Fantasia',
  fantasy: 'Fantasia',
  acao: 'Ação',
  action: 'Ação',
  comedia: 'Comédia',
  comedy: 'Comédia',
  drama: 'Drama',
  sobrenatural: 'Sobrenatural',
  supernatural: 'Sobrenatural',
  esporte: 'Esporte',
  sports: 'Esporte',
  misterio: 'Mistério',
  mystery: 'Mistério',
  romance: 'Romance',
  terror: 'Terror',
  horror: 'Terror',
  suspense: 'Suspense',
  thriller: 'Suspense',
  cotidiano: 'Cotidiano',
  'slice.of.life': 'Cotidiano',
  ficcao_cientifica: 'Ficção Científica',
  'sci.fi': 'Ficção Científica',
  psicologico: 'Psicológico',
  psychological: 'Psicológico',
  musica: 'Música',
  music: 'Música',
  mecha: 'Mecha',
  shounen: 'Shounen',
  seinen: 'Seinen',
  especial: 'Especial',
  special: 'Especial',
  ova: 'OVA',
  ona: 'ONA',
  filme: 'Filme',
  movie: 'Filme',
}

function canonicalGenreSlug(tag: string): string | null {
  const low = tag.trim().toLowerCase()
  if (!low || low === 'anime' || low === 'myanimelist' || low === 'anidb' || low === 'anilist') return null
  if (low.includes('.') && !TAG_LABELS_PT[low]) return null
  const mapSlug: Record<string, string> = {
    adventure: 'aventura',
    fantasy: 'fantasia',
    action: 'acao',
    comedy: 'comedia',
    supernatural: 'sobrenatural',
    sports: 'esporte',
    mystery: 'misterio',
    horror: 'terror',
    thriller: 'suspense',
    'slice.of.life': 'cotidiano',
    'sci.fi': 'ficcao_cientifica',
    psychological: 'psicologico',
    music: 'musica',
    special: 'especial',
    movie: 'filme',
  }
  const mapped = mapSlug[low] ?? low
  return mapped in TAG_LABELS_PT ? mapped : null
}

function formatCatalogTagsDisplay(tags: string[]): string {
  const labels: string[] = []
  for (const raw of tags) {
    const slug = canonicalGenreSlug(raw)
    if (!slug) continue
    const label = pt.value ? (TAG_LABELS_PT[slug] ?? TAG_LABELS_PT[raw.toLowerCase()] ?? slug) : raw
    if (!labels.includes(label)) labels.push(label)
  }
  return labels.length > 0 ? labels.join(' · ') : 'Anime'
}

const genreOptions = computed(() => {
  const prefix = pt.value ? 'Gênero' : 'Genre'
  const allLabel = pt.value ? `${prefix}: Todos` : `${prefix}: All`
  const set = new Set<string>(['aventura', 'fantasia', 'acao', 'comedia', 'drama', 'sobrenatural', 'esporte', 'misterio'])
  for (const e of catalogEntries.value) {
    for (const tag of e.tags) {
      const slug = canonicalGenreSlug(tag)
      if (slug && !['especial', 'ova', 'ona', 'filme'].includes(slug)) {
        set.add(slug)
      }
    }
  }
  return [{ label: allLabel, value: 'all' }, ...Array.from(set).map((g) => ({ label: `${prefix}: ${TAG_LABELS_PT[g] ?? g}`, value: g }))]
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
    { label: pt.value ? `${prefix}: Especial` : `${prefix}: Special`, value: 'Especial' },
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

function normalized(value: string) {
  return value.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
}
function matchesTitle(label: string, term: string) {
  const name = normalized(label)
  const q = normalized(term)
  if (name.includes(q)) return true
  if (q.length < 5 || Math.abs(name.length - q.length) > 1) return false
  const [short, long] = name.length < q.length ? [name, q] : [q, name]
  let i = 0
  while (i < short.length && short[i] === long[i]) i++
  return short.slice(i + Number(short.length === long.length)) === long.slice(i + 1)
}
const filteredEntries = computed(() =>
  catalogEntries.value.filter((e) => {
    if (
      searchTerm.value &&
      ![e.title, ...(e.aliases ?? [])].some((name) => matchesTitle(name, searchTerm.value)) &&
      !e.tags.some((t) => t.toLowerCase().includes(searchTerm.value))
    ) {
      return false
    }
    if (selectedGenre.value !== 'all' && !e.tags.some((t) => canonicalGenreSlug(t) === selectedGenre.value)) {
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

const filteredMalItems = computed<MalTopItem[]>(() => {
  const items = malData.value?.items ?? []
  return items.filter((item) => {
    if (malCoverageFilter.value === 'available' && item.available_nzbs <= 0) return false
    if (malCoverageFilter.value === 'missing' && item.available_nzbs > 0) return false
    if (searchTerm.value) {
      const candidates = [item.title, item.title_english ?? '', item.title_japanese ?? '', ...item.synonyms]
      if (!candidates.some((name) => name && matchesTitle(name, searchTerm.value))) return false
    }
    return true
  })
})

function formatMalMediaType(raw: string): string {
  if (!pt.value) return raw
  const lower = raw.toLowerCase()
  if (lower === 'special') return 'Especial'
  if (lower === 'movie') return 'Filme'
  if (lower === 'tv') return 'Série TV'
  return raw
}

function isCleanAlias(candidate: string | null | undefined, primaryTitle: string): candidate is string {
  if (!candidate) return false
  const clean = candidate.trim()
  if (!clean || clean.toLowerCase() === primaryTitle.trim().toLowerCase()) return false
  if (clean.length > 95) return false
  const words = clean.split(/\s+/).length
  if (words > 14) return false
  if (words > 8 && clean.endsWith('.')) return false
  return true
}

function secondaryMalTitle(item: MalTopItem): string {
  if (isCleanAlias(item.title_english, item.title)) return item.title_english.trim()
  if (isCleanAlias(item.title_japanese, item.title)) return item.title_japanese.trim()
  const cleanSyn = item.synonyms.find((s) => isCleanAlias(s, item.title))
  return cleanSyn ? cleanSyn.trim() : ''
}

function switchSection(section: 'catalog' | 'mal' | 'gaps') {
  activeSection.value = section
  if (section === 'mal' && !malData.value && !malLoading.value) {
    loadMalRanking()
  }
  if (section === 'gaps' && !gapsLoaded.value && !gapsLoading.value) {
    loadCatalogGaps()
  }
}

function selectGapsKind(kind: NzbCatalogGapKind) {
  gapsKind.value = kind
  loadCatalogGaps()
}

const gapSize = ref(48)
const gapOffset = ref(0)
let gapRequest = 0
let appliedSearch = ''
function loadCatalogGaps(offset = 0) {
  const current = ++gapRequest
  if (!offset) appliedSearch = gapsSearch.value.trim()
  gapsLoading.value = true
  errorMsg.value = ''
  const q = appliedSearch
  listNzbCatalogGaps({
    kind: gapsKind.value,
    q: q || undefined,
    limit: gapSize.value,
    offset,
  })
    .then((res) => {
      if (current !== gapRequest) return
      if (offset && offset >= res.total_incomplete) {
        loadCatalogGaps()
        return
      }
      gapOffset.value = offset
      gapsTotal.value = res.total_incomplete
      gapsItems.value = res.items
      gapsLoaded.value = true
    })
    .catch((err) => {
      if (current !== gapRequest) return
      gapsItems.value = []
      gapsTotal.value = 0
      gapsLoaded.value = false
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      if (current === gapRequest) gapsLoading.value = false
    })
}

function parseEpisodeCode(code: string): { season: number; episode: number } | null {
  const m = code.trim().match(/^S(\d{1,2})E(\d{1,3})$/i)
  if (!m) return null
  return {
    season: Number.parseInt(m[1], 10),
    episode: Number.parseInt(m[2], 10),
  }
}

function onRequestGapCode(titleGroupId: number, code: string) {
  const parsed = parseEpisodeCode(code)
  if (!parsed) {
    router.push(`/title-group/${titleGroupId}`)
    return
  }
  router.push({
    path: '/requests/new',
    query: {
      title_group_id: String(titleGroupId),
      season: String(parsed.season),
      episode: String(parsed.episode),
    },
  })
}

function selectMalKind(kind: MalRankingKind) {
  if (malKind.value === kind && malData.value) return
  malKind.value = kind
  syncedCollage.value = null
  loadMalRanking()
}

function loadMalRanking(forceRefresh = false) {
  malLoading.value = true
  errorMsg.value = ''
  getMalTopAnime(malKind.value, 18, forceRefresh)
    .then((res) => {
      malData.value = res
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      malLoading.value = false
    })
}

function onImportMalCard(item: MalTopItem) {
  busyMalId.value = item.mal_id
  errorMsg.value = ''
  importMalAnime(String(item.mal_id))
    .then((imported: ImportMalAnimeResponse) => {
      item.title_group_id = imported.title_group_id
      loadAll()
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      busyMalId.value = null
    })
}

function navigateToRequestForMal(tgId: number, item: MalTopItem) {
  titleGroupStore.$reset()
  titleGroupStore.id = tgId
  titleGroupStore.name = item.title
  titleGroupStore.content_type = item.media_type.toLowerCase() === 'movie' ? ContentType.Movie : ContentType.TvShow
  if (item.year) {
    titleGroupStore.original_release_date = `${item.year}-01-01`
    titleGroupStore.original_release_date_only_year_known = true
  }
  router.push('/requests/new')
}

function onRequestMalAnime(item: MalTopItem) {
  if (item.title_group_id) {
    navigateToRequestForMal(item.title_group_id, item)
    return
  }
  if (!canImportMal.value) {
    router.push('/requests/new')
    return
  }
  busyMalId.value = item.mal_id
  importMalAnime(String(item.mal_id))
    .then((imported) => {
      item.title_group_id = imported.title_group_id
      navigateToRequestForMal(imported.title_group_id, item)
    })
    .catch(() => {
      router.push('/requests/new')
    })
    .finally(() => {
      busyMalId.value = null
    })
}

function onSyncMalCollage() {
  syncingCollage.value = true
  errorMsg.value = ''
  syncMalCollage(malKind.value, 12)
    .then((res) => {
      syncedCollage.value = res
      loadMalRanking()
      loadAll()
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      syncingCollage.value = false
    })
}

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
  Promise.all([
    searchTorrents({
      page: 1,
      page_size: 100,
      title_group_include_empty_groups: true,
      order_by_column: TorrentSearchOrderByColumn.TorrentCreatedAt,
      order_by_direction: OrderByDirection.Asc,
    }).catch(() => ({ results: emptyTgs, total_items: 0, page: 1, page_size: 100 })),
    searchNzbReleases({ category_id: 5070, limit: 100, offset: 0 }),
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
  () => route.query.tab,
  (tab) => {
    if (tab === 'mal') switchSection('mal')
    else if (tab === 'gaps') switchSection('gaps')
  },
)

onMounted(() => {
  loadAll()
  loadWatchlist()
  if (activeSection.value === 'mal') {
    loadMalRanking()
  } else if (activeSection.value === 'gaps') {
    loadCatalogGaps()
  }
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

.section-tablist {
  display: flex;
  overflow-x: auto;
  border-radius: 0.65rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  padding: 0.2rem;
  gap: 0.25rem;
}

.section-tab-btn {
  position: relative;
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.45rem 0.9rem;
  border: 0;
  border-radius: 0.5rem;
  background-color: transparent;
  color: var(--p-text-muted-color);
  font-size: 0.86rem;
  font-weight: 700;
  cursor: pointer;
}

.section-tab-btn[aria-selected='true'] {
  color: var(--color-primary);
  background-color: var(--color-background-primary);
}

.section-tab-btn[aria-selected='true']::after {
  content: '';
  position: absolute;
  inset: auto 0.55rem 0.12rem;
  border-block-end: 2px solid var(--color-primary);
}

.filter-bar,
.mal-toolbar {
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

.mal-kind-tablist {
  display: flex;
  overflow-x: auto;
  gap: 0.25rem;
  scrollbar-width: thin;
}

.mal-kind-tab {
  position: relative;
  flex: none;
  padding: 0.42rem 0.8rem;
  border: 1px solid transparent;
  border-radius: 0.5rem;
  background-color: transparent;
  color: var(--p-text-muted-color);
  font-size: 0.84rem;
  font-weight: 700;
  cursor: pointer;
}

.mal-kind-tab[aria-selected='true'] {
  color: var(--color-primary);
  border-color: color-mix(in srgb, var(--color-primary) 45%, transparent);
  background-color: color-mix(in srgb, var(--color-primary) 11%, var(--color-background-primary));
}

.mal-kind-tab[aria-selected='true']::after {
  content: '';
  position: absolute;
  inset: auto 0.5rem 0.1rem;
  border-block-end: 2px solid var(--color-primary);
}

.mal-toolbar-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.mal-coverage-pills {
  display: inline-flex;
  border-radius: 0.5rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  padding: 0.15rem;
  gap: 0.25rem;
}

.coverage-pill-btn {
  padding: 0.28rem 0.65rem;
  border: 0;
  border-radius: 0.38rem;
  background-color: transparent;
  color: var(--p-text-muted-color);
  font-size: 0.78rem;
  font-weight: 700;
  cursor: pointer;
}

.coverage-pill-btn.is-active {
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
}

.mal-coverage-stat {
  font-size: 0.8rem;
  font-weight: 700;
  color: var(--color-primary);
}

.mal-source-ext {
  font-size: 0.8rem;
  font-weight: 700;
  color: var(--color-secondary);
  text-decoration: none;
}

.mal-rank-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1rem;
}

@media (width < 992px) {
  .mal-rank-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.mal-rank-card {
  display: grid;
  grid-template-columns: 7.4rem minmax(0, 1fr);
  border-radius: 0.9rem;
  overflow: hidden;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  transition: border-color 0.16s ease;
}

.mal-rank-card:hover {
  border-color: var(--color-primary);
}

@media (width < 576px) {
  .mal-rank-card {
    grid-template-columns: 5.8rem minmax(0, 1fr);
  }
}

.mal-poster-col {
  position: relative;
  background-color: var(--color-background-primary);
}

.mal-poster-img {
  width: 100%;
  height: 100%;
  min-height: 10.8rem;
  object-fit: cover;
  display: block;
}

.mal-rank-badge {
  position: absolute;
  top: 0.45rem;
  left: 0.45rem;
  padding: 0.18rem 0.48rem;
  border-radius: 0.42rem;
  background-color: color-mix(in srgb, var(--p-surface-950) 84%, transparent);
  border: 1px solid color-mix(in srgb, var(--p-surface-0) 20%, transparent);
  color: var(--p-surface-0);
  font-size: 0.78rem;
  font-weight: 800;
}

.mal-rank-badge.is-podium {
  background-color: var(--color-primary);
  border-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
}

.mal-card-body {
  padding: 0.85rem 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  min-width: 0;
}

.mal-meta-top {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.78rem;
}

.mal-score-pill {
  padding: 0.14rem 0.5rem;
  border-radius: 0.38rem;
  background-color: color-mix(in srgb, var(--p-amber-400) 18%, transparent);
  border: 1px solid color-mix(in srgb, var(--p-amber-400) 45%, transparent);
  color: var(--p-amber-400);
  font-weight: 800;
}

.mal-meta-text {
  color: var(--p-text-muted-color);
  font-weight: 600;
}

.mal-ext-pills {
  margin-inline-start: auto;
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
}

.mal-mini-ext {
  color: var(--color-secondary);
  font-size: 0.73rem;
  font-weight: 700;
  text-decoration: none;
}

.mal-mini-ext:hover {
  color: var(--color-primary);
  text-decoration: underline;
}

.mal-card-title {
  margin: 0;
  font-size: 1.02rem;
  font-weight: 800;
  line-height: 1.25;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.mal-title-link {
  color: var(--p-text-color);
  text-decoration: none;
}

.mal-title-link:hover {
  color: var(--color-primary);
}

.mal-alias-line {
  font-size: 0.78rem;
  color: var(--p-text-muted-color);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mal-synopsis {
  margin: 0.25rem 0 0;
  font-size: 0.81rem;
  line-height: 1.38;
  color: var(--p-text-muted-color);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.mal-card-bottom {
  margin-top: auto;
  padding-top: 0.45rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.mal-status-available,
.mal-status-missing {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.2rem 0.55rem;
  border-radius: 0.42rem;
  font-size: 0.76rem;
  font-weight: 700;
}

.mal-status-available {
  background-color: color-mix(in srgb, var(--color-primary) 15%, transparent);
  color: var(--color-primary);
}

.mal-status-missing {
  background-color: color-mix(in srgb, var(--p-amber-400) 14%, transparent);
  color: var(--p-amber-400);
}

.mal-quality-chip {
  padding: 0.15rem 0.45rem;
  border-radius: 0.35rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  color: var(--p-text-color);
  font-size: 0.72rem;
  font-weight: 700;
}

.mal-actions-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.mal-btn-mint,
.mal-btn-outline,
.mal-btn-ghost {
  display: inline-flex;
  align-items: center;
  padding: 0.3rem 0.68rem;
  border-radius: 0.44rem;
  font-size: 0.78rem;
  font-weight: 700;
  text-decoration: none;
  cursor: pointer;
}

.mal-btn-mint {
  border: 1px solid var(--color-primary);
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
}

.mal-btn-outline {
  border: 1px solid color-mix(in srgb, var(--color-secondary) 55%, var(--color-border));
  background-color: color-mix(in srgb, var(--color-secondary) 12%, transparent);
  color: var(--color-secondary);
}

.mal-btn-ghost {
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  color: var(--p-text-muted-color);
}

.mal-btn-ghost:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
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
  font-size: 0.92rem;
  font-weight: 700;
  line-height: 1.26;
  min-block-size: 2.35em;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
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

.gaps-search-form {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.gaps-search-input {
  min-width: 14rem;
  padding: 0.35rem 0.65rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  color: var(--p-text-color);
  font-size: 0.84rem;
}

.gap-size {
  min-width: 4rem;
}

.gaps-search-input:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

.gaps-total-stat {
  font-variant-numeric: tabular-nums;
}

.gap-percent-pill {
  padding: 0.14rem 0.5rem;
  border-radius: 999px;
  font-size: 0.76rem;
  font-weight: 800;
  font-variant-numeric: tabular-nums;
  border: 1px solid var(--color-border);
}

.gap-percent-pill.is-missing {
  background-color: color-mix(in srgb, var(--p-red-500) 14%, transparent);
  border-color: color-mix(in srgb, var(--p-red-500) 45%, transparent);
  color: var(--p-red-500);
}

.gap-percent-pill.is-season_pack {
  background-color: color-mix(in srgb, var(--p-amber-500) 16%, transparent);
  border-color: color-mix(in srgb, var(--p-amber-500) 45%, transparent);
  color: var(--p-amber-500);
}

.gap-progress-track {
  width: 100%;
  height: 0.4rem;
  border-radius: 999px;
  background-color: var(--color-background-primary);
  border: 1px solid var(--color-border);
  overflow: hidden;
  margin-top: 0.25rem;
}

.gap-progress-fill {
  height: 100%;
  border-radius: 999px;
  background-color: var(--color-primary);
}

.gap-progress-fill.is-missing {
  background-color: var(--p-red-500);
}

.gap-progress-fill.is-season_pack {
  background-color: var(--p-amber-500);
}

.gap-codes-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem;
  margin-top: 0.25rem;
}

.gap-status-chip {
  padding: 0.14rem 0.45rem;
  border-radius: 0.35rem;
  font-size: 0.72rem;
  font-weight: 700;
}

.gap-status-chip.is-missing {
  background-color: color-mix(in srgb, var(--p-red-500) 12%, transparent);
  color: var(--p-red-500);
}

.gap-status-chip.is-season-pack {
  background-color: color-mix(in srgb, var(--p-amber-500) 14%, transparent);
  color: var(--p-amber-500);
}

.gap-code-chip {
  min-height: 1.65rem;
  padding: 0.15rem 0.45rem;
  border-radius: 0.35rem;
  border: 1px solid color-mix(in srgb, var(--p-red-500) 45%, var(--color-border));
  background-color: var(--color-background-primary);
  color: var(--p-text-color);
  font-size: 0.72rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  cursor: pointer;
}

.gap-code-chip:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.gap-code-chip:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
}
</style>
