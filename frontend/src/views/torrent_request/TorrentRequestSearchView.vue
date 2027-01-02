<template>
  <div v-if="initialForm" class="requests-page flex flex-column gap-3">
    <header class="requests-hero-bar">
      <div>
        <h1 class="requests-mint-heading">{{ pt ? 'Pedidos de Releases NZB' : 'NZB Release Requests' }}</h1>
        <p class="requests-subtitle">
          {{
            pt
              ? 'Solicite animes, temporadas completas ou remuxes específicos e apoie pedidos com pontos de bônus.'
              : 'Request anime seasons, movies, or specific editions and vote with bonus points.'
          }}
        </p>
      </div>

      <div class="requests-actions">
        <button type="button" class="req-filter-btn" :class="{ 'is-active': !initialForm.include_filled }" @click="toggleFilledFilter(false)">
          {{ pt ? 'Em aberto' : 'Open' }}
        </button>
        <button type="button" class="req-filter-btn" :class="{ 'is-active': Boolean(initialForm.include_filled) }" @click="toggleFilledFilter(true)">
          {{ pt ? 'Todos (incl. atendidos)' : 'All (incl. filled)' }}
        </button>
        <RouterLink v-if="userStore.permissions.includes('create_torrent_request')" to="/requests/new" class="req-mint-btn">
          <i class="pi pi-plus" aria-hidden="true" />
          <span>{{ pt ? 'Novo pedido' : t('torrent_request.new_request') }}</span>
        </RouterLink>
      </div>
    </header>

    <TorrentRequestSearchInputs ref="searchInputsRef" class="torrent-request-search-inputs" :loading :initialForm />

    <section class="requests-table-card">
      <PaginatedResults
        v-if="initialForm"
        :totalPages
        :initialPage="initialForm.page ?? 1"
        :totalItems="totalResults"
        :pageSize
        @changePage="searchInputsRef.changePage($event.page)"
      >
        <TorrentRequestsTable
          :torrentRequests="searchResults"
          displayTitleGroup
          :skeletonCount="loading ? pageSize : 0"
          :displayFilled="initialForm.include_filled"
          sortable
          :sortField="initialForm.order_by"
          :sortOrder
          @sort="onSort"
        />
      </PaginatedResults>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch, type VNodeRef } from 'vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import TorrentRequestsTable from '@/components/torrent_request/TorrentRequestsTable.vue'
import TorrentRequestSearchInputs from '@/components/torrent_request/TorrentRequestSearchInputs.vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  OrderByDirection,
  searchTorrentRequests,
  TorrentRequestSearchOrderBy,
  type SearchTorrentRequestsRequest,
  type TorrentRequestWithTitleGroupLite,
} from '@/services/api-schema'
import { useUserStore } from '@/stores/user'
import type { DataTableSortEvent } from 'primevue/datatable'
import { routeValue } from '@/services/helpers'

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()

const searchInputsRef = ref<VNodeRef | null>(null)
const searchResults = ref<TorrentRequestWithTitleGroupLite[]>([])
const loading = ref(false)
const initialForm = ref<SearchTorrentRequestsRequest | null>(null)
const totalResults = ref(0)
const pageSize = ref(0)
const totalPages = computed(() => Math.ceil(totalResults.value / pageSize.value))

const sortOrder = computed(() => (initialForm.value?.order_by_direction === OrderByDirection.Asc ? 1 : -1))

const orderByValues: string[] = Object.values(TorrentRequestSearchOrderBy)
const isOrderBy = (value: unknown): value is TorrentRequestSearchOrderBy => typeof value === 'string' && orderByValues.includes(value)

const orderByDirectionValues: string[] = Object.values(OrderByDirection)
const isOrderByDirection = (value: unknown): value is OrderByDirection => typeof value === 'string' && orderByDirectionValues.includes(value)

const onSort = (event: DataTableSortEvent) => {
  const direction = event.sortOrder === 1 ? OrderByDirection.Asc : OrderByDirection.Desc
  if (isOrderBy(event.sortField)) searchInputsRef.value?.setSort(event.sortField, direction)
}

function toggleFilledFilter(includeFilled: boolean) {
  const nextQuery = { ...route.query }
  if (includeFilled) {
    nextQuery.include_filled = 'true'
  } else {
    delete nextQuery.include_filled
  }
  router.push({ query: nextQuery })
}

const search = (form: SearchTorrentRequestsRequest) => {
  loading.value = true
  searchTorrentRequests(form)
    .then((results) => {
      pageSize.value = form.page_size ?? 25
      totalResults.value = results.total_items
      searchResults.value = results.results
    })
    .finally(() => {
      loading.value = false
    })
}

const loadSearchForm = () => {
  loading.value = true
  initialForm.value = null
  nextTick().then(() => {
    const form: SearchTorrentRequestsRequest = {
      title_group_name: route.query.title_group_name?.toString() ?? null,
      tags: route.query.tags ? (Array.isArray(route.query.tags) ? route.query.tags.filter((tag) => tag !== null) : [route.query.tags.toString()]) : null,
      page: route.query.page ? parseInt(routeValue(route.query.page)) : null,
      page_size: route.query.page_size ? parseInt(routeValue(route.query.page_size)) : 25,
      order_by: isOrderBy(route.query.order_by) ? route.query.order_by : TorrentRequestSearchOrderBy.CreatedAt,
      order_by_direction: isOrderByDirection(route.query.order_by_direction) ? route.query.order_by_direction : OrderByDirection.Desc,
      include_filled: route.query.include_filled === 'true',
    }
    initialForm.value = form
    pageSize.value = initialForm.value.page_size ?? 25
    search(initialForm.value)
  })
}

onMounted(() => {
  loadSearchForm()
})

watch(
  () => route.query,
  () => {
    loadSearchForm()
  },
  { deep: true },
)
</script>

<style scoped>
.requests-hero-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 1rem;
}

.requests-mint-heading {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.requests-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
}

.requests-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.req-filter-btn {
  padding: 0.48rem 0.9rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  font-size: 0.85rem;
  font-weight: 600;
  cursor: pointer;
}

.req-filter-btn.is-active {
  border-color: var(--color-secondary);
  color: var(--p-text-color);
  background-color: color-mix(in srgb, var(--color-secondary) 18%, var(--color-background-secondary));
}

.req-mint-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 1rem;
  border-radius: 0.55rem;
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-size: 0.88rem;
  font-weight: 700;
  text-decoration: none;
}

.requests-table-card {
  padding: 0.75rem 0.9rem;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}
</style>
