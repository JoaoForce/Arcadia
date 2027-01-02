<template>
  <section v-if="!canModerateNzb && !tabs.length" class="staff-hero-card">
    <h1 class="staff-mint-heading">{{ pt ? 'Acesso restrito' : 'Restricted access' }}</h1>
    <p>{{ pt ? 'Sua conta não tem acesso às ferramentas de administração.' : 'Your account does not have access to staff tools.' }}</p>
    <RouterLink to="/anime">{{ pt ? 'Voltar ao catálogo' : 'Back to catalog' }}</RouterLink>
  </section>
  <div v-else id="staff-dashboard" class="staff-page flex flex-column gap-4">
    <header class="staff-hero-card">
      <div class="staff-hero-top">
        <div>
          <span class="staff-eyebrow">{{ pt ? 'ADMINISTRAÇÃO & CURADORIA' : 'ADMINISTRATION & MODERATION' }}</span>
          <h1 class="staff-mint-heading">{{ pt ? 'Painel da Administração' : 'Staff Dashboard' }}</h1>
          <p class="staff-subtitle">
            {{
              pt
                ? 'Moderação de releases NZB, configurações globais, classes de membros, segurança e manutenção do Arcadia NZB.'
                : 'NZB release moderation, site settings, member classes, security audit, and maintenance tools.'
            }}
          </p>
        </div>
        <div class="staff-quick-links">
          <RouterLink v-if="canModerateNzb" to="/nzb?review=1" class="staff-top-btn"
            ><i class="pi pi-check-square" aria-hidden="true" />{{ t('nzb.review') }}</RouterLink
          >
          <RouterLink to="/nzb/integrations" class="staff-top-btn">
            <i class="pi pi-link" aria-hidden="true" />
            <span>{{ pt ? 'Integrações Usenet' : 'Usenet Integrations' }}</span>
          </RouterLink>
          <RouterLink v-if="userStore.permissions.includes('search_users')" to="/users" class="staff-top-btn">
            <i class="pi pi-users" aria-hidden="true" />
            <span>{{ pt ? 'Usuários' : 'Users' }}</span>
          </RouterLink>
          <RouterLink v-if="userStore.permissions.includes('view_stats_details')" to="/stats" class="staff-top-btn">
            <i class="pi pi-chart-bar" aria-hidden="true" />
            <span>{{ pt ? 'Estatísticas' : 'Stats' }}</span>
          </RouterLink>
        </div>
      </div>

      <p v-if="statsFailed" role="alert">
        {{ pt ? 'Indicadores indisponíveis.' : 'Statistics unavailable.' }}
        <button class="staff-top-btn" @click="loadStats">{{ pt ? 'Tentar novamente' : 'Retry' }}</button>
      </p>
      <div v-if="nzbStats" class="staff-kpi-grid">
        <div class="staff-kpi-box">
          <span class="kpi-caption">{{ pt ? 'Releases Aprovados' : 'Approved Releases' }}</span>
          <strong class="kpi-number">{{ formatNumber(nzbStats.approved_releases) }}</strong>
        </div>
        <div class="staff-kpi-box">
          <span class="kpi-caption">{{ pt ? 'Pendentes na Fila' : 'Pending Queue' }}</span>
          <strong class="kpi-number is-accent">{{ formatNumber(nzbStats.pending_releases) }}</strong>
        </div>
        <div class="staff-kpi-box">
          <span class="kpi-caption">{{ pt ? 'Catálogo Anime' : 'Anime Releases' }}</span>
          <strong class="kpi-number">{{ formatNumber(nzbStats.anime_releases) }}</strong>
        </div>
        <div class="staff-kpi-box">
          <span class="kpi-caption">{{ pt ? 'Volume Indexado' : 'Indexed Volume' }}</span>
          <strong class="kpi-number">{{ bytesToReadable(nzbStats.total_indexed_bytes) }}</strong>
        </div>
      </div>
    </header>

    <div class="staff-workspace">
      <nav class="staff-nav-card" :aria-label="pt ? 'Seções administrativas' : 'Staff sections'">
        <input
          class="panel-search"
          type="search"
          v-model="filterText"
          :placeholder="pt ? 'Localizar ferramenta' : 'Find tool'"
          :aria-label="pt ? 'Localizar ferramenta' : 'Find tool'"
        />
        <div class="panel-options">
          <small v-if="!showQueue && !filteredTabs.length">{{ pt ? 'Nenhuma ferramenta encontrada' : 'No matching tools' }}</small>
          <button
            v-if="showQueue"
            type="button"
            class="staff-nav-item"
            :aria-current="currentTab === 'nzbModeration' ? 'page' : undefined"
            :class="{ 'is-active': currentTab === 'nzbModeration' }"
            @click="tabChanged('nzbModeration')"
          >
            <i class="pi pi-check-circle" aria-hidden="true" />
            <span>{{ pt ? 'Moderação NZB' : 'NZB Moderation' }}</span>
          </button>

          <button
            v-for="tab in filteredTabs"
            :key="tab.value"
            type="button"
            class="staff-nav-item"
            :aria-current="currentTab === tab.value ? 'page' : undefined"
            :class="{ 'is-active': currentTab === tab.value }"
            @click="tabChanged(tab.value)"
          >
            <i :class="iconForTab(tab.value)" aria-hidden="true" />
            <span>{{ tab.labelPlural ? t(tab.labelKey, 2) : t(tab.labelKey) }}</span>
          </button>
        </div>
      </nav>

      <section ref="contentCard" class="staff-content-card">
        <!-- BUILT-IN NZB MODERATION QUEUE -->
        <div v-if="currentTab === 'nzbModeration' && canModerateNzb" class="flex flex-column gap-3">
          <div class="flex flex-wrap justify-content-between align-items-center gap-2">
            <div>
              <h2 class="content-mint-title m-0">{{ pt ? 'Fila de Moderação de Releases NZB' : 'NZB Release Moderation Queue' }}</h2>
              <p class="content-sub m-0">
                {{
                  pt
                    ? 'Revise uploads recentes, duplicatas semânticas e aprove ou rejeite releases.'
                    : 'Review recent uploads, semantic duplicates, and approve or reject releases.'
                }}
              </p>
            </div>
            <div class="flex flex-wrap align-items-center gap-2">
              <Button type="button" size="small" severity="secondary" icon="pi pi-sync" :label="t('nzb.anime_quality')" @click="tabChanged('animeQuality')" />
              <div class="mod-filter-pills">
                <button
                  v-for="st in modStatuses"
                  :key="st.value"
                  type="button"
                  class="mod-pill"
                  :class="{ 'is-active': modStatusFilter === st.value }"
                  @click="setModFilter(st.value)"
                >
                  {{ st.label }}
                </button>
              </div>
            </div>
          </div>

          <Message v-if="modError" severity="error"
            >{{ pt ? 'Não foi possível carregar a fila.' : 'Could not load the queue.' }}
            <Button severity="secondary" :label="pt ? 'Tentar novamente' : 'Retry'" @click="loadModerationQueue(modOffset)"
          /></Message>
          <DataTable
            v-else
            class="moderation-table"
            scrollable
            :value="modReleases"
            :loading="modLoading"
            size="small"
            striped-rows
            tableStyle="table-layout: fixed"
          >
            <template #empty>
              <div class="py-3 text-center opacity-70">
                {{ pt ? 'Nenhum release NZB encontrado neste filtro.' : 'No NZB releases found for this filter.' }}
              </div>
            </template>
            <Column :header="t('nzb.release_name')">
              <template #body="{ data }">
                <RouterLink :to="`/nzb/${data.id}`" class="mod-rel-link">{{ data.release_name }}</RouterLink><NzbQuality :release="data" />
                <div class="text-xs opacity-70 mt-1">{{ categoryLabel(data.newznab_category_id) }} · {{ bytesToReadable(data.total_size_bytes) }}</div>
              </template>
            </Column>
            <Column field="uploaded_by_username" :header="t('nzb.uploaded_by')" style="width: 9rem" />
            <Column field="status" :header="t('nzb.status')" style="width: 9rem">
              <template #body="{ data }">
                <Tag :value="t('nzb.states.' + data.status)" :severity="statusSeverity(data.status)" />
              </template>
            </Column>
            <Column header="" style="width: 12.5rem">
              <template #body="{ data }">
                <div class="flex gap-1 justify-content-end">
                  <Button
                    v-if="data.status !== 'approved'"
                    :label="t('nzb.approve')"
                    size="small"
                    severity="success"
                    @click="moderateRow(data.id, 'approved')"
                  />
                  <Button
                    v-if="data.status !== 'rejected'"
                    :label="t('nzb.reject')"
                    size="small"
                    severity="danger"
                    outlined
                    @click="moderateRow(data.id, 'rejected')"
                  />
                </div>
              </template>
            </Column>
          </DataTable>
          <Paginator v-if="modTotal > 30" :rows="30" :totalRecords="modTotal" :first="modOffset" @page="loadModerationQueue($event.first)" />
        </div>

        <!-- EXISTING ARCADIA STAFF MODULES -->
        <template v-for="tab in tabs" :key="tab.value">
          <div v-if="currentTab === tab.value">
            <div class="module-head mb-3">
              <h2 class="content-mint-title m-0">{{ tab.labelPlural ? t(tab.labelKey, 2) : t(tab.labelKey) }}</h2>
            </div>
            <component :is="tab.component" v-bind="tab.props" />
          </div>
        </template>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import NzbQuality from './nzb/NzbQuality.vue'
import { useConfirmAction } from '@/composables/useConfirmAction'
const confirmAction = useConfirmAction()
import { computed, onMounted, ref, watch } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Column, DataTable, Tag, Message, Paginator } from 'primevue'
import { useUserStore } from '@/stores/user'
import { bytesToReadable, formatNumber, routeValue } from '@/services/helpers'
import { visibleStaffDashboardTabs } from '@/services/staffDashboard'
import { showToast } from '@/main'
import {
  categoryLabel,
  getNzbStats,
  moderateNzbRelease,
  searchNzbReleases,
  type NzbReleaseStatus,
  type NzbReleaseSummary,
  type NzbStatsResponse,
} from '@/services/api/nzbService'

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const userStore = useUserStore()
const router = useRouter()

const contentCard = ref<HTMLElement | null>(null)
const currentTab = ref('')
const nzbStats = ref<NzbStatsResponse | null>(null)

const canModerateNzb = computed(() => userStore.permissions.includes('moderate_nzb'))
const tabs = computed(() => visibleStaffDashboardTabs(userStore.permissions))

const modLoading = ref(false)
const modError = ref(false)
const modOffset = ref(0)
const modTotal = ref(0)
let queueVersion = 0
const modReleases = ref<NzbReleaseSummary[]>([])
const modStatusFilter = ref<'all' | NzbReleaseStatus>('all')

const modStatuses = computed<Array<{ label: string; value: 'all' | NzbReleaseStatus }>>(() => [
  { label: pt.value ? 'Todos' : 'All', value: 'all' },
  { label: pt.value ? 'Pendentes' : 'Pending', value: 'pending' },
  { label: pt.value ? 'Duplicatas' : 'Duplicates', value: 'flagged_duplicate' },
  { label: pt.value ? 'Aprovados' : 'Approved', value: 'approved' },
  { label: pt.value ? 'Rejeitados' : 'Rejected', value: 'rejected' },
])

function iconForTab(val: string): string {
  const icons: Record<string, string> = {
    animeQuality: 'pi pi-check-square',
    userApplications: 'pi pi-user-plus',
    staffPms: 'pi pi-inbox',
    cssSheets: 'pi pi-palette',
    arcadiaSettings: 'pi pi-sliders-h',
    emojiManagement: 'pi pi-face-smile',
    userClasses: 'pi pi-crown',
    donations: 'pi pi-heart',
    unauthorizedAccess: 'pi pi-lock',
    userEditLogs: 'pi pi-history',
    appliedTags: 'pi pi-tags',
    allConversations: 'pi pi-comments',
    userBadges: 'pi pi-star',
    siteHighlights: 'pi pi-megaphone',
    adventCalendars: 'pi pi-calendar',
    maintenanceTools: 'pi pi-wrench',
  }
  return icons[val] ?? 'pi pi-cog'
}

function statusSeverity(st: NzbReleaseStatus): 'success' | 'warn' | 'danger' | 'secondary' {
  if (st === 'approved') return 'success'
  if (st === 'pending' || st === 'flagged_duplicate') return 'warn'
  if (st === 'rejected') return 'danger'
  return 'secondary'
}

const statsFailed = ref(false)
const filterText = ref('')
function hasLabel(label: string) {
  const normalize = (s: string) =>
    s
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase()
      .trim()
  return normalize(label).includes(normalize(filterText.value))
}
const filteredTabs = computed(() => tabs.value.filter((tab) => hasLabel(tab.labelPlural ? t(tab.labelKey, 2) : t(tab.labelKey))))
const showQueue = computed(() => canModerateNzb.value && hasLabel(pt.value ? 'Moderação NZB' : 'NZB Moderation'))
function loadStats() {
  statsFailed.value = false
  getNzbStats()
    .then((s) => {
      nzbStats.value = s
    })
    .catch(() => {
      statsFailed.value = true
    })
}

function loadModerationQueue(offset = 0) {
  const version = ++queueVersion
  modOffset.value = offset
  modError.value = false
  if (!canModerateNzb.value) return
  modLoading.value = true
  searchNzbReleases({
    status: modStatusFilter.value === 'all' ? undefined : modStatusFilter.value,
    limit: 30,
    offset,
  })
    .then((res) => {
      if (version !== queueVersion) return
      modTotal.value = res.total
      modReleases.value = res.items
    })
    .catch(() => {
      if (version !== queueVersion) return
      modError.value = true
      modTotal.value = 0
      modReleases.value = []
    })
    .finally(() => {
      if (version === queueVersion) modLoading.value = false
    })
}

function setModFilter(next: 'all' | NzbReleaseStatus) {
  modStatusFilter.value = next
  loadModerationQueue()
}

function moderateRow(id: number, status: NzbReleaseStatus) {
  if (status === 'rejected') {
    confirmAction(t('nzb.reject') + ' #' + id, () => submitModeration(id, status))
    return
  }
  submitModeration(id, status)
}
function submitModeration(id: number, status: NzbReleaseStatus) {
  moderateNzbRelease(id, status)
    .then(() => {
      showToast('NZB', pt.value ? 'Status atualizado.' : 'Status updated.', 'success', 2000)
      loadModerationQueue()
      loadStats()
    })
    .catch((err) => {
      showToast(t('general.error'), err instanceof Error ? err.message : t('general.error'), 'error', 3500)
    })
}

const tabChanged = (tab: string | number) => {
  const next = String(tab)
  router.push({ query: { tab: next } }).then(() => {
    const card = contentCard.value
    if (card && (card.getBoundingClientRect().top < 0 || card.getBoundingClientRect().top > window.innerHeight * 0.75)) {
      card.scrollIntoView({ block: 'start' })
    }
  })
}

onMounted(() => {
  if (canModerateNzb.value || tabs.value.length) loadStats()
})
watch(
  () => router.currentRoute.value.query.tab,
  (value) => {
    const requested = value ? routeValue(value) : ''
    currentTab.value = tabs.value.some((tab) => tab.value === requested) ? requested : canModerateNzb.value ? 'nzbModeration' : (tabs.value[0]?.value ?? '')
    if (currentTab.value === 'nzbModeration' && canModerateNzb.value) loadModerationQueue()
  },
  { immediate: true },
)
</script>

<style scoped>
.staff-hero-card,
.staff-nav-card,
.staff-content-card {
  padding: 1.35rem 1.5rem;
  border-radius: 0.95rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.staff-hero-top {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 1rem;
}

.staff-eyebrow {
  display: inline-block;
  color: var(--color-primary);
  font-size: 0.75rem;
  font-weight: 700;
  letter-spacing: 0.08em;
}

.staff-mint-heading {
  margin: 0.25rem 0 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.staff-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.92rem;
}

.staff-quick-links {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.staff-top-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.48rem 0.9rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.84rem;
  font-weight: 600;
  text-decoration: none;
}

.staff-top-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.staff-kpi-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 1rem;
  margin-top: 1.5rem;
}

@media (width < 768px) {
  .staff-kpi-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.staff-kpi-box {
  padding: 0.85rem 1rem;
  border-radius: 0.7rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.kpi-caption {
  color: var(--p-text-muted-color);
  font-size: 0.78rem;
  font-weight: 600;
}

.kpi-number {
  color: var(--p-text-color);
  font-size: 1.35rem;
  font-weight: 800;
}

.kpi-number.is-accent {
  color: var(--color-primary);
}

.panel-options {
  display: contents;
}
.staff-workspace {
  display: grid;
  grid-template-columns: 16rem minmax(0, 1fr);
  gap: 1.5rem;
  align-items: start;
}

@media (width < 992px) {
  .staff-workspace {
    grid-template-columns: minmax(0, 1fr);
  }
}

.staff-nav-card {
  padding: 0.85rem;
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

@media (width < 992px) {
  .staff-nav-card {
    flex-direction: row;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
}

.panel-search {
  font: inherit;
  color: inherit;
  min-width: 0;
  width: 100%;
  border: 1px solid color-mix(in srgb, currentColor 24%, transparent);
  border-radius: 0.5rem;
  padding: 0.65rem;
  background: var(--color-background-primary);
}
.staff-nav-item:focus-visible,
.panel-search:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}
.staff-nav-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.58rem 0.75rem;
  border-radius: 0.55rem;
  border: 1px solid transparent;
  background: transparent;
  color: var(--p-text-muted-color);
  font-size: 0.88rem;
  font-weight: 600;
  text-align: left;
  cursor: pointer;
}

@media (width < 992px) {
  .staff-nav-item {
    width: auto;
  }
}

.staff-nav-item:hover {
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
}

.staff-nav-item.is-active {
  background-color: color-mix(in srgb, var(--color-primary) 15%, var(--color-background-secondary));
  border-color: color-mix(in srgb, var(--color-primary) 45%, transparent);
  color: var(--color-primary);
  font-weight: 700;
}

.content-mint-title {
  color: var(--color-primary);
  font-size: 1.3rem;
  font-weight: 700;
}

.content-sub {
  margin-top: 0.25rem;
  color: var(--p-text-muted-color);
  font-size: 0.86rem;
}

.module-head {
  padding-bottom: 0.75rem;
  border-bottom: 1px solid var(--color-border);
}

.mod-filter-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.mod-pill {
  padding: 0.35rem 0.75rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  font-size: 0.8rem;
  font-weight: 600;
  cursor: pointer;
}

.mod-pill.is-active {
  border-color: var(--color-primary);
  color: var(--color-primary);
  background-color: color-mix(in srgb, var(--color-primary) 14%, var(--color-background-secondary));
}

.mod-rel-link {
  color: var(--p-text-color);
  font-weight: 700;
  text-decoration: none;
  overflow-wrap: anywhere;
}

.mod-rel-link:hover {
  color: var(--color-primary);
}

.staff-page,
.staff-content-card,
.staff-nav-card,
.staff-kpi-box {
  min-width: 0;
  overflow-wrap: anywhere;
}
.staff-content-card :deep(.p-datatable-table-container) {
  max-width: 100%;
  overflow-x: auto;
}
.staff-content-card :deep(.p-datatable-tbody td) {
  overflow-wrap: anywhere;
}
.staff-content-card :deep(.p-message-error) {
  overflow-wrap: anywhere;
}
.staff-content-card {
  scroll-margin-top: 1rem;
}
.staff-content-card :deep(.p-datatable:not(.moderation-table, .flipped-table) table) {
  table-layout: auto !important;
}
.staff-content-card :deep(.staff-conversations td:first-child) {
  min-width: 12rem;
}
.staff-content-card :deep(th) {
  overflow-wrap: normal;
  word-break: normal;
}
.staff-content-card :deep(.p-datatable-column-title) {
  min-width: min-content;
}
.staff-content-card :deep(.p-datatable-empty-message td) {
  color: var(--p-text-muted-color);
  padding: 1.25rem;
  text-align: center;
}
.staff-content-card :deep(.tool .p-button) {
  flex-shrink: 0;
  white-space: nowrap;
}
.staff-content-card :deep(.staff-create) {
  display: inline-flex;
  gap: 0.5rem;
  align-items: center;
  padding: 0.55rem 0.8rem;
  border: 1px solid var(--color-primary);
  border-radius: 0.5rem;
  background: transparent;
  color: var(--color-primary);
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}
.staff-content-card :deep(.staff-create:hover) {
  background: color-mix(in srgb, var(--color-primary) 12%, transparent);
}
.staff-content-card :deep(.p-datatable-table-container) {
  overflow-x: auto;
}
.staff-content-card :deep(.p-inputnumber-input) {
  min-width: 0;
  width: 100%;
}
.staff-content-card :deep(.line) {
  flex-wrap: wrap;
}
.staff-content-card :deep(.p-floatlabel) {
  min-width: 0;
  max-width: 100%;
}
.staff-content-card :deep(.p-inputtext) {
  max-width: 100%;
}
@media (width < 768px) {
  .staff-content-card,
  .staff-hero-card,
  .staff-kpi-box {
    padding: 0.85rem;
  }
  .staff-nav-card {
    flex-direction: column;
  }
  .panel-options {
    display: flex;
    width: 100%;
    gap: 0.5rem;
    flex-wrap: nowrap;
    overflow-x: auto;
  }
  .moderation-table :deep(thead) {
    display: none;
  }
  .moderation-table :deep(tr) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    padding-block: 0.5rem;
    border-bottom: 1px solid var(--color-border);
  }
  .moderation-table :deep(td) {
    width: auto !important;
    border: none;
    padding: 0.5rem;
  }
  .moderation-table :deep(td:first-child),
  .moderation-table :deep(td:last-child) {
    width: 100% !important;
  }
  .moderation-table :deep(td:last-child > div) {
    flex-wrap: wrap;
  }
  .staff-nav-item {
    flex: none;
  }
  .staff-mint-heading {
    font-size: 1.45rem;
  }

  .staff-content-card :deep(:is(.user-badges-table, .arcadia-settings, .emojis-manager) table) {
    min-width: 0 !important;
    width: 100%;
    display: block;
  }
  .staff-content-card :deep(:is(.user-badges-table, .arcadia-settings, .emojis-manager) thead tr) {
    display: flex;
    flex-wrap: wrap;
  }
  .staff-content-card :deep(:is(.user-badges-table, .arcadia-settings, .emojis-manager) th) {
    width: auto !important;
    font-size: 0.8rem;
  }
  .staff-content-card :deep(:is(.user-badges-table, .arcadia-settings, .emojis-manager) th:not(.p-datatable-sortable-column)) {
    display: none;
  }
  .staff-content-card :deep(:is(.user-badges-table, .arcadia-settings, .emojis-manager) tbody) {
    display: grid;
    gap: 1rem;
  }
  .staff-content-card :deep(:is(.user-badges-table, .arcadia-settings, .emojis-manager) tbody tr) {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    border: 1px solid var(--p-surface-700);
    border-radius: 0.7rem;
    overflow: hidden;
  }
  .staff-content-card :deep(:is(.user-badges-table, .arcadia-settings, .emojis-manager) tbody td) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    width: 100% !important;
    min-width: 0;
    flex-wrap: wrap;
  }
  .staff-content-card :deep(td[data-label]::before) {
    content: attr(data-label);
    color: var(--color-primary);
    font-weight: 600;
  }
  .staff-content-card :deep(td[data-label] :is(input, .p-inputnumber)) {
    max-width: 100%;
    min-width: 0;
  }

  .staff-content-card :deep(.tool) {
    flex-wrap: wrap;
  }
  .staff-content-card :deep(.tool-info) {
    min-width: 0;
  }
}
@media (width<576px) {
  .staff-content-card :deep(.p-paginator) {
    gap: 0;
    padding: 0.5rem 0;
  }
  .staff-content-card :deep(.p-paginator button) {
    min-width: 2.25rem;
    width: 2.25rem;
  }
  .staff-content-card :deep(.p-paginator-current) {
    font-size: 0.82rem;
  }
  .staff-content-card :deep(.user-badges-table tbody td.desktop-only) {
    display: none;
  }
}
</style>
