<template>
  <div class="collages-page flex flex-column gap-4">
    <header class="collages-hero-bar">
      <div>
        <h1 class="collages-mint-heading">{{ pt ? 'Coleções Curadas' : 'Curated Collages' }}</h1>
        <p class="collages-subtitle">
          {{
            pt
              ? 'Seleções temáticas de animes, franquias e maratonas organizadas pela curadoria Arcadia NZB.'
              : 'Thematic collections of anime, franchises, and marathons curated by Arcadia NZB.'
          }}
        </p>
      </div>
      <RouterLink to="/new-collage" class="collage-mint-btn">
        <i class="pi pi-plus" aria-hidden="true" />
        <span>{{ t('collage.new_collage') }}</span>
      </RouterLink>
    </header>

    <section v-if="collages.length > 0" class="collage-cards-grid">
      <article v-for="(col, idx) in collages.slice(0, 6)" :key="col.id" class="collage-card">
        <img
          :src="col.cover || defaultCover"
          :alt="col.name"
          class="collage-card-cover"
          :fetchpriority="idx === 0 ? 'high' : undefined"
          @error="onCoverError"
        />
        <div class="collage-card-body">
          <div class="collage-card-top">
            <span class="collage-cat-pill">{{ formatCategory(col.category) }}</span>
            <span class="collage-count-pill">{{ col.entries_amount }} {{ pt ? (col.entries_amount === 1 ? 'título' : 'títulos') : 'titles' }}</span>
          </div>
          <h2 class="collage-card-title">
            <RouterLink :to="`/collage/${col.id}`" class="collage-card-link">{{ col.name }}</RouterLink>
          </h2>
          <div v-if="col.tags.length > 0" class="collage-tags-line">{{ col.tags.join(' · ') }}</div>
        </div>
      </article>
    </section>

    <CollageSearchForm v-model:loading="loading" :orderByColumn="sortColumn" :orderByDirection="sortDirection" @gotResults="gotResults" />

    <section class="collages-table-card">
      <CollagesTable :collages showTags :skeletonCount="loading ? collageSearchPageSize : 0" sortable :sortField :sortOrder @sort="onSort" />
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import defaultCover from '@/assets/default_cover'
import CollageSearchForm, { collageSearchPageSize } from '@/components/collage/CollageSearchForm.vue'
import CollagesTable from '@/components/collage/CollagesTable.vue'
import { useI18n } from 'vue-i18n'
import { CollageSearchOrderByColumn, OrderByDirection, type CollageSearchResult, type PaginatedResultsCollageSearchResult } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')

const collages = ref<CollageSearchResult[]>([])
const loading = ref(false)
const { sortColumn, sortDirection, sortField, sortOrder, onSort } = useSortQuery(
  Object.values(CollageSearchOrderByColumn),
  CollageSearchOrderByColumn.CreatedAt,
  OrderByDirection.Desc,
)

function onCoverError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}

function formatCategory(cat: string): string {
  if (!pt.value) return cat
  if (cat === 'Staff Picks') return 'Escolha da Curadoria'
  if (cat === 'Theme') return 'Temática'
  if (cat === 'Personal') return 'Pessoal'
  if (cat === 'External') return 'Externa'
  return cat
}

const gotResults = (collageSearchResponse: PaginatedResultsCollageSearchResult) => {
  collages.value = collageSearchResponse.results
}
</script>

<style scoped>
.collages-hero-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 1rem;
}

.collages-mint-heading {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.collages-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
}

.collage-mint-btn {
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

.collage-cards-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 1rem;
}

@media (width < 992px) {
  .collage-cards-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (width < 576px) {
  .collage-cards-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.collage-card {
  position: relative;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  overflow: hidden;
  display: flex;
  flex-direction: column;
  transition: border-color 0.16s ease;
}

.collage-card:hover {
  border-color: var(--color-primary);
}

.collage-card-cover {
  width: 100%;
  height: 9.5rem;
  object-fit: cover;
  object-position: center 25%;
  display: block;
}

.collage-card-body {
  padding: 0.9rem 1rem 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.collage-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.collage-cat-pill {
  padding: 0.15rem 0.55rem;
  border-radius: 0.38rem;
  background-color: color-mix(in srgb, var(--color-secondary) 18%, transparent);
  color: var(--color-secondary);
  font-size: 0.75rem;
  font-weight: 700;
}

.collage-count-pill {
  color: var(--color-primary);
  font-size: 0.8rem;
  font-weight: 700;
}

.collage-card-title {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 700;
}

.collage-card-link {
  color: var(--p-text-color);
  text-decoration: none;
}

.collage-card-link::after {
  content: '';
  position: absolute;
  inset: 0;
}

.collage-tags-line {
  color: var(--p-text-muted-color);
  font-size: 0.8rem;
}

.collages-table-card {
  padding: 0.75rem 0.9rem;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}
</style>
