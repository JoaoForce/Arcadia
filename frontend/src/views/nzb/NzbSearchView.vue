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

    <div class="flex flex-wrap gap-2 mb-3">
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

    <form class="surface-card p-3 border-round mb-3" @submit.prevent="runSearch(0)">
      <div class="grid align-items-end">
        <div class="col-12 md:col-4">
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
          <Select id="nzb-res" v-model="filters.resolution" :options="['2160p', '1080p', '720p', '480p']" show-clear placeholder="Any" class="w-full" />
        </div>
        <div class="col-6 md:col-2">
          <label for="nzb-codec" class="block text-sm mb-1">{{ t('nzb.codec') }}</label>
          <Select id="nzb-codec" v-model="filters.video_codec" :options="['H.265', 'H.264', 'AV1', 'VP9']" show-clear placeholder="Any" class="w-full" />
        </div>
        <div class="col-6 md:col-2 flex gap-2">
          <Button type="submit" :label="t('nzb.search')" icon="pi pi-search" class="flex-1" />
          <Button type="button" :label="t('nzb.clear')" severity="secondary" @click="clearFilters" />
        </div>
      </div>
      <div class="flex align-items-center gap-2 mt-2">
        <Checkbox v-model="dualAudioOnly" input-id="nzb-dual" binary />
        <label for="nzb-dual" class="text-sm">{{ t('nzb.dual_audio') }}</label>
      </div>
    </form>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <DataTable
      :value="results.items"
      :loading="loading"
      lazy
      paginator
      :rows="pageSize"
      :first="results.offset"
      :total-records="results.total"
      striped-rows
      tableStyle="table-layout: fixed"
      @page="onPage"
    >
      <template #empty>{{ t('nzb.empty') }}</template>
      <Column :header="t('nzb.release_name')">
        <template #body="{ data }">
          <div class="flex flex-column gap-1">
            <RouterLink :to="`/nzb/${data.id}`" class="font-semibold">{{ data.release_name }}</RouterLink>
            <div class="flex flex-wrap gap-1">
              <Tag v-if="data.resolution" :value="data.resolution" severity="info" />
              <Tag v-if="data.video_codec" :value="data.video_codec" severity="secondary" />
              <Tag v-if="data.dual_audio" :value="t('nzb.dual_audio')" severity="success" />
              <Tag v-if="data.is_semantic_duplicate" :value="t('nzb.semantic_dup_badge')" severity="warn" />
              <Tag v-if="data.parse_ambiguous" :value="t('nzb.ambiguous_badge')" severity="warn" />
              <Tag v-if="data.password_present" :value="t('nzb.password_badge')" severity="contrast" />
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
import { onMounted, reactive, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Checkbox, Column, DataTable, InputText, Message, Select, Skeleton, Tag, type DataTablePageEvent } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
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
const pageSize = 25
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

function runSearch(offset = 0) {
  loading.value = true
  errorMsg.value = ''
  searchNzbReleases({
    ...filters,
    q: filters.q?.trim() || undefined,
    dual_audio: dualAudioOnly.value ? true : undefined,
    offset,
    limit: pageSize,
  })
    .then((res) => {
      results.value = res
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      loading.value = false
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
  runSearch(0)
  getNzbStats()
    .then((s) => (stats.value = s))
    .catch(() => (stats.value = null))
    .finally(() => (statsLoading.value = false))
})
</script>
