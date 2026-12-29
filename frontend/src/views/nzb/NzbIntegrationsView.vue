<template>
  <ContentContainer>
    <h1 class="mt-0">{{ t('nzb.integrations_title') }}</h1>

    <Message severity="info" class="mb-3">
      <div>{{ t('nzb.newznab_hint') }}</div>
      <code class="block mt-1">{{ newznabUrl }}</code>
    </Message>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <form class="surface-card p-3 border-round mb-3" @submit.prevent="saveIntegration">
      <div class="grid">
        <div class="col-12 md:col-3">
          <label for="int-slug" class="block text-sm mb-1">Slug</label>
          <InputText id="int-slug" v-model="form.slug" required placeholder="infinidysk-main" class="w-full" />
        </div>
        <div class="col-12 md:col-3">
          <label for="int-name" class="block text-sm mb-1">Name</label>
          <InputText id="int-name" v-model="form.display_name" required placeholder="InfiniDysk" class="w-full" />
        </div>
        <div class="col-12 md:col-2">
          <label for="int-kind" class="block text-sm mb-1">Kind</label>
          <Select id="int-kind" v-model="form.kind" :options="kindOptions" class="w-full" />
        </div>
        <div class="col-12 md:col-4">
          <label for="int-url" class="block text-sm mb-1">Base URL</label>
          <InputText id="int-url" v-model="form.base_url" required placeholder="https://example.invalid" class="w-full" />
        </div>
        <div class="col-12 md:col-4">
          <label for="int-secret" class="block text-sm mb-1">Secret Env Var</label>
          <InputText id="int-secret" v-model="form.secret_env_key" placeholder="ARCADIA_NZB_INTEGRATION_INFINIDYSK_KEY" class="w-full" />
        </div>
        <div class="col-6 md:col-2 flex align-items-center gap-2 pt-4">
          <Checkbox v-model="form.enabled" input-id="int-enabled" binary />
          <label for="int-enabled" class="text-sm">Enabled</label>
        </div>
        <div class="col-6 md:col-3 flex align-items-center gap-2 pt-4">
          <Checkbox v-model="form.allow_private_lan" input-id="int-lan" binary />
          <label for="int-lan" class="text-sm">Allow RFC1918 LAN</label>
        </div>
        <div class="col-12 md:col-3 flex align-items-end justify-content-end">
          <Button type="submit" :label="t('nzb.save')" icon="pi pi-save" :loading="saving" />
        </div>
      </div>
    </form>

    <DataTable :value="integrations" :loading="loading" striped-rows tableStyle="table-layout: fixed">
      <Column field="display_name" header="Name" />
      <Column field="kind" header="Kind" style="width: 120px" />
      <Column field="base_url" header="Base URL" />
      <Column field="last_health_status" :header="t('nzb.status')" style="width: 140px">
        <template #body="{ data }">
          <Tag
            :value="data.last_health_status ?? 'unknown'"
            :severity="data.last_health_status === 'healthy' ? 'success' : data.last_health_status ? 'danger' : 'secondary'"
          />
        </template>
      </Column>
      <Column header="" style="width: 220px">
        <template #body="{ data }">
          <div class="flex gap-2">
            <Button :label="t('nzb.health_check')" size="small" @click="runHealth(data.id)" />
            <Button icon="pi pi-trash" size="small" severity="danger" outlined :aria-label="t('nzb.delete')" @click="remove(data.id)" />
          </div>
        </template>
      </Column>
    </DataTable>
  </ContentContainer>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Button, Checkbox, Column, DataTable, InputText, Message, Select, Tag } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import {
  checkNzbIntegrationHealth,
  deleteNzbIntegration,
  listNzbIntegrations,
  upsertNzbIntegration,
  type NzbIntegrationRow,
  type UpsertNzbIntegrationRequest,
} from '@/services/api/nzbService'

const { t } = useI18n()
const kindOptions: NzbIntegrationRow['kind'][] = ['sabnzbd', 'nzbget', 'infinidysk', 'ether', 'aiostreams', 'nuvio', 'webhook']
const loading = ref(false)
const saving = ref(false)
const errorMsg = ref('')
const integrations = ref<NzbIntegrationRow[]>([])

const newznabUrl = computed(() => `${window.location.origin}/api/newznab?t=caps`)

const form = reactive<UpsertNzbIntegrationRequest>({
  slug: '',
  display_name: '',
  kind: 'infinidysk',
  base_url: '',
  enabled: true,
  allow_private_lan: false,
  timeout_seconds: 15,
  max_retries: 2,
  secret_env_key: '',
})

function load() {
  loading.value = true
  errorMsg.value = ''
  listNzbIntegrations()
    .then((rows) => {
      integrations.value = rows
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      loading.value = false
    })
}

function saveIntegration() {
  saving.value = true
  errorMsg.value = ''
  upsertNzbIntegration({
    ...form,
    secret_env_key: form.secret_env_key?.trim() || null,
    options: undefined,
  })
    .then(() => {
      form.slug = ''
      form.display_name = ''
      form.base_url = ''
      form.secret_env_key = ''
      load()
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      saving.value = false
    })
}

function runHealth(id: number) {
  errorMsg.value = ''
  checkNzbIntegrationHealth(id)
    .then(() => load())
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

function remove(id: number) {
  errorMsg.value = ''
  deleteNzbIntegration(id)
    .then(() => load())
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

onMounted(load)
</script>
