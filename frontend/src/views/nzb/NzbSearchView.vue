<template>
  <ContentContainer>
    <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
      <div>
        <h1 class="m-0">{{ t('nzb.title') }}</h1>
        <p class="m-0 text-sm opacity-75">{{ t('nzb.disclaimer') }}</p>
      </div>
      <div class="flex gap-2">
        <RouterLink to="/nzb/upload">
          <Button :label="t('nzb.upload')" icon="pi pi-upload" />
        </RouterLink>
        <RouterLink to="/nzb/history">
          <Button :label="t('nzb.history_title')" icon="pi pi-history" severity="secondary" />
        </RouterLink>
      </div>
    </div>

    <div v-if="stats" class="grid mb-3">
      <div class="col-6 md:col-3">
        <div class="surface-card p-3 border-round">
          <div class="text-sm opacity-70">{{ t('nzb.title') }}</div>
          <div class="text-2xl font-bold">{{ formatNumber(stats.total_releases) }}</div>
        </div>
      </div>
      <div class="col-6 md:col-3">
        <div class="surface-card p-3 border-round">
          <div class="text-sm opacity-70">{{ t('nav.anime') }}</div>
          <div class="text-2xl font-bold">{{ formatNumber(stats.anime_releases) }}</div>
        </div>
      </div>
      <div class="col-6 md:col-3">
        <div class="surface-card p-3 border-round">
          <div class="text-sm opacity-70">{{ t('nzb.grabs') }}</div>
          <div class="text-2xl font-bold">{{ formatNumber(stats.total_grabs) }}</div>
        </div>
      </div>
      <div class="col-6 md:col-3">
        <div class="surface-card p-3 border-round">
          <div class="text-sm opacity-70">{{ t('nzb.size') }}</div>
          <div class="text-2xl font-bold">{{ bytesToReadable(stats.total_indexed_bytes) }}</div>
        </div>
      </div>
    </div>
    <div v-else-if="statsLoading" class="grid mb-3">
      <div v-for="idx in 4" :key="idx" class="col-6 md:col-3">
        <Skeleton height="4.5rem" />
      </div>
    </div>

    <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
      <div class="flex flex-wrap gap-2">
        <Button
          v-for="preset in mediaPresets"
          :key="preset.key"
          :label="t(preset.labelKey)"
          size="small"
          :severity="filters.category_id === preset.categoryId ? 'primary' : 'secondary'"
          :outlined="filters.category_id !== preset.categoryId"
          @click="applyPreset(preset.categoryId)"
        />
      </div>
      <div class="flex gap-1">
        <Button
          icon="pi pi-th-large"
          :label="t('nzb.view_cards')"
          size="small"
          :severity="viewMode === 'cards' ? 'primary' : 'secondary'"
          :outlined="viewMode !== 'cards'"
          @click="setViewMode('cards')"
        />
        <Button
          icon="pi pi-list"
          :label="t('nzb.view_table')"
          size="small"
          :severity="viewMode === 'table' ? 'primary' : 'secondary'"
          :outlined="viewMode !== 'table'"
          @click="setViewMode('table')"
        />
      </div>
    </div>

    <form class="surface-card p-3 border-round mb-3" @submit.prevent="runSearch(0)">
      <div class="grid align-items-end">
        <div class="col-12 md:col-3">
          <label for="nzb-q" class="block text-sm mb-1">{{ t('nzb.search') }}</label>
          <InputText id="nzb-q" v-model="filters.q" :placeholder="t('nzb.search_placeholder')" class="w-full" />
        </div>
        <div class="col-6 md:col-2">
          <label for="nzb-cat" class="block text-sm mb-1">{{ t('nzb.category') }}</label>
          <Select
            id="nzb-cat"
            v-model="filters.category_id"
            :options="categoryOptions"
            option-label="label"
            option-value="id"
            :placeholder="t('nzb.all_categories')"
            show-clear
            class="w-full"
          />
        </div>
        <div class="col-6 md:col-2">
          <label for="nzb-res" class="block text-sm mb-1">{{ t('nzb.resolution') }}</label>
          <Select
            id="nzb-res"
            v-model="filters.resolution"
            :options="['2160p', '1080p', '720p', '480p']"
            show-clear
            :placeholder="t('nzb.every')"
            class="w-full"
          />
        </div>
        <div class="col-6 md:col-2">
          <label for="nzb-codec" class="block text-sm mb-1">{{ t('nzb.codec') }}</label>
          <Select
            id="nzb-codec"
            v-model="filters.video_codec"
            :options="['H.265', 'H.264', 'AV1', 'VP9']"
            show-clear
            :placeholder="t('nzb.every')"
            class="w-full"
          />
        </div>
        <div class="col-6 md:col-3 flex gap-2">
          <Button type="submit" :label="t('nzb.search')" icon="pi pi-search" class="flex-1 white-space-nowrap" />
          <Button type="button" :label="t('nzb.clear')" severity="secondary" class="white-space-nowrap" @click="clearFilters" />
        </div>
      </div>
      <div class="flex align-items-center gap-2 mt-2">
        <Checkbox v-model="dualAudioOnly" input-id="nzb-dual" binary />
        <label for="nzb-dual" class="text-sm">{{ t('nzb.dual_audio') }}</label>
      </div>
      <div class="flex flex-wrap gap-2 my-2 align-items-center">
        <Select
          v-model="filters.is_batch"
          :aria-label="t('nzb.scope')"
          :options="[
            { label: t('nzb.pack'), value: true },
            { label: t('nzb.individual'), value: false },
          ]"
          optionLabel="label"
          optionValue="value"
          showClear
          :placeholder="t('nzb.scope')"
        />
        <Checkbox binary v-model="filters.needs_review" inputId="review" /><label for="review">{{ t('nzb.review') }}</label>
        <Checkbox binary v-model="remember" inputId="remember" /><label for="remember">{{ t('nzb.save_filters') }}</label>
      </div>
      <p v-if="filters.needs_review" class="muted">{{ t('nzb.review_hint') }}</p>
      <details>
        <summary class="cursor-pointer">{{ t('nzb.advanced_search') }}</summary>
        <div class="grid mt-2">
          <label class="col-12 md:col-3">{{ t('nzb.release_team') }}<InputText v-model.trim="filters.release_group" placeholder="Sora" class="w-full" /></label>
          <label class="col-12 md:col-3">{{ t('nzb.language') }}<InputText v-model.trim="filters.language" class="w-full" /></label>
          <label class="col-6 md:col-3">{{ t('nzb.season') }}<InputNumber v-model="filters.season" :min="0" :max="32767" fluid /></label>
          <label class="col-6 md:col-3">{{ t('nzb.episode') }}<InputNumber v-model="filters.episode" :min="0" :max="32767" fluid /></label>
          <label v-for="key in ids" :key="key" class="col-6 md:col-2"
            >{{ key.split('_')[0]?.toUpperCase() }}<InputText v-model.trim="filters[key]" class="w-full"
          /></label>
        </div>
      </details>
    </form>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <template v-if="viewMode === 'cards'">
      <div v-if="loading" class="nzb-cards-grid mb-3">
        <Skeleton v-for="idx in 8" :key="idx" height="20rem" borderRadius="10px" />
      </div>
      <p v-else-if="results.items.length === 0" class="opacity-75">{{ t('nzb.no_matches') }}</p>
      <div v-else class="nzb-cards-grid mb-3">
        <article v-for="item in results.items" :key="item.id" class="nzb-cover-card surface-card border-round overflow-hidden flex flex-column">
          <RouterLink :to="item.title_group_id ? `/title-group/${item.title_group_id}?nzbId=${item.id}` : `/nzb/${item.id}`" class="nzb-card-poster-wrap">
            <img
              :src="item.cover_url || defaultCover"
              :alt="item.title_group_name || item.release_name"
              class="nzb-card-poster"
              loading="lazy"
              @error="onCoverError"
            />
            <div class="nzb-card-badges flex justify-content-between align-items-start gap-1">
              <Tag :value="categoryLabel(item.newznab_category_id)" severity="secondary" class="nzb-badge-cat" />
              <span v-if="item.resolution" class="nzb-res-pill">{{ item.resolution }}</span>
            </div>
          </RouterLink>
          <div class="p-2 flex flex-column gap-1 flex-1">
            <RouterLink
              :to="item.title_group_id ? `/title-group/${item.title_group_id}?nzbId=${item.id}` : `/nzb/${item.id}`"
              class="font-semibold text-sm line-clamp-title"
            >
              {{ item.title_group_name || item.clean_title || item.release_name }}
              <span v-if="item.year" class="opacity-70 font-normal">({{ item.year }})</span>
            </RouterLink>
            <div class="text-xs opacity-70 text-overflow-ellipsis overflow-hidden white-space-nowrap" :title="item.release_name">
              {{ item.release_name }}
            </div>
            <div class="flex flex-wrap gap-1 mt-1">
              <Tag
                v-if="item.season !== null && item.episode !== null"
                :value="`S${String(item.season).padStart(2, '0')}E${String(item.episode).padStart(2, '0')}`"
              />
              <Tag v-else-if="item.absolute_episode !== null" :value="`Ep #${item.absolute_episode}`" />
              <Tag :value="t(item.is_batch ? 'nzb.pack' : 'nzb.individual')" severity="secondary" />
              <NzbQuality :release="item" />
              <Tag v-if="item.dual_audio" :value="t('nzb.dual_audio')" severity="success" />
              <Tag v-if="item.languages.some((l) => l.toLowerCase() === 'pt-br')" value="PT-BR" severity="success" />
              <Tag v-if="item.video_codec" :value="item.video_codec" severity="secondary" />
            </div>
            <div class="flex justify-content-between align-items-center mt-auto pt-2 text-xs">
              <span>{{ bytesToReadable(item.total_size_bytes) }} · {{ item.grab_count }} grabs</span>
              <div class="flex gap-1">
                <RouterLink :to="`/nzb/${item.id}`">
                  <Button icon="pi pi-info-circle" size="small" severity="secondary" rounded text :aria-label="t('nzb.details')" />
                </RouterLink>
                <Button icon="pi pi-download" size="small" rounded :aria-label="t('nzb.download')" @click="handleDownload(item.id, item.release_name)" />
              </div>
            </div>
          </div>
        </article>
      </div>
      <Paginator v-if="results.total > pageSize" :rows="pageSize" :first="results.offset" :totalRecords="results.total" @page="(e) => runSearch(e.first)" />
    </template>

    <DataTable
      v-else
      :value="results.items"
      :loading="loading"
      lazy
      paginator
      :rows="pageSize"
      :first="results.offset"
      :total-records="results.total"
      striped-rows
      scrollable
      tableStyle="table-layout: fixed; min-width: 60rem"
      @page="onPage"
    >
      <template #empty>{{ t('nzb.no_matches') }}</template>
      <Column :header="t('nzb.release_name')">
        <template #body="{ data }">
          <div class="flex align-items-center gap-2">
            <RouterLink :to="data.title_group_id ? `/title-group/${data.title_group_id}?nzbId=${data.id}` : `/nzb/${data.id}`" class="table-thumb-link">
              <img
                :src="data.cover_url || defaultCover"
                :alt="data.title_group_name || data.release_name"
                class="table-thumb"
                loading="lazy"
                @error="onCoverError"
              />
            </RouterLink>
            <div class="flex flex-column gap-1 min-w-0">
              <div class="flex align-items-center gap-2 flex-wrap">
                <RouterLink :to="data.title_group_id ? `/title-group/${data.title_group_id}?nzbId=${data.id}` : `/nzb/${data.id}`" class="font-semibold">
                  {{ data.title_group_name || data.clean_title || data.release_name }}
                </RouterLink>
                <RouterLink :to="`/nzb/${data.id}`" class="text-xs opacity-75">[NZB #{{ data.id }}]</RouterLink>
              </div>
              <div
                v-if="(data.title_group_name || data.clean_title) && (data.title_group_name || data.clean_title) !== data.release_name"
                class="text-xs opacity-70 text-overflow-ellipsis overflow-hidden white-space-nowrap"
              >
                {{ data.release_name }}
              </div>
              <div class="flex flex-wrap gap-1">
                <Tag :value="t(data.is_batch ? 'nzb.pack' : 'nzb.individual')" severity="secondary" />
                <NzbQuality :release="data" />
                <Tag v-if="data.resolution" :value="data.resolution" severity="info" />
                <Tag v-if="data.video_codec" :value="data.video_codec" severity="secondary" />
                <Tag v-if="data.dual_audio" :value="t('nzb.dual_audio')" severity="success" />
                <Tag v-if="data.is_semantic_duplicate" :value="t('nzb.semantic_dup_badge')" severity="warn" />
                <Tag v-if="data.parse_ambiguous" :value="t('nzb.ambiguous_badge')" severity="warn" />
                <Tag v-if="data.password_present" :value="t('nzb.password_badge')" severity="contrast" />
              </div>
            </div>
          </div>
        </template>
      </Column>
      <Column :header="t('nzb.category')" style="width: 140px">
        <template #body="{ data }">{{ categoryLabel(data.newznab_category_id) }}</template>
      </Column>
      <Column :header="t('nzb.size')" style="width: 110px">
        <template #body="{ data }">{{ bytesToReadable(data.total_size_bytes) }}</template>
      </Column>
      <Column field="file_count" :header="t('nzb.files')" style="width: 80px" />
      <Column field="grab_count" :header="t('nzb.grabs')" style="width: 110px" />
      <Column field="status" :header="t('nzb.status')" style="width: 110px">
        <template #body="{ data }">
          <Tag :value="data.status" :severity="data.status === 'approved' ? 'success' : data.status === 'rejected' ? 'danger' : 'warn'" />
        </template>
      </Column>
      <Column header="" style="width: 80px">
        <template #body="{ data }">
          <Button icon="pi pi-download" size="small" rounded :aria-label="t('nzb.download')" @click="handleDownload(data.id, data.release_name)" />
        </template>
      </Column>
    </DataTable>
  </ContentContainer>
</template>

<script setup lang="ts">
import NzbQuality from './NzbQuality.vue'
import { onMounted, reactive, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Checkbox, Column, DataTable, InputNumber, InputText, Message, Paginator, Select, Skeleton, Tag, type DataTablePageEvent } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import defaultCover from '@/assets/default_cover'
import { bytesToReadable, formatNumber } from '@/services/helpers'
import {
  NEWZNAB_CATEGORIES,
  categoryLabel,
  downloadNzbFile,
  getNzbStats,
  searchNzbReleases,
  type NzbSearchQuery,
  type NzbSearchResponse,
  type NzbStatsResponse,
} from '@/services/api/nzbService'

const { t } = useI18n()
const route = useRoute()
const pageSize = 25
const viewMode = ref<'cards' | 'table'>(localStorage.getItem('arcadia_nzb_view') === 'table' ? 'table' : 'cards')
function setViewMode(mode: 'cards' | 'table') {
  viewMode.value = mode
  localStorage.setItem('arcadia_nzb_view', mode)
}

function onCoverError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}
const categoryOptions = [...NEWZNAB_CATEGORIES]
const mediaPresets: Array<{ key: string; labelKey: string; categoryId: number | undefined }> = [
  { key: 'all', labelKey: 'nzb.preset_all', categoryId: undefined },
  { key: 'anime', labelKey: 'nzb.preset_anime', categoryId: 5070 },
  { key: 'movies', labelKey: 'nzb.preset_movies', categoryId: 2000 },
  { key: 'tv', labelKey: 'nzb.preset_tv', categoryId: 5000 },
  { key: 'audio', labelKey: 'nzb.preset_audio', categoryId: 3000 },
  { key: 'books', labelKey: 'nzb.preset_books', categoryId: 7000 },
]
const loading = ref(false)
const statsLoading = ref(true)
const errorMsg = ref('')
const dualAudioOnly = ref(false)
const stats = ref<NzbStatsResponse | null>(null)
const results = ref<NzbSearchResponse>({ total: 0, offset: 0, limit: pageSize, items: [] })

const filters = reactive<NzbSearchQuery>({
  q: '',
  category_id: undefined,
  resolution: undefined,
  video_codec: undefined,
})

const ids: Array<'anidb_id' | 'anilist_id' | 'mal_id' | 'imdb_id' | 'tvdb_id' | 'tmdb_id'> = [
  'anidb_id',
  'anilist_id',
  'mal_id',
  'imdb_id',
  'tvdb_id',
  'tmdb_id',
]
const prefKey = 'arcadia_nzb_preferences'
const remember = ref(false)
try {
  const stored = JSON.parse(localStorage.getItem(prefKey) ?? 'null')
  if (stored) {
    for (const key of ['resolution', 'video_codec', 'release_group', 'language'] as const) {
      if (typeof stored[key] === 'string') filters[key] = stored[key]
    }
    dualAudioOnly.value = stored.dual_audio === true
    remember.value = true
  }
} catch {
  localStorage.removeItem(prefKey)
}
watch(remember, (enabled) => {
  if (!enabled) localStorage.removeItem(prefKey)
})
let searchVersion = 0
function runSearch(offset = 0) {
  const version = ++searchVersion
  const { resolution, video_codec, release_group, language } = filters
  if (remember.value && !filters.needs_review)
    localStorage.setItem(prefKey, JSON.stringify({ resolution, video_codec, release_group, language, dual_audio: dualAudioOnly.value }))

  loading.value = true
  errorMsg.value = ''
  searchNzbReleases({
    ...Object.fromEntries(Object.entries(filters).filter(([, v]) => v !== null && v !== undefined && v !== '')),
    q: filters.q?.trim() || undefined,
    dual_audio: dualAudioOnly.value ? true : undefined,
    offset,
    limit: pageSize,
  })
    .then((res) => {
      if (version === searchVersion) results.value = res
    })
    .catch((err) => {
      if (version !== searchVersion) return
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      if (version === searchVersion) loading.value = false
    })
}

function handleDownload(id: number, releaseName: string) {
  errorMsg.value = ''
  downloadNzbFile(id, releaseName).catch((err) => {
    errorMsg.value = err instanceof Error ? err.message : t('general.error')
  })
}

function applyPreset(categoryId: number | undefined) {
  filters.category_id = categoryId
  runSearch(0)
}

function clearFilters() {
  for (const key of Object.keys(filters)) Reflect.deleteProperty(filters, key)
  remember.value = false
  localStorage.removeItem(prefKey)
  filters.q = ''
  filters.category_id = undefined
  filters.resolution = undefined
  filters.video_codec = undefined
  dualAudioOnly.value = false
  void runSearch(0)
}

function onPage(event: DataTablePageEvent) {
  void runSearch(event.first)
}

onMounted(() => {
  if (route.query.review === '1') {
    for (const key of Object.keys(filters)) Reflect.deleteProperty(filters, key)
    filters.needs_review = true
    dualAudioOnly.value = false
  }

  if (typeof route.query.q === 'string' && route.query.q.trim()) {
    filters.q = route.query.q.trim()
  }
  for (const idKey of ids) {
    const val = route.query[idKey]
    if (typeof val === 'string' && val.trim()) {
      filters[idKey] = val.trim()
    }
  }
  runSearch(0)
  getNzbStats()
    .then((s) => (stats.value = s))
    .catch(() => (stats.value = null))
    .finally(() => (statsLoading.value = false))
})

watch(
  () => route.query.q,
  (nextQ) => {
    const qStr = typeof nextQ === 'string' ? nextQ.trim() : ''
    if (qStr !== (filters.q ?? '')) {
      filters.q = qStr
      runSearch(0)
    }
  },
)
</script>

<style scoped>
.nzb-cards-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
  gap: 1rem;
}
.nzb-cover-card {
  border: 1px solid var(--color-border);
}
.nzb-card-poster-wrap {
  position: relative;
  display: block;
  aspect-ratio: 2 / 3;
  background-color: var(--color-background-secondary);
}
.nzb-card-poster {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.nzb-card-badges {
  position: absolute;
  top: 0.4rem;
  left: 0.4rem;
  right: 0.4rem;
}
.nzb-badge-cat {
  min-inline-size: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.nzb-res-pill {
  flex-shrink: 0;
  padding: 0.2rem 0.5rem;
  border-radius: 0.38rem;
  border: 1px solid color-mix(in srgb, var(--color-primary) 55%, transparent);
  background-color: color-mix(in srgb, var(--p-surface-950) 84%, transparent);
  color: var(--color-primary);
  font-size: 0.75rem;
  font-weight: 700;
  line-height: 1.2;
  white-space: nowrap;
}
.line-clamp-title {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.table-thumb-link {
  flex-shrink: 0;
  width: 2.4rem;
  aspect-ratio: 2 / 3;
  display: flex;
  background-color: transparent;
}
.table-thumb {
  width: 100%;
  height: 100%;
  object-fit: cover;
  border-radius: 4px;
}
</style>
