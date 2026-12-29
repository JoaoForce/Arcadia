<template>
  <ContentContainer>
    <div v-if="loading" class="p-3">{{ t('general.loading') }}</div>
    <Message v-else-if="errorMsg" severity="error">{{ errorMsg }}</Message>
    <template v-else-if="detail">
      <div class="flex flex-wrap justify-content-between align-items-start gap-2 mb-3">
        <div>
          <h1 class="m-0">{{ detail.release.release_name }}</h1>
          <div class="flex flex-wrap gap-1 mt-2">
            <Tag :value="categoryLabel(detail.release.newznab_category_id)" severity="info" />
            <Tag :value="detail.release.status" :severity="detail.release.status === 'approved' ? 'success' : 'warn'" />
            <Tag v-if="detail.release.resolution" :value="detail.release.resolution" />
            <Tag v-if="detail.release.video_codec" :value="detail.release.video_codec" severity="secondary" />
            <Tag v-if="detail.release.dual_audio" :value="t('nzb.dual_audio')" severity="success" />
            <Tag v-if="detail.release.is_semantic_duplicate" :value="t('nzb.semantic_dup_badge')" severity="warn" />
          </div>
        </div>
        <div class="flex gap-2">
          <Button :label="t('nzb.download')" icon="pi pi-download" @click="handleDownload" />
          <RouterLink to="/nzb">
            <Button :label="t('nav.nzb')" icon="pi pi-arrow-left" severity="secondary" />
          </RouterLink>
        </div>
      </div>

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
      <DataTable :value="detail.files" striped-rows tableStyle="table-layout: fixed" class="mb-3">
        <Column field="position" header="#" style="width: 60px" />
        <Column :header="t('nzb.release_name')">
          <template #body="{ data }">{{ data.filename ?? data.subject }}</template>
        </Column>
        <Column :header="t('nzb.size')" style="width: 110px">
          <template #body="{ data }">{{ bytesToReadable(data.total_size_bytes) }}</template>
        </Column>
        <Column field="segment_count" :header="t('nzb.segments')" style="width: 90px" />
      </DataTable>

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
    </template>
  </ContentContainer>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, InputText, Message, Tag } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import { bytesToReadable } from '@/services/helpers'
import { useUserStore } from '@/stores/user'
import {
  categoryLabel,
  deleteNzbRelease,
  downloadNzbFile,
  getNzbDetail,
  moderateNzbRelease,
  type NzbReleaseDetail,
  type NzbReleaseStatus,
} from '@/services/api/nzbService'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const loading = ref(true)
const errorMsg = ref('')
const detail = ref<NzbReleaseDetail | null>(null)
const modReason = ref('')

const canModerate = computed(() => userStore.permissions.some((p) => String(p) === 'moderate_nzb'))

function load() {
  loading.value = true
  errorMsg.value = ''
  getNzbDetail(Number(route.params.id))
    .then((res) => {
      detail.value = res
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      loading.value = false
    })
}

function handleDownload() {
  if (!detail.value) return
  errorMsg.value = ''
  downloadNzbFile(detail.value.release.id, detail.value.release.release_name).catch((err) => {
    errorMsg.value = err instanceof Error ? err.message : t('general.error')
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

onMounted(load)
</script>
