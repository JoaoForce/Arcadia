<template>
  <ContentContainer>
    <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
      <h1 class="m-0">{{ t('nzb.anime_title') }}</h1>
      <RouterLink to="/nzb/upload">
        <Button :label="t('nzb.upload')" icon="pi pi-upload" />
      </RouterLink>
    </div>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <Tabs value="catalog">
      <TabList>
        <Tab value="catalog">{{ t('nzb.anime_catalog_tab') }}</Tab>
        <Tab value="calendar">{{ t('nzb.anime_calendar_tab') }}</Tab>
        <Tab value="watchlist">{{ t('nzb.anime_watchlist_tab') }}</Tab>
      </TabList>
      <TabPanels>
        <TabPanel value="catalog">
          <form class="flex flex-wrap gap-2 mb-3" @submit.prevent="loadAnime">
            <InputText v-model="query" :placeholder="t('nzb.search_placeholder')" class="flex-1" />
            <Select v-model="resolution" :options="['2160p', '1080p', '720p', '480p']" show-clear :placeholder="t('nzb.resolution')" />
            <Button type="submit" :label="t('nzb.search')" icon="pi pi-search" />
          </form>

          <DataTable :value="items" :loading="loading" striped-rows tableStyle="table-layout: fixed">
            <template #empty>{{ t('nzb.empty') }}</template>
            <Column :header="t('nzb.release_name')">
              <template #body="{ data }">
                <div class="flex flex-column gap-1">
                  <RouterLink :to="`/nzb/${data.id}`" class="font-semibold">{{ data.clean_title ?? data.release_name }}</RouterLink>
                  <div class="text-xs opacity-70">{{ data.release_name }}</div>
                  <div class="flex flex-wrap gap-1">
                    <Tag v-if="data.release_group" :value="data.release_group" severity="contrast" />
                    <Tag v-if="data.resolution" :value="data.resolution" severity="info" />
                    <Tag v-if="data.video_codec" :value="data.video_codec" severity="secondary" />
                    <Tag v-if="data.dual_audio" :value="t('nzb.dual_audio')" severity="success" />
                    <Tag v-if="data.episode !== null" :value="`Ep ${data.episode}`" />
                    <Tag v-else-if="data.absolute_episode !== null" :value="`Ep #${data.absolute_episode}`" />
                    <Tag v-if="data.is_batch" value="BATCH" severity="warn" />
                    <Tag v-if="data.parse_ambiguous" :value="t('nzb.ambiguous_badge')" severity="warn" />
                  </div>
                </div>
              </template>
            </Column>
            <Column :header="t('nzb.size')" style="width: 110px">
              <template #body="{ data }">{{ bytesToReadable(data.total_size_bytes) }}</template>
            </Column>
            <Column header="" style="width: 80px">
              <template #body="{ data }">
                <Button icon="pi pi-download" size="small" rounded :aria-label="t('nzb.download')" @click="handleDownload(data.id, data.release_name)" />
              </template>
            </Column>
          </DataTable>
        </TabPanel>

        <TabPanel value="calendar">
          <div class="grid">
            <div v-for="group in calendarGroups" :key="group.day" class="col-12 md:col-6">
              <div class="surface-card p-3 border-round h-full">
                <h3 class="mt-0 mb-2">{{ group.day }}</h3>
                <ul class="list-none p-0 m-0 flex flex-column gap-2">
                  <li v-for="entry in group.entries" :key="entry.id" class="flex justify-content-between align-items-center gap-2">
                    <RouterLink :to="`/nzb/${entry.id}`" class="text-sm font-medium">{{ entry.release_name }}</RouterLink>
                    <Tag v-if="entry.resolution" :value="entry.resolution" severity="info" />
                  </li>
                </ul>
              </div>
            </div>
          </div>
          <p v-if="calendarGroups.length === 0" class="opacity-70">{{ t('nzb.empty') }}</p>
        </TabPanel>

        <TabPanel value="watchlist">
          <form class="surface-card p-3 border-round mb-3 flex flex-wrap gap-2 align-items-end" @submit.prevent="addWatchlistEntry">
            <div class="flex-1" style="min-width: 14rem">
              <label for="wl-title" class="block text-sm mb-1">{{ t('nzb.clean_title') }}</label>
              <InputText id="wl-title" v-model="wlForm.title" required placeholder="Frieren" class="w-full" />
            </div>
            <div style="width: 9rem">
              <label for="wl-anilist" class="block text-sm mb-1">AniList ID</label>
              <InputText id="wl-anilist" v-model="wlForm.anilist_id" placeholder="154587" class="w-full" />
            </div>
            <div style="width: 8rem">
              <label for="wl-total" class="block text-sm mb-1">{{ t('nzb.watchlist_total') }}</label>
              <InputText id="wl-total" v-model="wlForm.total_episodes" placeholder="28" class="w-full" />
            </div>
            <Button type="submit" :label="t('nzb.save')" icon="pi pi-plus" :loading="wlSaving" />
          </form>

          <DataTable :value="watchlist" :loading="wlLoading" striped-rows tableStyle="table-layout: fixed">
            <template #empty>{{ t('nzb.empty') }}</template>
            <Column :header="t('nzb.clean_title')">
              <template #body="{ data }">
                <div class="flex align-items-center gap-2">
                  <span class="font-semibold">{{ data.title }}</span>
                  <Tag v-if="data.anilist_id" :value="`#${data.anilist_id}`" severity="secondary" />
                </div>
              </template>
            </Column>
            <Column :header="t('nzb.episode')" style="width: 140px">
              <template #body="{ data }"> {{ data.watched_episodes }}{{ data.total_episodes ? ` / ${data.total_episodes}` : '' }} </template>
            </Column>
            <Column :header="t('nzb.watchlist_matches')" style="width: 130px">
              <template #body="{ data }">
                <Tag :value="String(data.matched_releases)" :severity="data.matched_releases > 0 ? 'success' : 'secondary'" />
              </template>
            </Column>
            <Column header="" style="width: 150px">
              <template #body="{ data }">
                <div class="flex gap-2">
                  <Button label="+1" size="small" @click="incrementWatchlistEpisode(data)" />
                  <Button icon="pi pi-trash" size="small" severity="danger" outlined :aria-label="t('nzb.delete')" @click="removeWatchlistEntry(data.id)" />
                </div>
              </template>
            </Column>
          </DataTable>
        </TabPanel>
      </TabPanels>
    </Tabs>
  </ContentContainer>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, InputText, Message, Select, Tab, TabList, TabPanel, TabPanels, Tabs, Tag } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import { bytesToReadable } from '@/services/helpers'
import {
  deleteAnimeWatchlist,
  downloadNzbFile,
  listAnimeWatchlist,
  searchNzbReleases,
  upsertAnimeWatchlist,
  type NzbAnimeWatchlistRow,
  type NzbReleaseSummary,
} from '@/services/api/nzbService'

const { t } = useI18n()
const loading = ref(false)
const errorMsg = ref('')
const query = ref('')
const resolution = ref<string | undefined>(undefined)
const items = ref<NzbReleaseSummary[]>([])
const watchlist = ref<NzbAnimeWatchlistRow[]>([])
const wlLoading = ref(false)
const wlSaving = ref(false)
const wlForm = reactive({ title: '', anilist_id: '', total_episodes: '' })

const calendarGroups = computed(() => {
  const map = new Map<string, NzbReleaseSummary[]>()
  for (const item of items.value) {
    const day = item.created_at.slice(0, 10)
    const list = map.get(day) ?? []
    list.push(item)
    map.set(day, list)
  }
  return Array.from(map.entries())
    .sort((a, b) => b[0].localeCompare(a[0]))
    .map(([day, entries]) => ({ day, entries }))
})

function handleDownload(id: number, releaseName: string) {
  errorMsg.value = ''
  downloadNzbFile(id, releaseName).catch((err) => {
    errorMsg.value = err instanceof Error ? err.message : t('general.error')
  })
}

function loadAnime() {
  loading.value = true
  errorMsg.value = ''
  searchNzbReleases({
    category_id: 5070,
    q: query.value.trim() || undefined,
    resolution: resolution.value,
    limit: 50,
    offset: 0,
  })
    .then((res) => {
      items.value = res.items
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      loading.value = false
    })
}

function loadWatchlist() {
  wlLoading.value = true
  listAnimeWatchlist()
    .then((rows) => {
      watchlist.value = rows
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      wlLoading.value = false
    })
}

function addWatchlistEntry() {
  if (!wlForm.title.trim()) return
  wlSaving.value = true
  errorMsg.value = ''
  const parsedTotal = Number.parseInt(wlForm.total_episodes.trim(), 10)
  upsertAnimeWatchlist({
    title: wlForm.title.trim(),
    anilist_id: wlForm.anilist_id.trim() || null,
    total_episodes: Number.isFinite(parsedTotal) && parsedTotal > 0 ? parsedTotal : null,
  })
    .then(() => {
      wlForm.title = ''
      wlForm.anilist_id = ''
      wlForm.total_episodes = ''
      loadWatchlist()
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      wlSaving.value = false
    })
}

function incrementWatchlistEpisode(entry: NzbAnimeWatchlistRow) {
  errorMsg.value = ''
  upsertAnimeWatchlist({
    title: entry.title,
    anilist_id: entry.anilist_id,
    status: entry.status,
    watched_episodes: entry.watched_episodes + 1,
    total_episodes: entry.total_episodes,
    notify_new_releases: entry.notify_new_releases,
  })
    .then(() => loadWatchlist())
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

function removeWatchlistEntry(id: number) {
  errorMsg.value = ''
  deleteAnimeWatchlist(id)
    .then(() => loadWatchlist())
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

onMounted(() => {
  loadAnime()
  loadWatchlist()
})
</script>
