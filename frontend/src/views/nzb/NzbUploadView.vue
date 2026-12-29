<template>
  <ContentContainer>
    <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
      <h1 class="m-0">{{ t('nzb.upload') }}</h1>
      <RouterLink to="/nzb">
        <Button :label="t('nav.nzb')" icon="pi pi-arrow-left" severity="secondary" />
      </RouterLink>
    </div>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <Tabs value="single">
      <TabList>
        <Tab value="single">{{ t('nzb.upload') }}</Tab>
        <Tab value="batch">{{ t('nzb.batch_import') }}</Tab>
      </TabList>
      <TabPanels>
        <TabPanel value="single">
          <form class="flex flex-column gap-3 max-w-30rem" @submit.prevent="submitSingle">
            <div>
              <label for="single-file" class="block text-sm mb-1">.nzb / .nzb.gz</label>
              <input id="single-file" type="file" accept=".nzb,.gz" required @change="onSingleFile" />
            </div>
            <div>
              <label for="single-nfo" class="block text-sm mb-1">{{ t('nzb.nfo_optional') }}</label>
              <input id="single-nfo" type="file" accept=".nfo,.txt" @change="onSingleNfo" />
            </div>
            <div>
              <label for="single-name" class="block text-sm mb-1">{{ t('nzb.release_name') }}</label>
              <InputText id="single-name" v-model="single.release_name" class="w-full" />
            </div>
            <div>
              <label for="single-cat" class="block text-sm mb-1">{{ t('nzb.category') }}</label>
              <Select id="single-cat" v-model="single.category_id" :options="categoryOptions" option-label="label" option-value="id" class="w-full" />
            </div>
            <div class="grid">
              <div class="col-6">
                <label for="single-anilist" class="block text-sm mb-1">AniList ID / URL</label>
                <InputText id="single-anilist" v-model="single.anilist_id" placeholder="154587" class="w-full" />
              </div>
              <div class="col-6">
                <label for="single-tmdb" class="block text-sm mb-1">TMDB ID / URL</label>
                <InputText id="single-tmdb" v-model="single.tmdb_id" placeholder="tv/209867" class="w-full" />
              </div>
              <div class="col-6">
                <label for="single-tvdb" class="block text-sm mb-1">TVDB ID</label>
                <InputText id="single-tvdb" v-model="single.tvdb_id" class="w-full" />
              </div>
              <div class="col-6">
                <label for="single-imdb" class="block text-sm mb-1">IMDb ID</label>
                <InputText id="single-imdb" v-model="single.imdb_id" class="w-full" />
              </div>
            </div>
            <Button type="submit" :label="t('nzb.upload')" icon="pi pi-upload" :loading="submitting" />
          </form>
        </TabPanel>

        <TabPanel value="batch">
          <form class="flex flex-column gap-3 max-w-30rem" @submit.prevent="submitBatch">
            <div>
              <label for="batch-files" class="block text-sm mb-1">.nzb / .nzb.gz (multiple)</label>
              <input id="batch-files" type="file" accept=".nzb,.gz" multiple required @change="onBatchFiles" />
            </div>
            <div>
              <label for="batch-cat" class="block text-sm mb-1">{{ t('nzb.category') }}</label>
              <Select id="batch-cat" v-model="batchCategory" :options="categoryOptions" option-label="label" option-value="id" class="w-full" />
            </div>
            <Button type="submit" :label="t('nzb.batch_import')" icon="pi pi-cloud-upload" :loading="submitting" />
          </form>

          <Message v-if="batchResult" severity="info" class="mt-3">
            Job #{{ batchResult.id }} — {{ batchResult.status }} ({{ batchResult.succeeded_items }} OK, {{ batchResult.duplicate_items }} duplicates,
            {{ batchResult.failed_items }} failed)
          </Message>
        </TabPanel>
      </TabPanels>
    </Tabs>
  </ContentContainer>
</template>

<script setup lang="ts">
import { reactive, ref } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, InputText, Message, Select, Tab, TabList, TabPanel, TabPanels, Tabs } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import { NEWZNAB_CATEGORIES, batchImportNzbs, uploadSingleNzb, type NzbImportJobRow } from '@/services/api/nzbService'

const { t } = useI18n()
const router = useRouter()
const categoryOptions = [...NEWZNAB_CATEGORIES]
const submitting = ref(false)
const errorMsg = ref('')
const singleFile = ref<File | null>(null)
const singleNfo = ref<File | null>(null)
const batchFiles = ref<File[]>([])
const batchCategory = ref<number>(5070)
const batchResult = ref<NzbImportJobRow | null>(null)

const single = reactive({
  release_name: '',
  category_id: 5070,
  anilist_id: '',
  tmdb_id: '',
  tvdb_id: '',
  imdb_id: '',
})

function onSingleFile(event: Event) {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    singleFile.value = input.files?.[0] ?? null
  }
}

function onSingleNfo(event: Event) {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    singleNfo.value = input.files?.[0] ?? null
  }
}

function onBatchFiles(event: Event) {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    batchFiles.value = input.files ? Array.from(input.files) : []
  }
}

function submitSingle() {
  if (!singleFile.value) return
  submitting.value = true
  errorMsg.value = ''
  const form = new FormData()
  form.append('nzb_file', singleFile.value)
  if (singleNfo.value) form.append('nfo_file', singleNfo.value)
  if (single.release_name.trim()) form.append('release_name', single.release_name.trim())
  form.append('category_id', String(single.category_id))
  if (single.anilist_id.trim()) form.append('anilist_id', single.anilist_id.trim())
  if (single.tmdb_id.trim()) form.append('tmdb_id', single.tmdb_id.trim())
  if (single.tvdb_id.trim()) form.append('tvdb_id', single.tvdb_id.trim())
  if (single.imdb_id.trim()) form.append('imdb_id', single.imdb_id.trim())
  uploadSingleNzb(form)
    .then((created) => router.push(`/nzb/${created.id}`))
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      submitting.value = false
    })
}

function submitBatch() {
  if (batchFiles.value.length === 0) return
  submitting.value = true
  errorMsg.value = ''
  batchResult.value = null
  const form = new FormData()
  for (const f of batchFiles.value) {
    form.append('nzb_files', f)
  }
  form.append('category_id', String(batchCategory.value))
  batchImportNzbs(form)
    .then((res) => {
      batchResult.value = res
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      submitting.value = false
    })
}
</script>
