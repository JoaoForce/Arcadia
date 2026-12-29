<template>
  <div class="api-keys">
    <Message v-if="createdApiKey" severity="warn" class="created-api-key">
      <div>{{ t('user_settings.api_key_created_warning') }}</div>
      <div class="created-api-key-value">
        <code>{{ createdApiKey.value }}</code>
        <Button :label="t('general.copy')" size="small" severity="secondary" @click="copyCreatedApiKey" />
      </div>
    </Message>
    <DataTable :value="apiKeys" size="small" :loading :sortField :sortOrder @sort="onSort" tableStyle="table-layout: fixed">
      <template #empty>{{ t('user_settings.no_api_keys') }}</template>
      <Column :header="t('user_settings.api_key_name')" field="name" sortable>
        <template #body="{ data }">
          {{ data.name }}
          <div class="md:hidden muted">
            <code>••••{{ data.last_four }}</code> · {{ t('user_settings.api_key_created_at') }} <TimeAgo :date="data.created_at" /> ·
            {{ t('user_settings.api_key_last_used_at') }}
            <TimeAgo v-if="data.last_used_at" :date="data.last_used_at" /><template v-else>{{ t('user_settings.api_key_never_used') }}</template>
            <div>
              <Tag v-for="scope in data.scopes" :key="scope" :value="t(`user_settings.api_key_scope.${scope}`)" severity="secondary" class="scope" />
            </div>
          </div>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('user_settings.api_key_value')" style="width: 7em">
        <template #body="{ data }">
          <code>••••{{ data.last_four }}</code>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('user_settings.api_key_scopes')">
        <template #body="{ data }">
          <Tag v-for="scope in data.scopes" :key="scope" :value="t(`user_settings.api_key_scope.${scope}`)" severity="secondary" class="scope" />
        </template>
      </Column>
      <Column class="desktop-only" :header="t('user_settings.api_key_created_at')" field="created_at" sortable style="width: 8em">
        <template #body="{ data }"><TimeAgo :date="data.created_at" /></template>
      </Column>
      <Column class="desktop-only" :header="t('user_settings.api_key_last_used_at')" field="last_used_at" sortable style="width: 8em">
        <template #body="{ data }"
          ><TimeAgo v-if="data.last_used_at" :date="data.last_used_at" /><template v-else>{{ t('user_settings.api_key_never_used') }}</template></template
        >
      </Column>
      <Column class="desktop-only" :header="t('user_settings.api_key_limits')" style="width: 8em">
        <template #body="{ data }">{{ formatLimits(data) }}</template>
      </Column>
      <Column style="width: 6em">
        <template #body="{ data }">
          <Button
            icon="pi pi-refresh"
            size="small"
            severity="secondary"
            text
            :aria-label="t('user_settings.rotate_api_key')"
            :loading="rotatingId === data.id"
            @click="apiKeyToRotate = data"
          />
          <Button icon="pi pi-trash" size="small" severity="danger" text @click="apiKeyToDelete = data" />
        </template>
      </Column>
    </DataTable>
    <div class="creation flex-wrap">
      <InputText v-model="newApiKeyName" size="small" maxlength="30" :placeholder="t('user_settings.api_key_name')" />
      <MultiSelect
        v-model="newApiKeyScopes"
        size="small"
        :options="Object.values(APIKeyScope).map((scope) => ({ scope, label: t(`user_settings.api_key_scope.${scope}`) }))"
        optionLabel="label"
        optionValue="scope"
        :placeholder="t('user_settings.api_key_scopes')"
      />
      <InputNumber v-model="newDailySearchLimit" size="small" :min="1" :placeholder="t('user_settings.daily_search_limit')" :inputStyle="{ width: '8rem' }" />
      <InputNumber
        v-model="newDailyDownloadLimit"
        size="small"
        :min="1"
        :placeholder="t('user_settings.daily_download_limit')"
        :inputStyle="{ width: '8rem' }"
      />
      <Button
        :label="t('user_settings.create_api_key')"
        size="small"
        :disabled="newApiKeyName.length === 0 || newApiKeyScopes.length === 0"
        :loading="creating"
        @click="create"
      />
    </div>
  </div>
  <Dialog closeOnEscape modal :header="t('user_settings.rotate_api_key')" :visible="apiKeyToRotate !== null" @update:visible="apiKeyToRotate = null">
    <p>{{ t('user_settings.rotate_api_key_confirm', { name: apiKeyToRotate?.name }) }}</p>
    <template #footer>
      <Button :label="t('general.cancel')" severity="secondary" size="small" @click="apiKeyToRotate = null" />
      <Button :label="t('general.confirm')" severity="warn" size="small" :loading="rotatingId !== null" @click="apiKeyToRotate && rotateKey(apiKeyToRotate)" />
    </template>
  </Dialog>
  <Dialog closeOnEscape modal :header="t('user_settings.delete_api_key')" :visible="apiKeyToDelete !== null" @update:visible="apiKeyToDelete = null">
    <p>{{ t('user_settings.delete_api_key_confirm', { name: apiKeyToDelete?.name }) }}</p>
    <template #footer>
      <Button :label="t('general.cancel')" severity="secondary" size="small" @click="apiKeyToDelete = null" />
      <Button :label="t('general.confirm')" severity="danger" size="small" :loading="deleting" @click="deleteKey" />
    </template>
  </Dialog>
</template>
<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, Dialog, InputNumber, InputText, Message, MultiSelect, Tag } from 'primevue'
import { APIKeyScope, deleteAPIKey, getAPIKeys, OrderByDirection } from '@/services/api-schema'
import { createApiKeyWithLimits, rotateApiKey, type ApiKeyWithLimits, type CreatedApiKeyWithLimits } from '@/services/api/nzbService'
import { useSortQuery } from '@/composables/useSortQuery'
import { showToast } from '@/main'

const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(['name', 'created_at', 'last_used_at'] as const, null, OrderByDirection.Asc, 'api_keys_')

const apiKeys = ref<ApiKeyWithLimits[]>([])
const createdApiKey = ref<CreatedApiKeyWithLimits | null>(null)
const newApiKeyName = ref('')
const newApiKeyScopes = ref<APIKeyScope[]>([])
const newDailySearchLimit = ref<number | null>(null)
const newDailyDownloadLimit = ref<number | null>(null)
const loading = ref(true)
const creating = ref(false)
const rotatingId = ref<number | null>(null)
// the API key awaiting the user's confirmation, `null` when the confirmation dialog is closed
const apiKeyToDelete = ref<ApiKeyWithLimits | null>(null)
const apiKeyToRotate = ref<ApiKeyWithLimits | null>(null)
const deleting = ref(false)

function formatLimits(key: ApiKeyWithLimits): string {
  const s = key.daily_search_limit ?? '∞'
  const d = key.daily_download_limit ?? '∞'
  return `S:${s} / D:${d}`
}

onMounted(() => {
  getAPIKeys()
    .then((keys) => {
      apiKeys.value = keys
    })
    .finally(() => {
      loading.value = false
    })
})

const create = () => {
  creating.value = true
  createApiKeyWithLimits({
    name: newApiKeyName.value,
    scopes: newApiKeyScopes.value,
    daily_search_limit: newDailySearchLimit.value,
    daily_download_limit: newDailyDownloadLimit.value,
  })
    .then((created) => {
      createdApiKey.value = created
      apiKeys.value.unshift(created.api_key)
      newApiKeyName.value = ''
      newApiKeyScopes.value = []
      newDailySearchLimit.value = null
      newDailyDownloadLimit.value = null
    })
    .finally(() => {
      creating.value = false
    })
}

const rotateKey = (key: ApiKeyWithLimits) => {
  rotatingId.value = key.id
  rotateApiKey(key.id)
    .then((rotated) => {
      createdApiKey.value = rotated
      apiKeys.value = apiKeys.value.map((k) => (k.id === key.id ? rotated.api_key : k))
      apiKeyToRotate.value = null
      showToast('', t('user_settings.api_key_rotated'), 'success', 3000)
    })
    .finally(() => {
      rotatingId.value = null
    })
}

const deleteKey = () => {
  const apiKeyId = apiKeyToDelete.value?.id
  if (apiKeyId === undefined) return
  deleting.value = true
  deleteAPIKey(apiKeyId)
    .then(() => {
      apiKeys.value = apiKeys.value.filter((apiKey) => apiKey.id !== apiKeyId)
      if (createdApiKey.value?.api_key.id === apiKeyId) {
        createdApiKey.value = null
      }
      apiKeyToDelete.value = null
      showToast('', t('user_settings.api_key_deleted'), 'success', 3000)
    })
    .finally(() => {
      deleting.value = false
    })
}

const copyCreatedApiKey = () => {
  if (!createdApiKey.value) return
  navigator.clipboard.writeText(createdApiKey.value.value).then(() => {
    showToast('', t('user_settings.api_key_copied'), 'success', 3000)
  })
}
</script>
<style scoped>
.created-api-key {
  margin-bottom: 1rem;
}
.created-api-key-value {
  align-items: center;
  display: flex;
  gap: 0.5rem;
  margin-top: 0.25rem;
}
.scope {
  margin-right: 0.25rem;
}
.creation {
  align-items: center;
  display: flex;
  gap: 1rem;
  margin-top: 1rem;
}
</style>
