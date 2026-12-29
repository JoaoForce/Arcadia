<template>
  <ContentContainer>
    <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
      <div>
        <h1 class="m-0">{{ t('nzb.history_title') }}</h1>
        <p class="m-0 text-sm opacity-75">{{ t('nzb.disclaimer') }}</p>
      </div>
      <RouterLink to="/nzb">
        <Button :label="t('nav.nzb')" icon="pi pi-arrow-left" severity="secondary" />
      </RouterLink>
    </div>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <Tabs value="uploads">
      <TabList>
        <Tab value="uploads">{{ t('nzb.uploads_tab') }}</Tab>
        <Tab value="downloads">{{ t('nzb.downloads_tab') }}</Tab>
      </TabList>
      <TabPanels>
        <TabPanel value="uploads">
          <DataTable :value="uploads" :loading="loading" striped-rows tableStyle="table-layout: fixed">
            <template #empty>{{ t('nzb.empty') }}</template>
            <Column :header="t('nzb.release_name')">
              <template #body="{ data }">
                <RouterLink :to="`/nzb/${data.id}`">{{ data.release_name }}</RouterLink>
              </template>
            </Column>
            <Column :header="t('nzb.category')" style="width: 140px">
              <template #body="{ data }">{{ categoryLabel(data.newznab_category_id) }}</template>
            </Column>
            <Column :header="t('nzb.size')" style="width: 110px">
              <template #body="{ data }">{{ bytesToReadable(data.total_size_bytes) }}</template>
            </Column>
            <Column field="grab_count" :header="t('nzb.grabs')" style="width: 110px" />
            <Column field="status" :header="t('nzb.status')" style="width: 120px" />
          </DataTable>
        </TabPanel>

        <TabPanel value="downloads">
          <DataTable :value="downloads" :loading="loading" striped-rows tableStyle="table-layout: fixed">
            <template #empty>{{ t('nzb.empty') }}</template>
            <Column :header="t('nzb.release_name')">
              <template #body="{ data }">
                <RouterLink :to="`/nzb/${data.nzb_release_id}`">{{ data.release_name }}</RouterLink>
              </template>
            </Column>
            <Column :header="t('nzb.category')" style="width: 140px">
              <template #body="{ data }">{{ categoryLabel(data.newznab_category_id) }}</template>
            </Column>
            <Column field="source" header="Source" style="width: 120px" />
            <Column field="downloaded_at" :header="t('nzb.uploaded_at')" style="width: 200px" />
          </DataTable>
        </TabPanel>
      </TabPanels>
    </Tabs>
  </ContentContainer>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, Message, Tab, TabList, TabPanel, TabPanels, Tabs } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import { bytesToReadable } from '@/services/helpers'
import { categoryLabel, getNzbDownloadHistory, getNzbUploadHistory, type NzbDownloadHistoryRow, type NzbReleaseSummary } from '@/services/api/nzbService'

const { t } = useI18n()
const loading = ref(true)
const errorMsg = ref('')
const uploads = ref<NzbReleaseSummary[]>([])
const downloads = ref<NzbDownloadHistoryRow[]>([])

onMounted(() => {
  Promise.all([getNzbUploadHistory(50, 0), getNzbDownloadHistory(50, 0)])
    .then(([u, d]) => {
      uploads.value = u
      downloads.value = d
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      loading.value = false
    })
})
</script>
