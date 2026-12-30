<template>
  <div class="integrations-page flex flex-column gap-4">
    <header class="int-hero-bar">
      <div>
        <h1 class="int-mint-heading">{{ pt ? 'Integrações Usenet & API Newznab' : 'Usenet Integrations & Newznab API' }}</h1>
        <p class="int-subtitle">
          {{
            pt
              ? 'Conecte Prowlarr, Sonarr, Radarr, SABnzbd, NZBGet, NZBHydra2, AIOStreams e Nuvio ao indexador Arcadia NZB.'
              : 'Connect Prowlarr, Sonarr, Radarr, SABnzbd, NZBGet, NZBHydra2, AIOStreams, and Nuvio to Arcadia NZB.'
          }}
        </p>
      </div>
      <div class="flex flex-wrap gap-2">
        <a :href="capsUrl" target="_blank" rel="noopener noreferrer" class="int-btn">
          <i class="pi pi-code" aria-hidden="true" />
          <span>{{ pt ? 'Ver XML Capabilities' : 'View XML Caps' }}</span>
        </a>
        <RouterLink to="/wiki/article/2" class="int-btn">
          <i class="pi pi-book" aria-hidden="true" />
          <span>{{ pt ? 'Guia na Wiki' : 'Wiki Guide' }}</span>
        </RouterLink>
      </div>
    </header>

    <Message v-if="errorMsg" severity="error">{{ errorMsg }}</Message>

    <!-- TOP 2-COLUMN HUB: NEWZNAB ENDPOINTS + USER API KEYS -->
    <div class="hub-grid">
      <section class="int-card">
        <div class="card-title-row">
          <h2 class="card-mint-title">{{ pt ? 'Dados do Indexador (Newznab)' : 'Indexer Connection (Newznab)' }}</h2>
          <span class="protocol-badge">Newznab v1.2 / RSS</span>
        </div>
        <p class="card-desc">
          {{
            pt
              ? 'Utilize estes parâmetros em qualquer cliente compatível com Generic Newznab (*arr, Prowlarr, NZBHydra2).'
              : 'Use these parameters in any Generic Newznab compatible client (*arr, Prowlarr, NZBHydra2).'
          }}
        </p>

        <div class="param-list">
          <div class="param-row">
            <div class="param-meta">
              <span class="param-label">{{ pt ? 'URL do Servidor (Host)' : 'Server URL (Host)' }}</span>
              <code class="param-code">{{ originUrl }}</code>
            </div>
            <button type="button" class="copy-mini-btn" @click="copyValue(originUrl)">
              <i class="pi pi-copy" aria-hidden="true" />
              <span>{{ t('general.copy') }}</span>
            </button>
          </div>

          <div class="param-row">
            <div class="param-meta">
              <span class="param-label">API Path</span>
              <code class="param-code">/api/newznab</code>
            </div>
            <button type="button" class="copy-mini-btn" @click="copyValue('/api/newznab')">
              <i class="pi pi-copy" aria-hidden="true" />
              <span>{{ t('general.copy') }}</span>
            </button>
          </div>

          <div class="param-row">
            <div class="param-meta">
              <span class="param-label">{{ pt ? 'Endpoint Newznab Completo' : 'Full Newznab Endpoint' }}</span>
              <code class="param-code">{{ newznabBaseUrl }}</code>
            </div>
            <button type="button" class="copy-mini-btn" @click="copyValue(newznabBaseUrl)">
              <i class="pi pi-copy" aria-hidden="true" />
              <span>{{ t('general.copy') }}</span>
            </button>
          </div>

          <div class="param-row">
            <div class="param-meta">
              <span class="param-label">{{ pt ? 'Feed RSS de Animes (cat=5070)' : 'Anime RSS Feed (cat=5070)' }}</span>
              <code class="param-code">{{ animeRssTemplate }}</code>
            </div>
            <button type="button" class="copy-mini-btn" @click="copyValue(animeRssTemplate)">
              <i class="pi pi-copy" aria-hidden="true" />
              <span>{{ t('general.copy') }}</span>
            </button>
          </div>
        </div>
      </section>

      <section class="int-card">
        <div class="card-title-row">
          <h2 class="card-mint-title">{{ pt ? 'Sua Chave de API (API Key)' : 'Your Newznab API Key' }}</h2>
          <button type="button" class="int-btn is-mint" :disabled="creatingQuickKey" @click="generateQuickNewznabKey">
            <i :class="creatingQuickKey ? 'pi pi-spin pi-spinner' : 'pi pi-plus'" aria-hidden="true" />
            <span>{{ pt ? 'Gerar chave Newznab' : 'Generate Newznab key' }}</span>
          </button>
        </div>
        <p class="card-desc">
          {{
            pt
              ? 'Chaves individuais com escopo NZB, suporte a rotação imediata e limites diários configuráveis.'
              : 'Per-user keys scoped to NZB with instant rotation and configurable daily quotas.'
          }}
        </p>

        <div v-if="freshKeyValue" class="fresh-key-banner">
          <div class="fresh-key-label">{{ pt ? 'Nova chave gerada (visível apenas agora):' : 'New API key (shown once):' }}</div>
          <div class="fresh-key-row">
            <code class="fresh-key-code">{{ freshKeyValue }}</code>
            <button type="button" class="int-btn is-mint" @click="copyValue(freshKeyValue)">
              <i class="pi pi-copy" aria-hidden="true" />
              <span>{{ t('general.copy') }}</span>
            </button>
          </div>
        </div>

        <div v-if="apiKeysLoading" class="py-3 text-sm opacity-70">{{ t('general.loading') }}</div>
        <div v-else-if="nzbApiKeys.length === 0" class="empty-keys-box">
          {{ pt ? 'Nenhuma chave Newznab ativa. Clique em "Gerar chave Newznab" acima para criar sua chave.' : 'No active Newznab key yet.' }}
        </div>
        <div v-else class="keys-mini-list">
          <div v-for="k in nzbApiKeys.slice(0, 4)" :key="k.id" class="key-mini-row">
            <div>
              <div class="key-mini-name">{{ k.name }}</div>
              <div class="key-mini-sub">
                <code>••••{{ k.last_four }}</code>
                <span>·</span>
                <span>{{ pt ? 'Buscas/dia:' : 'Search/day:' }} {{ k.daily_search_limit ?? '∞' }}</span>
                <span>·</span>
                <span>{{ pt ? 'Downloads/dia:' : 'Grabs/day:' }} {{ k.daily_download_limit ?? '∞' }}</span>
              </div>
            </div>
            <span class="key-active-pill">{{ pt ? 'Ativa' : 'Active' }}</span>
          </div>
        </div>

        <div class="mt-3 flex flex-wrap justify-content-between align-items-center gap-2">
          <span class="text-xs opacity-70">
            {{
              pt
                ? `${pushTargets.length} cliente(s) de download conectados para envio 1-clique.`
                : `${pushTargets.length} download client(s) enabled for 1-click push.`
            }}
          </span>
          <button type="button" class="int-btn" @click="apiKeysDialogVisible = true">
            <i class="pi pi-cog" aria-hidden="true" />
            <span>{{ pt ? 'Rotacionar / Limites' : 'Rotate / Limits' }}</span>
          </button>
        </div>
      </section>
    </div>

    <!-- APP GUIDES GRID -->
    <section class="int-card">
      <h2 class="card-mint-title">{{ pt ? 'Como configurar nos seus aplicativos' : 'Client Setup Guides' }}</h2>
      <div class="guides-grid mt-3">
        <article class="guide-box">
          <div class="guide-head">
            <span class="guide-name">Prowlarr &amp; NZBHydra2</span>
            <span class="guide-tag">{{ pt ? 'Recomendado' : 'Recommended' }}</span>
          </div>
          <p class="guide-text">
            {{
              pt
                ? 'Adicione como "Generic Newznab", informe a URL do Servidor, API Path "/api/newznab" e sua API Key. Sincroniza automaticamente com toda a stack *arr.'
                : 'Add as "Generic Newznab" with Server URL, API Path "/api/newznab", and your API Key.'
            }}
          </p>
        </article>

        <article class="guide-box">
          <div class="guide-head">
            <span class="guide-name">Sonarr &amp; Radarr</span>
            <span class="guide-tag">Anime 5070</span>
          </div>
          <p class="guide-text">
            {{
              pt
                ? 'Em Settings → Indexers → Newznab Custom: habilite Anime Categories "5070" no Sonarr (e "5040, 5045" para séries; "2040, 2045" no Radarr).'
                : 'Under Settings → Indexers → Newznab Custom: set Anime Categories to 5070 (TV 5040/5045, Movies 2040/2045).'
            }}
          </p>
        </article>

        <article class="guide-box">
          <div class="guide-head">
            <span class="guide-name">SABnzbd &amp; NZBGet</span>
            <span class="guide-tag">Push &amp; RSS</span>
          </div>
          <p class="guide-text">
            {{
              pt
                ? 'Baixe o .nzb diretamente, assine o Feed RSS cat=5070 ou use o botão "Enviar ao SABnzbd" na tela de episódios para enfileirar em 1 clique.'
                : 'Download .nzb files, subscribe via RSS, or use the 1-click "Send to SABnzbd" button on episode pages.'
            }}
          </p>
        </article>

        <article class="guide-box">
          <div class="guide-head">
            <span class="guide-name">AIOStreams, Nuvio &amp; Ether</span>
            <span class="guide-tag">Newznab XML</span>
          </div>
          <p class="guide-text">
            {{
              pt
                ? 'Compatível com consultas por texto, season/ep, IMDb, TMDB e TVDB via "/api/newznab" para resolução direta em plataformas de mídia.'
                : 'Supports text, season/ep, IMDb, TMDB, and TVDB queries over "/api/newznab".'
            }}
          </p>
        </article>
      </div>
    </section>

    <!-- NEWZNAB CATEGORIES REFERENCE -->
    <section class="int-card">
      <h2 class="card-mint-title">{{ pt ? 'Categorias Newznab Suportadas' : 'Supported Newznab Categories' }}</h2>
      <div class="cat-chips-grid mt-2">
        <div v-for="cat in categories" :key="cat.id" class="cat-chip" :class="{ 'is-anime': cat.id === 5070 }">
          <code class="cat-code">{{ cat.id }}</code>
          <span class="cat-name">{{ cat.label }}</span>
        </div>
      </div>
    </section>

    <!-- ADMIN ONLY: SERVER PUSH TARGETS & WEBHOOKS -->
    <section v-if="canManageIntegrations" class="int-card">
      <div class="card-title-row mb-2">
        <div>
          <h2 class="card-mint-title m-0">{{ pt ? 'Clientes de Envio Direto & Webhooks (Administração)' : 'Server Push Clients & Webhooks (Admin)' }}</h2>
          <p class="card-desc m-0">
            {{
              pt
                ? 'Configure destinos SABnzbd, NZBGet, InfiniDysk e Webhooks acionados pelo servidor (protegidos contra SSRF).'
                : 'Configure server-side SABnzbd, NZBGet, InfiniDysk, and Webhook targets (SSRF-protected).'
            }}
          </p>
        </div>
        <div class="preset-pills">
          <button v-for="p in presets" :key="p.kind" type="button" class="preset-btn" @click="applyPreset(p)">+ {{ p.title }}</button>
        </div>
      </div>

      <form class="admin-int-form" @submit.prevent="saveIntegration">
        <div class="admin-form-grid">
          <div>
            <label for="int-slug" class="field-lbl">{{ pt ? 'Identificador (slug)' : 'Slug' }}</label>
            <InputText id="int-slug" v-model="form.slug" required placeholder="sabnzbd" class="w-full" />
          </div>
          <div>
            <label for="int-name" class="field-lbl">{{ pt ? 'Nome de exibição' : 'Display name' }}</label>
            <InputText id="int-name" v-model="form.display_name" required placeholder="SABnzbd Principal" class="w-full" />
          </div>
          <div>
            <label for="int-kind" class="field-lbl">{{ pt ? 'Tipo' : 'Kind' }}</label>
            <Select id="int-kind" v-model="form.kind" :options="kindOptions" option-label="label" option-value="value" class="w-full" />
          </div>
          <div>
            <label for="int-url" class="field-lbl">{{ pt ? 'URL Base' : 'Base URL' }}</label>
            <InputText id="int-url" v-model="form.base_url" required placeholder="http://sabnzbd.local:8080" class="w-full" />
          </div>
        </div>

        <div class="admin-form-bottom">
          <div class="secret-col">
            <label for="int-secret" class="field-lbl">{{ pt ? 'Variável de ambiente da chave (opcional)' : 'Secret Env Var (optional)' }}</label>
            <InputText id="int-secret" v-model="form.secret_env_key" placeholder="ARCADIA_NZB_INTEGRATION_SABNZBD_KEY" class="w-full" />
          </div>
          <div class="checks-col">
            <label class="chk-inline">
              <Checkbox v-model="form.enabled" input-id="int-enabled" binary />
              <span>{{ pt ? 'Ativo' : 'Enabled' }}</span>
            </label>
            <label class="chk-inline">
              <Checkbox v-model="form.allow_private_lan" input-id="int-lan" binary />
              <span>{{ pt ? 'Permitir rede local (LAN)' : 'Allow private LAN' }}</span>
            </label>
          </div>
          <button type="submit" class="int-btn is-mint" :disabled="saving">
            <i class="pi pi-save" aria-hidden="true" />
            <span>{{ pt ? 'Salvar integração' : t('nzb.save') }}</span>
          </button>
        </div>
      </form>

      <DataTable :value="integrations" :loading="loading" striped-rows tableStyle="table-layout: fixed" class="mt-3">
        <Column field="display_name" :header="pt ? 'Cliente / Destino' : 'Name'" />
        <Column field="kind" :header="pt ? 'Tipo' : 'Kind'" style="width: 8.5rem">
          <template #body="{ data }">
            <span class="kind-pill">{{ formatKindLabel(data.kind) }}</span>
          </template>
        </Column>
        <Column field="base_url" :header="pt ? 'URL Base' : 'Base URL'" />
        <Column field="last_health_status" :header="t('nzb.status')" style="width: 9rem">
          <template #body="{ data }">
            <Tag :value="formatHealthLabel(data.last_health_status)" :severity="healthSeverity(data.last_health_status)" />
          </template>
        </Column>
        <Column header="" style="width: 13.5rem">
          <template #body="{ data }">
            <div class="flex gap-2 justify-content-end">
              <Button :label="t('nzb.health_check')" size="small" severity="secondary" @click="runHealth(data.id)" />
              <Button icon="pi pi-trash" size="small" severity="danger" outlined :aria-label="t('nzb.delete')" @click="remove(data.id)" />
            </div>
          </template>
        </Column>
      </DataTable>
      <h3 class="mt-3">{{ t('nzb.event_log') }}</h3>
      <p class="muted">{{ t('nzb.event_hint') }}</p>
      <DataTable tableStyle="table-layout: fixed" :value="events" dataKey="id" :rows="8" :paginator="events.length > 8" scrollable>
        <template #empty>{{ t('nzb.empty') }}</template>
        <Column :header="t('nzb.event_date')"
          ><template #body="{ data }">{{ new Date(data.created_at).toLocaleString() }}</template></Column
        >
        <Column field="display_name" :header="pt ? 'Cliente' : 'Client'" />
        <Column :header="t('nzb.event_type')"
          ><template #body="{ data }">{{
            data.event_type === 'health_check' ? t('nzb.health_event') : data.event_type === 'push' ? t('nzb.push_event') : data.event_type
          }}</template></Column
        >
        <Column :header="t('nzb.status')"
          ><template #body="{ data }"
            ><Tag :value="t(data.succeeded ? 'nzb.ok_event' : 'nzb.bad_event')" :severity="data.succeeded ? 'success' : 'danger'" /></template
        ></Column>
        <Column field="http_status" header="HTTP" style="width: 5rem" />
        <Column :header="t('nzb.elapsed')"
          ><template #body="{ data }">{{ data.duration_ms == null ? '—' : data.duration_ms + ' ms' }}</template></Column
        >
      </DataTable>
    </section>

    <Dialog
      v-model:visible="apiKeysDialogVisible"
      closeOnEscape
      modal
      :header="t('user_settings.api_keys')"
      :style="{ width: '64vw' }"
      :breakpoints="{ '767px': '100vw' }"
    >
      <ApiKeysDialog v-if="apiKeysDialogVisible" />
    </Dialog>
  </div>
</template>

<script setup lang="ts">
import { useConfirmAction } from '@/composables/useConfirmAction'
const confirmAction = useConfirmAction()
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Checkbox, Column, DataTable, Dialog, InputText, Message, Select, Tag } from 'primevue'
import ApiKeysDialog from '@/components/user/ApiKeysDialog.vue'
import { useUserStore } from '@/stores/user'
import { showToast } from '@/main'
import { APIKeyScope, getAPIKeys } from '@/services/api-schema'
import {
  NEWZNAB_CATEGORIES,
  checkNzbIntegrationHealth,
  createApiKeyWithLimits,
  deleteNzbIntegration,
  listNzbIntegrations,
  recentIntegrationEvents,
  type IntegrationEvent,
  listNzbPushTargets,
  upsertNzbIntegration,
  type ApiKeyWithLimits,
  type NzbIntegrationRow,
  type NzbPushTargetRow,
  type UpsertNzbIntegrationRequest,
} from '@/services/api/nzbService'

interface ClientPreset {
  title: string
  kind: NzbIntegrationRow['kind']
  slug: string
  url: string
  envKey: string
}

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const userStore = useUserStore()

const categories = [...NEWZNAB_CATEGORIES]
const kindOptions: Array<{ label: string; value: NzbIntegrationRow['kind'] }> = [
  { label: 'SABnzbd (Push API)', value: 'sabnzbd' },
  { label: 'NZBGet (JSON-RPC)', value: 'nzbget' },
  { label: 'InfiniDysk', value: 'infinidysk' },
  { label: 'Ether', value: 'ether' },
  { label: 'AIOStreams', value: 'aiostreams' },
  { label: 'Nuvio', value: 'nuvio' },
  { label: 'Webhook HTTP', value: 'webhook' },
]

const presets: ClientPreset[] = [
  { title: 'SABnzbd', kind: 'sabnzbd', slug: 'sabnzbd', url: 'http://sabnzbd.local:8080', envKey: 'ARCADIA_NZB_INTEGRATION_SABNZBD_KEY' },
  { title: 'NZBGet', kind: 'nzbget', slug: 'nzbget', url: 'http://nzbget.local:6789', envKey: 'ARCADIA_NZB_INTEGRATION_NZBGET_KEY' },
  { title: 'InfiniDysk', kind: 'infinidysk', slug: 'infinidysk', url: 'https://infinidysk.local', envKey: 'ARCADIA_NZB_INTEGRATION_INFINIDYSK_KEY' },
  { title: 'Webhook', kind: 'webhook', slug: 'release-webhook', url: 'https://hooks.example.org/nzb', envKey: '' },
]

const canManageIntegrations = computed(() => userStore.permissions.includes('manage_nzb_integrations'))
const originUrl = computed(() => window.location.origin)
const newznabBaseUrl = computed(() => `${window.location.origin}/api/newznab`)
const capsUrl = computed(() => `${window.location.origin}/api/newznab?t=caps`)
const animeRssTemplate = computed(() => `${window.location.origin}/api/newznab?t=search&cat=5070&apikey=SUA_API_KEY`)

const loading = ref(false)
const saving = ref(false)
const errorMsg = ref('')
const integrations = ref<NzbIntegrationRow[]>([])
const pushTargets = ref<NzbPushTargetRow[]>([])

const apiKeysLoading = ref(true)
const apiKeys = ref<ApiKeyWithLimits[]>([])
const creatingQuickKey = ref(false)
const freshKeyValue = ref('')
const apiKeysDialogVisible = ref(false)

const nzbApiKeys = computed(() => apiKeys.value.filter((k) => k.scopes.includes('nzb')))

const form = reactive<UpsertNzbIntegrationRequest>({
  slug: '',
  display_name: '',
  kind: 'sabnzbd',
  base_url: '',
  enabled: true,
  allow_private_lan: true,
  timeout_seconds: 15,
  max_retries: 2,
  secret_env_key: '',
})

function applyPreset(p: ClientPreset) {
  form.kind = p.kind
  form.slug = p.slug
  form.display_name = p.title
  form.base_url = p.url
  form.secret_env_key = p.envKey
}

function formatKindLabel(kind: NzbIntegrationRow['kind']): string {
  const found = kindOptions.find((o) => o.value === kind)
  return found ? found.label.split(' ')[0] : kind
}

function formatHealthLabel(status: string | null): string {
  if (status === 'healthy') return pt.value ? 'Online' : 'Online'
  if (!status) return pt.value ? 'Não testado' : 'Untested'
  return pt.value ? 'Falha' : status
}

function healthSeverity(status: string | null): 'success' | 'danger' | 'secondary' {
  if (status === 'healthy') return 'success'
  if (status) return 'danger'
  return 'secondary'
}

function copyValue(val: string) {
  function manualCopy() {
    window.prompt(pt.value ? 'Selecione e copie o valor' : 'Select and copy the value', val)
  }
  if (!navigator.clipboard?.writeText) return manualCopy()
  navigator.clipboard
    .writeText(val)
    .then(() => showToast('Newznab', pt.value ? 'Copiado para a área de transferência.' : 'Copied to clipboard.', 'success', 2200))
    .catch(manualCopy)
}

function loadApiKeys() {
  apiKeysLoading.value = true
  getAPIKeys()
    .then((rows) => {
      apiKeys.value = rows
    })
    .catch(() => {})
    .finally(() => {
      apiKeysLoading.value = false
    })
}

function generateQuickNewznabKey() {
  creatingQuickKey.value = true
  errorMsg.value = ''
  const suffix = apiKeys.value.length + 1
  createApiKeyWithLimits({
    name: `Newznab #${suffix}`,
    scopes: [APIKeyScope.Nzb],
  })
    .then((created) => {
      freshKeyValue.value = created.value
      apiKeys.value = [created.api_key, ...apiKeys.value]
      showToast('API Key', pt.value ? 'Nova chave Newznab criada.' : 'New Newznab key created.', 'success', 3000)
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      creatingQuickKey.value = false
    })
}

const events = ref<IntegrationEvent[]>([])
function loadAdminIntegrations() {
  if (!canManageIntegrations.value) return
  loading.value = true
  errorMsg.value = ''
  Promise.all([listNzbIntegrations(), recentIntegrationEvents()])
    .then(([rows, history]) => {
      events.value = history
      integrations.value = rows
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      loading.value = false
    })
}

function loadPushTargets() {
  if (!userStore.permissions.includes('download_nzb')) return
  listNzbPushTargets()
    .then((rows) => {
      pushTargets.value = rows
    })
    .catch(() => {})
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
      loadAdminIntegrations()
      loadPushTargets()
      showToast('Integrações', pt.value ? 'Integração salva com sucesso.' : 'Integration saved.', 'success', 2500)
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
    .then(() => {
      loadAdminIntegrations()
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

function remove(id: number) {
  confirmAction(t('nzb.delete') + ' · ' + (integrations.value.find((i) => i.id === id)?.display_name ?? id), () => removeConfirmed(id))
}
function removeConfirmed(id: number) {
  errorMsg.value = ''
  deleteNzbIntegration(id)
    .then(() => {
      loadAdminIntegrations()
      loadPushTargets()
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
}

watch(apiKeysDialogVisible, (open) => {
  if (!open) loadApiKeys()
})

onMounted(() => {
  loadApiKeys()
  loadPushTargets()
  loadAdminIntegrations()
})
</script>

<style scoped>
.int-hero-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 1rem;
}

.int-mint-heading {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.int-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
}

.int-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.95rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.85rem;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
}

.int-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.int-btn.is-mint {
  background-color: var(--color-primary);
  border-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-weight: 700;
}

.hub-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1.5rem;
}

@media (width < 992px) {
  .hub-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.int-card {
  padding: 1.35rem 1.5rem;
  border-radius: 0.95rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.card-title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.card-mint-title {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.22rem;
  font-weight: 700;
}

.protocol-badge {
  padding: 0.18rem 0.6rem;
  border-radius: 999px;
  background-color: color-mix(in srgb, var(--color-secondary) 18%, transparent);
  color: var(--color-secondary);
  font-size: 0.75rem;
  font-weight: 700;
}

.card-desc {
  margin: 0.5rem 0 1rem;
  color: var(--p-text-muted-color);
  font-size: 0.88rem;
  line-height: 1.45;
}

.param-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.param-row {
  padding: 0.65rem 0.9rem;
  border-radius: 0.65rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.param-meta {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.param-label {
  color: var(--p-text-muted-color);
  font-size: 0.76rem;
  font-weight: 600;
}

.param-code {
  color: var(--p-text-color);
  font-size: 0.85rem;
  font-weight: 600;
  word-break: break-all;
}

.copy-mini-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.35rem 0.65rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
  flex-shrink: 0;
}

.copy-mini-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.fresh-key-banner {
  padding: 0.85rem 1rem;
  margin-bottom: 1rem;
  border-radius: 0.7rem;
  border: 1px solid color-mix(in srgb, var(--color-primary) 55%, transparent);
  background-color: color-mix(in srgb, var(--color-primary) 12%, var(--color-background-secondary));
}

.fresh-key-label {
  color: var(--color-primary);
  font-size: 0.8rem;
  font-weight: 700;
  margin-bottom: 0.5rem;
}

.fresh-key-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.fresh-key-code {
  color: var(--p-text-color);
  font-size: 0.88rem;
  font-weight: 700;
  word-break: break-all;
}

.empty-keys-box {
  padding: 1.5rem 1rem;
  border-radius: 0.7rem;
  border: 1px dashed var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  font-size: 0.88rem;
  text-align: center;
}

.keys-mini-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.key-mini-row {
  padding: 0.7rem 0.95rem;
  border-radius: 0.65rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.key-mini-name {
  font-size: 0.9rem;
  font-weight: 700;
  color: var(--p-text-color);
}

.key-mini-sub {
  margin-top: 0.25rem;
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  color: var(--p-text-muted-color);
  font-size: 0.78rem;
}

.key-active-pill {
  padding: 0.16rem 0.55rem;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--color-primary) 50%, transparent);
  color: var(--color-primary);
  font-size: 0.75rem;
  font-weight: 700;
}

.guides-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 1rem;
}

@media (width < 1200px) {
  .guides-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (width < 576px) {
  .guides-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.guide-box {
  padding: 1rem;
  border-radius: 0.75rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.guide-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin-bottom: 0.5rem;
}

.guide-name {
  font-size: 0.96rem;
  font-weight: 700;
  color: var(--p-text-color);
}

.guide-tag {
  padding: 0.12rem 0.48rem;
  border-radius: 0.35rem;
  background-color: color-mix(in srgb, var(--color-primary) 16%, transparent);
  color: var(--color-primary);
  font-size: 0.72rem;
  font-weight: 700;
}

.guide-text {
  margin: 0;
  color: var(--p-text-muted-color);
  font-size: 0.84rem;
  line-height: 1.45;
}

.cat-chips-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.cat-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.38rem 0.75rem;
  border-radius: 0.5rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  font-size: 0.82rem;
}

.cat-chip.is-anime {
  border-color: var(--color-primary);
  background-color: color-mix(in srgb, var(--color-primary) 12%, var(--color-background-secondary));
}

.cat-code {
  color: var(--color-primary);
  font-weight: 700;
}

.cat-name {
  color: var(--p-text-color);
  font-weight: 600;
}

.preset-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.preset-btn {
  padding: 0.35rem 0.7rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--color-secondary);
  font-size: 0.78rem;
  font-weight: 700;
  cursor: pointer;
}

.preset-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.admin-int-form {
  margin-top: 1rem;
  padding: 1.1rem;
  border-radius: 0.75rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.admin-form-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 1rem;
}

@media (width < 992px) {
  .admin-form-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (width < 576px) {
  .admin-form-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.admin-form-bottom {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 1rem;
}

.secret-col {
  flex: 1;
  min-width: 15rem;
}

.checks-col {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 1rem;
  padding-bottom: 0.4rem;
}

.chk-inline {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.85rem;
  cursor: pointer;
}

.field-lbl {
  display: block;
  margin-bottom: 0.25rem;
  font-size: 0.8rem;
  font-weight: 700;
  color: var(--p-text-muted-color);
}

.kind-pill {
  padding: 0.15rem 0.5rem;
  border-radius: 0.35rem;
  background-color: var(--color-background-secondary);
  border: 1px solid var(--color-border);
  font-size: 0.78rem;
  font-weight: 700;
}
</style>
