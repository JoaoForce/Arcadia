<template>
  <ContentContainer>
    <div v-if="loading" class="p-3 flex flex-column gap-3">
      <Skeleton height="2.5rem" width="60%" />
      <Skeleton height="7rem" />
      <Skeleton height="12rem" />
    </div>
    <Message v-else-if="errorMsg" severity="error">{{ errorMsg }}</Message>
    <template v-else-if="detail">
      <div class="flex flex-wrap justify-content-between align-items-start gap-3 mb-3">
        <div class="flex align-items-start gap-3 flex-1 min-w-0">
          <RouterLink
            v-if="detail.release.cover_url && detail.release.title_group_id"
            :to="`/title-group/${detail.release.title_group_id}?nzbId=${detail.release.id}`"
            class="detail-cover-link"
          >
            <img
              :src="detail.release.cover_url"
              :alt="detail.release.title_group_name ?? detail.release.release_name"
              class="detail-cover"
              @error="onCoverError"
            />
          </RouterLink>
          <div class="min-w-0">
            <h1 class="m-0">{{ detail.release.release_name }}</h1>
            <div v-if="detail.release.title_group_id" class="mt-1 text-sm">
              <RouterLink :to="`/title-group/${detail.release.title_group_id}?nzbId=${detail.release.id}`" class="font-semibold">
                <i class="pi pi-book mr-1" />{{ detail.release.title_group_name ?? `${t('nzb.view_title_page')} #${detail.release.title_group_id}` }}
              </RouterLink>
            </div>
            <div class="flex flex-wrap gap-1 mt-2">
              <Tag :value="categoryLabel(detail.release.newznab_category_id)" severity="info" />
              <Tag :value="detail.release.status" :severity="detail.release.status === 'approved' ? 'success' : 'warn'" />
              <Tag v-if="detail.release.resolution" :value="detail.release.resolution" />
              <Tag v-if="detail.release.video_codec" :value="detail.release.video_codec" severity="secondary" />
              <Tag v-if="detail.release.dual_audio" :value="t('nzb.dual_audio')" severity="success" />
              <Tag v-if="detail.release.is_semantic_duplicate" :value="t('nzb.semantic_dup_badge')" severity="warn" />
            </div>
          </div>
        </div>
        <div class="flex flex-wrap gap-2">
          <RouterLink v-if="detail.release.title_group_id" :to="`/title-group/${detail.release.title_group_id}?nzbId=${detail.release.id}`">
            <Button :label="t('nzb.view_title_page')" icon="pi pi-book" severity="secondary" />
          </RouterLink>
          <Button :label="t('nzb.download')" icon="pi pi-download" @click="handleDownload" />
          <template v-if="pushTargets.length > 0">
            <Select v-model="selectedPushTargetId" :options="pushTargets" option-label="display_name" option-value="id" :placeholder="t('nzb.push_target')" />
            <Button :label="t('nzb.push')" icon="pi pi-send" severity="info" :loading="pushing" :disabled="selectedPushTargetId === null" @click="handlePush" />
          </template>
          <Button v-if="canModerate" :label="t('nzb.edit_metadata')" icon="pi pi-pencil" severity="secondary" @click="openEditDialog" />
          <RouterLink to="/nzb">
            <Button :label="t('nav.nzb')" icon="pi pi-arrow-left" severity="secondary" />
          </RouterLink>
        </div>
      </div>

      <Message v-if="pushFeedback" severity="success" class="mb-3">{{ pushFeedback }}</Message>

      <div class="surface-card p-3 border-round mb-3">
        <div class="grid text-sm">
          <div class="col-6 md:col-3">
            <strong>{{ t('nzb.size') }}:</strong> {{ bytesToReadable(detail.release.total_size_bytes) }}
          </div>
          <div class="col-6 md:col-3">
            <strong>{{ t('nzb.files') }}:</strong> {{ detail.release.file_count }}
          </div>
          <div class="col-6 md:col-3">
            <strong>{{ t('nzb.segments') }}:</strong> {{ detail.release.segment_count }}
          </div>
          <div class="col-6 md:col-3">
            <strong>{{ t('nzb.grabs') }}:</strong> {{ detail.release.grab_count }}
          </div>
          <div class="col-12 md:col-6">
            <strong>{{ t('nzb.group') }}:</strong> {{ detail.release.primary_group ?? '-' }}
          </div>
          <div class="col-12 md:col-6">
            <strong>{{ t('nzb.poster') }}:</strong> {{ detail.release.poster ?? '-' }}
          </div>
          <div class="col-12">
            <strong>{{ t('nzb.sha256_binary') }}:</strong> <code>{{ detail.release.binary_sha256_hex }}</code>
          </div>
          <div class="col-12">
            <strong>{{ t('nzb.sha256_semantic') }}:</strong> <code>{{ detail.release.semantic_sha256_hex }}</code>
          </div>
        </div>
      </div>

      <div v-if="canModerate" class="surface-card p-3 border-round mb-3">
        <h3 class="mt-0">{{ t('nzb.moderate') }}</h3>
        <div class="flex flex-wrap gap-2 align-items-center">
          <InputText v-model="modReason" :placeholder="t('nzb.reason')" class="flex-1" />
          <Button :label="t('nzb.approve')" severity="success" size="small" @click="applyModeration('approved')" />
          <Button :label="t('nzb.flag_duplicate')" severity="warn" size="small" @click="applyModeration('flagged_duplicate')" />
          <Button :label="t('nzb.reject')" severity="danger" size="small" @click="applyModeration('rejected')" />
          <Button :label="t('nzb.delete')" severity="danger" outlined size="small" @click="removeRelease" />
        </div>
      </div>

      <h3>{{ t('nzb.file_list') }}</h3>
      <DataTable :value="detail.files" paginator :rows="50" striped-rows tableStyle="table-layout: fixed" class="mb-3">
        <Column field="position" header="#" style="width: 60px" />
        <Column :header="t('nzb.release_name')">
          <template #body="{ data }">{{ data.filename ?? data.subject }}</template>
        </Column>
        <Column :header="t('nzb.size')" style="width: 110px">
          <template #body="{ data }">{{ bytesToReadable(data.total_size_bytes) }}</template>
        </Column>
        <Column field="segment_count" :header="t('nzb.segments')" style="width: 90px" />
      </DataTable>

      <div v-if="detail.nfo_content" class="surface-card p-3 border-round mb-3">
        <h3 class="mt-0">{{ t('nzb.nfo') }}</h3>
        <pre class="m-0 overflow-auto text-xs p-2 border-round" style="max-height: 24rem; background: var(--color-background-secondary)">{{
          detail.nfo_content
        }}</pre>
      </div>

      <template v-if="detail.moderation_events.length > 0">
        <h3>{{ t('nzb.moderation_log') }}</h3>
        <DataTable :value="detail.moderation_events" striped-rows tableStyle="table-layout: fixed">
          <Column field="action" header="Action" />
          <Column field="actor_username" :header="t('nzb.uploaded_by')" />
          <Column field="new_status" :header="t('nzb.status')" />
          <Column field="reason" :header="t('nzb.reason')" />
          <Column field="created_at" :header="t('nzb.uploaded_at')" />
        </DataTable>
      </template>

      <Dialog v-model:visible="editDialogVisible" modal :header="t('nzb.edit_metadata')" :style="{ width: '32rem' }">
        <form class="flex flex-column gap-3" @submit.prevent="saveMetadata">
          <Message v-if="editErrorMsg" severity="error">{{ editErrorMsg }}</Message>
          <div>
            <label for="edit-clean-title" class="block text-sm mb-1">{{ t('nzb.clean_title') }}</label>
            <InputText id="edit-clean-title" v-model="editForm.clean_title" class="w-full" />
          </div>
          <div>
            <label for="edit-cat" class="block text-sm mb-1">{{ t('nzb.category') }}</label>
            <Select id="edit-cat" v-model="editForm.newznab_category_id" :options="categoryOptions" option-label="label" option-value="id" class="w-full" />
          </div>
          <div class="grid">
            <div class="col-6">
              <label for="edit-tg" class="block text-sm mb-1">{{ t('nzb.title_group_id') }}</label>
              <InputText id="edit-tg" v-model="editForm.title_group_id" class="w-full" />
            </div>
            <div class="col-6">
              <label for="edit-eg" class="block text-sm mb-1">{{ t('nzb.edition_group_id') }}</label>
              <InputText id="edit-eg" v-model="editForm.edition_group_id" class="w-full" />
            </div>
            <div class="col-4">
              <label for="edit-season" class="block text-sm mb-1">{{ t('nzb.season') }}</label>
              <InputText id="edit-season" v-model="editForm.season" class="w-full" />
            </div>
            <div class="col-4">
              <label for="edit-episode" class="block text-sm mb-1">{{ t('nzb.episode') }}</label>
              <InputText id="edit-episode" v-model="editForm.episode" class="w-full" />
            </div>
            <div class="col-4">
              <label for="edit-abs-ep" class="block text-sm mb-1">Abs Ep</label>
              <InputText id="edit-abs-ep" v-model="editForm.absolute_episode" class="w-full" />
            </div>
            <div class="col-6">
              <label for="edit-tmdb" class="block text-sm mb-1">TMDB ID</label>
              <InputText id="edit-tmdb" v-model="editForm.tmdb_id" class="w-full" />
            </div>
            <div class="col-6">
              <label for="edit-tvdb" class="block text-sm mb-1">TVDB ID</label>
              <InputText id="edit-tvdb" v-model="editForm.tvdb_id" class="w-full" />
            </div>
            <div class="col-6">
              <label for="edit-imdb" class="block text-sm mb-1">IMDb ID</label>
              <InputText id="edit-imdb" v-model="editForm.imdb_id" class="w-full" />
            </div>
            <div class="col-6">
              <label for="edit-anilist" class="block text-sm mb-1">AniList ID</label>
              <InputText id="edit-anilist" v-model="editForm.anilist_id" class="w-full" />
            </div>
          </div>
          <div class="flex justify-content-end gap-2">
            <Button type="button" :label="t('general.cancel')" severity="secondary" @click="editDialogVisible = false" />
            <Button type="submit" :label="t('nzb.save')" icon="pi pi-save" :loading="savingMeta" />
          </div>
        </form>
      </Dialog>
    </template>
  </ContentContainer>
</template>

<script setup lang="ts">
import { isAxiosError } from 'axios'
import { computed, onMounted, reactive, ref } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, Dialog, InputText, Message, Select, Skeleton, Tag } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import defaultCover from '@/assets/default_cover'
import { bytesToReadable } from '@/services/helpers'
import { useUserStore } from '@/stores/user'
import {
  NEWZNAB_CATEGORIES,
  categoryLabel,
  deleteNzbRelease,
  downloadNzbFile,
  getNzbDetail,
  listNzbPushTargets,
  moderateNzbRelease,
  pushNzbToIntegration,
  updateNzbRelease,
  type NzbPushTargetRow,
  type NzbReleaseDetail,
  type NzbReleaseStatus,
} from '@/services/api/nzbService'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const categoryOptions = [...NEWZNAB_CATEGORIES]
const loading = ref(true)
const errorMsg = ref('')
const detail = ref<NzbReleaseDetail | null>(null)
const modReason = ref('')
const pushTargets = ref<NzbPushTargetRow[]>([])
const selectedPushTargetId = ref<number | null>(null)
const pushing = ref(false)
const pushFeedback = ref('')
const editDialogVisible = ref(false)
const editErrorMsg = ref('')
const savingMeta = ref(false)

const editForm = reactive({
  clean_title: '',
  newznab_category_id: 5070,
  title_group_id: '',
  edition_group_id: '',
  season: '',
  episode: '',
  absolute_episode: '',
  tmdb_id: '',
  tvdb_id: '',
  imdb_id: '',
  anilist_id: '',
})

const canModerate = computed(() => userStore.permissions.includes('moderate_nzb'))

function onCoverError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}

function parseOptInt(raw: string): number | null {
  const trimmed = raw.trim()
  if (!trimmed) return null
  const num = Number.parseInt(trimmed, 10)
  return Number.isFinite(num) ? num : null
}

function load() {
  loading.value = true
  errorMsg.value = ''
  getNzbDetail(Number(route.params.id))
    .then((res) => {
      detail.value = res
    })
    .catch((err) => {
      errorMsg.value = isAxiosError(err) && err.response?.status === 404 ? t('error.page_not_found') : t('general.error')
    })
    .finally(() => {
      loading.value = false
    })
}

function loadPushTargets() {
  listNzbPushTargets()
    .then((targets) => {
      pushTargets.value = targets
      if (selectedPushTargetId.value === null && targets.length > 0) {
        selectedPushTargetId.value = targets[0].id
      }
    })
    .catch(() => {
      pushTargets.value = []
    })
}

function handleDownload() {
  if (!detail.value) return
  errorMsg.value = ''
  downloadNzbFile(detail.value.release.id, detail.value.release.release_name).catch((err) => {
    errorMsg.value = err instanceof Error ? err.message : t('general.error')
  })
}

function handlePush() {
  if (!detail.value || selectedPushTargetId.value === null) return
  pushing.value = true
  errorMsg.value = ''
  pushFeedback.value = ''
  pushNzbToIntegration(detail.value.release.id, selectedPushTargetId.value)
    .then(() => {
      pushFeedback.value = t('nzb.push_success')
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      pushing.value = false
    })
}

function openEditDialog() {
  if (!detail.value) return
  editErrorMsg.value = ''
  const r = detail.value.release
  editForm.clean_title = r.clean_title ?? ''
  editForm.newznab_category_id = r.newznab_category_id
  editForm.title_group_id = r.title_group_id !== null ? String(r.title_group_id) : ''
  editForm.edition_group_id = r.edition_group_id !== null ? String(r.edition_group_id) : ''
  editForm.season = r.season !== null ? String(r.season) : ''
  editForm.episode = r.episode !== null ? String(r.episode) : ''
  editForm.absolute_episode = r.absolute_episode !== null ? String(r.absolute_episode) : ''
  editForm.tmdb_id = r.tmdb_id ?? ''
  editForm.tvdb_id = r.tvdb_id ?? ''
  editForm.imdb_id = r.imdb_id ?? ''
  editForm.anilist_id = r.anilist_id ?? ''
  editDialogVisible.value = true
}

function saveMetadata() {
  if (!detail.value) return
  editErrorMsg.value = ''
  const clearFields: string[] = []
  const optText = (field: string, raw: string): string | null => {
    const trimmed = raw.trim()
    if (!trimmed) {
      clearFields.push(field)
      return null
    }
    return trimmed
  }
  const parseFieldInt = (field: string, raw: string, maxVal = 32767, minVal = 0): number | null => {
    const trimmed = raw.trim()
    if (!trimmed) {
      clearFields.push(field)
      return null
    }
    if (!/^\d+$/.test(trimmed)) {
      throw new Error(`Invalid integer for ${field}: ${trimmed}`)
    }
    const parsed = parseOptInt(trimmed)
    if (parsed === null || parsed < minVal || parsed > maxVal) {
      throw new Error(`Value out of range (${minVal}-${maxVal}) for ${field}: ${trimmed}`)
    }
    return parsed
  }
  let titleGroupId: number | null
  let editionGroupId: number | null
  let season: number | null
  let episode: number | null
  let absoluteEpisode: number | null
  try {
    titleGroupId = parseFieldInt('title_group_id', editForm.title_group_id, 2147483647, 1)
    editionGroupId = parseFieldInt('edition_group_id', editForm.edition_group_id, 2147483647, 1)
    season = parseFieldInt('season', editForm.season)
    episode = parseFieldInt('episode', editForm.episode)
    absoluteEpisode = parseFieldInt('absolute_episode', editForm.absolute_episode)
  } catch (err) {
    editErrorMsg.value = err instanceof Error ? err.message : t('general.error')
    return
  }
  savingMeta.value = true
  updateNzbRelease(detail.value.release.id, {
    clean_title: optText('clean_title', editForm.clean_title),
    newznab_category_id: editForm.newznab_category_id,
    title_group_id: titleGroupId,
    edition_group_id: editionGroupId,
    season,
    episode,
    absolute_episode: absoluteEpisode,
    tmdb_id: optText('tmdb_id', editForm.tmdb_id),
    tvdb_id: optText('tvdb_id', editForm.tvdb_id),
    imdb_id: optText('imdb_id', editForm.imdb_id),
    anilist_id: optText('anilist_id', editForm.anilist_id),
    clear_fields: clearFields,
  })
    .then(() => {
      editDialogVisible.value = false
      load()
    })
    .catch((err) => {
      editErrorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      savingMeta.value = false
    })
}

function applyModeration(status: NzbReleaseStatus) {
  if (!detail.value) return
  errorMsg.value = ''
  moderateNzbRelease(detail.value.release.id, status, modReason.value.trim() || undefined)
    .then(() => {
      modReason.value = ''
      load()
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

function removeRelease() {
  if (!detail.value) return
  errorMsg.value = ''
  deleteNzbRelease(detail.value.release.id)
    .then(() => router.push('/nzb'))
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

onMounted(() => {
  load()
  if (userStore.permissions.includes('download_nzb')) {
    loadPushTargets()
  }
})
</script>

<style scoped>
.detail-cover-link {
  flex-shrink: 0;
  width: 5.5rem;
  aspect-ratio: 2 / 3;
  display: flex;
  background-color: transparent;
}
.detail-cover {
  width: 100%;
  height: 100%;
  object-fit: cover;
  border-radius: 6px;
}
</style>
