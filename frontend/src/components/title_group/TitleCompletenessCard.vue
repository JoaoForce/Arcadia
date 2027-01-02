<template>
  <section class="completeness-card" :class="{ 'is-compact': compact }" :aria-label="t('nzb.completeness.heading')">
    <header class="completeness-header">
      <div class="completeness-title-row">
        <h3 class="completeness-heading">{{ t('nzb.completeness.heading') }}</h3>
        <span class="completeness-pill" :class="overallPillClass">
          {{
            t('nzb.completeness.summary_pill', {
              percent: completeness.completion_percent,
              covered: completeness.covered_episodes,
              expected: completeness.expected_episodes,
            })
          }}
        </span>
      </div>

      <ul class="completeness-legend" role="list">
        <li class="legend-item">
          <span class="legend-dot is-covered" aria-hidden="true" />
          <span>{{ t('nzb.completeness.legend_covered') }}</span>
        </li>
        <li class="legend-item">
          <span class="legend-dot is-season-pack" aria-hidden="true" />
          <span>{{ t('nzb.completeness.legend_season_pack') }}</span>
        </li>
        <li class="legend-item">
          <span class="legend-dot is-missing" aria-hidden="true" />
          <span>{{ t('nzb.completeness.legend_missing') }}</span>
        </li>
      </ul>
    </header>

    <div class="completeness-controls">
      <div class="control-checks">
        <div class="check-pair">
          <input :id="incompleteId" v-model="onlyIncomplete" type="checkbox" class="completeness-checkbox" />
          <label :for="incompleteId" class="check-label">{{ t('nzb.completeness.only_incomplete') }}</label>
        </div>

        <div v-if="completeness.has_absolute_numbering" class="check-pair">
          <input :id="absoluteId" v-model="showAbsolute" type="checkbox" class="completeness-checkbox" />
          <label :for="absoluteId" class="check-label">{{ t('nzb.completeness.absolute_numbering') }}</label>
        </div>
      </div>

      <div class="control-chips">
        <button
          v-if="activeFilterCode"
          type="button"
          class="active-filter-chip"
          :aria-label="t('nzb.completeness.clear_filter', { code: activeFilterCode })"
          @click="emit('clearFilter')"
        >
          <span>{{ activeFilterCode }}</span>
          <span aria-hidden="true">×</span>
        </button>

        <nav v-if="completeness.sibling_seasons.length > 0" class="sibling-nav" :aria-label="t('nzb.completeness.sibling_seasons')">
          <RouterLink v-for="sib in completeness.sibling_seasons" :key="sib.title_group_id" :to="`/title-group/${sib.title_group_id}`" class="sibling-chip">
            {{ t('nzb.completeness.season_short', { n: sib.season_number }) }}
          </RouterLink>
        </nav>
      </div>
    </div>

    <div v-if="visibleSeasons.length === 0" class="completeness-empty">
      {{ t('nzb.completeness.no_incomplete') }}
    </div>

    <div v-else class="season-rows">
      <div v-for="row in visibleSeasons" :key="row.season_number" class="season-row">
        <div class="season-row-meta">
          <button
            type="button"
            class="season-label-btn"
            :class="[`is-${row.status}`, { 'is-active': activeSeason === row.season_number && activeEpisode == null }]"
            :aria-pressed="activeSeason === row.season_number && activeEpisode == null"
            :aria-label="t('nzb.completeness.season_filter_label', { season: formatSeasonLabel(row.season_number) })"
            @click="emit('selectSeason', row.season_number)"
          >
            {{ formatSeasonLabel(row.season_number) }}
          </button>

          <button
            type="button"
            class="pack-icon-btn"
            :class="{ 'has-pack': row.has_season_pack }"
            :aria-label="
              row.has_season_pack
                ? t('nzb.completeness.season_pack_button_active', { n: row.season_number })
                : t('nzb.completeness.season_pack_button_inactive', { n: row.season_number })
            "
            :disabled="!row.has_season_pack"
            @click="emit('selectSeasonPack', row.season_number)"
          >
            <i class="pi pi-box" aria-hidden="true" />
          </button>
        </div>

        <div class="episode-grid">
          <button
            v-for="slot in row.episodes"
            :key="`${row.season_number}-${slot.episode_number}`"
            type="button"
            class="ep-slot-btn"
            :class="[`is-${slot.state}`, { 'is-active': isSlotActive(row.season_number, slot.episode_number) }]"
            :aria-pressed="isSlotActive(row.season_number, slot.episode_number)"
            :aria-label="slotAriaLabel(row.season_number, slot)"
            :title="slotAriaLabel(row.season_number, slot)"
            @click="onSlotClick(row.season_number, slot)"
          >
            {{ slotDisplayNumber(slot) }}
          </button>

          <span v-if="row.truncated && row.hidden_count > 0" class="truncated-badge">
            {{ t('nzb.completeness.hidden_count', { count: row.hidden_count }) }}
          </span>
        </div>

        <div class="season-counter">{{ row.covered_count }}/{{ row.expected_count }}</div>
      </div>
    </div>

    <footer class="completeness-footer">
      <p class="footer-note m-0">
        {{ t('nzb.completeness.footer_hint') }}
        <span v-if="completeness.season_division_note" class="footer-sep"> · {{ completeness.season_division_note }}</span>
      </p>
      <span class="footer-source">{{ countSourceLabel }}</span>
    </footer>
  </section>
</template>

<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import type { EpisodeCompletenessSlot, TitleCompletenessResponse } from '@/services/api/nzbService'

const props = withDefaults(
  defineProps<{
    completeness: TitleCompletenessResponse
    activeSeason?: number | null
    activeEpisode?: number | null
    compact?: boolean
  }>(),
  {
    activeSeason: null,
    activeEpisode: null,
    compact: false,
  },
)

const emit = defineEmits<{
  selectSeason: [season: number]
  selectEpisode: [payload: { season: number; episode: number }]
  selectSeasonPack: [season: number]
  requestMissing: [payload: { season: number; episode: number }]
  clearFilter: []
}>()

const { t } = useI18n()
const uid = useId()
const incompleteId = computed(() => `${uid}-only-incomplete`)
const absoluteId = computed(() => `${uid}-absolute`)

const onlyIncomplete = ref(false)
const showAbsolute = ref(false)

function pad2(n: number): string {
  return String(n).padStart(2, '0')
}

function formatSeasonLabel(seasonNumber: number): string {
  if (seasonNumber === 0) return t('nzb.completeness.specials')
  return t('nzb.completeness.season_short', { n: seasonNumber })
}

function episodeCode(seasonNumber: number, episodeNumber: number): string {
  return `S${pad2(seasonNumber)}E${pad2(episodeNumber)}`
}

const activeFilterCode = computed(() => {
  if (props.activeSeason == null) return ''
  const seasonLabel = formatSeasonLabel(props.activeSeason)
  if (props.activeEpisode != null) {
    return `${seasonLabel}E${pad2(props.activeEpisode)}`
  }
  return seasonLabel
})

const overallPillClass = computed(() => {
  if (props.completeness.completion_percent >= 100 && props.completeness.expected_episodes > 0) return 'is-complete'
  if (props.completeness.seasons.some((s) => s.season_number > 0 && s.status === 'missing')) return 'is-missing'
  return 'is-season-pack'
})

const visibleSeasons = computed(() => {
  if (!onlyIncomplete.value) return props.completeness.seasons
  return props.completeness.seasons.filter((s) => s.status !== 'complete')
})

const countSourceLabel = computed(() => {
  switch (props.completeness.count_source) {
    case 'official':
      return t('nzb.completeness.source_official')
    case 'aired':
      return t('nzb.completeness.source_aired')
    case 'tmdb':
      return t('nzb.completeness.source_tmdb')
    default:
      return t('nzb.completeness.source_inferred')
  }
})

function isSlotActive(season: number, episode: number): boolean {
  return props.activeSeason === season && props.activeEpisode === episode
}

function slotDisplayNumber(slot: EpisodeCompletenessSlot): number {
  if (showAbsolute.value && slot.raw_episode_number != null) {
    return slot.raw_episode_number
  }
  return slot.episode_number
}

function slotStateLabel(state: EpisodeCompletenessSlot['state']): string {
  if (state === 'covered') return t('nzb.completeness.legend_covered')
  if (state === 'season_pack') return t('nzb.completeness.legend_season_pack')
  return t('nzb.completeness.legend_missing')
}

function slotAriaLabel(seasonNumber: number, slot: EpisodeCompletenessSlot): string {
  const num = slotDisplayNumber(slot)
  const code = episodeCode(seasonNumber, slot.episode_number)
  const state = slotStateLabel(slot.state)
  return slot.title ? `${num} (${code}) — ${state} — ${slot.title}` : `${num} (${code}) — ${state}`
}

function onSlotClick(season: number, slot: EpisodeCompletenessSlot) {
  if (slot.state === 'covered') {
    emit('selectEpisode', { season, episode: slot.episode_number })
  } else if (slot.state === 'season_pack') {
    emit('selectSeasonPack', season)
  } else {
    emit('requestMissing', { season, episode: slot.episode_number })
  }
}
</script>

<style scoped>
.completeness-card {
  border-radius: 0.75rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.completeness-card.is-compact {
  padding: 0.85rem;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

.completeness-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.completeness-title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.completeness-heading {
  margin: 0;
  font-size: 0.82rem;
  font-weight: 800;
  letter-spacing: 0.06em;
  color: var(--color-primary);
}

.completeness-pill {
  display: inline-flex;
  align-items: center;
  padding: 0.2rem 0.6rem;
  border-radius: 999px;
  font-size: 0.78rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  color: var(--p-text-color);
}

.completeness-pill.is-complete {
  border-color: color-mix(in srgb, var(--color-primary) 55%, var(--color-border));
  background-color: color-mix(in srgb, var(--color-primary) 14%, var(--color-background-primary));
  color: var(--color-primary);
}

.completeness-pill.is-season-pack {
  border-color: color-mix(in srgb, var(--p-amber-500) 55%, var(--color-border));
  background-color: color-mix(in srgb, var(--p-amber-500) 14%, var(--color-background-primary));
  color: var(--p-amber-500);
}

.completeness-pill.is-missing {
  border-color: color-mix(in srgb, var(--p-red-500) 55%, var(--color-border));
  background-color: color-mix(in srgb, var(--p-red-500) 12%, var(--color-background-primary));
  color: var(--p-red-500);
}

.completeness-legend {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 1rem;
  list-style: none;
  margin: 0;
  padding: 0;
  font-size: 0.76rem;
  color: var(--p-text-muted-color);
}

.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
}

.legend-dot {
  width: 0.55rem;
  height: 0.55rem;
  border-radius: 999px;
  display: inline-block;
  flex-shrink: 0;
}

.legend-dot.is-covered {
  background-color: var(--color-primary);
}

.legend-dot.is-season-pack {
  background-color: var(--p-amber-500);
}

.legend-dot.is-missing {
  background-color: var(--p-red-500);
}

.completeness-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding-top: 0.5rem;
  border-top: 1px solid var(--color-border);
}

.control-checks {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 1rem;
}

.check-pair {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
}

.completeness-checkbox {
  width: 1rem;
  height: 1rem;
  accent-color: var(--color-primary);
  cursor: pointer;
}

.completeness-checkbox:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

.check-label {
  font-size: 0.8rem;
  font-weight: 600;
  color: var(--p-text-color);
  cursor: pointer;
  user-select: none;
}

.control-chips {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.active-filter-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  min-height: 1.65rem;
  padding: 0.15rem 0.55rem;
  border-radius: 999px;
  border: 1px solid var(--color-primary);
  background-color: color-mix(in srgb, var(--color-primary) 16%, var(--color-background-primary));
  color: var(--color-primary);
  font-size: 0.78rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  cursor: pointer;
}

.active-filter-chip:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

.sibling-nav {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem;
}

.sibling-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 2rem;
  min-height: 1.65rem;
  padding: 0.15rem 0.45rem;
  border-radius: 0.4rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  color: var(--p-text-color);
  font-size: 0.76rem;
  font-weight: 700;
  text-decoration: none;
}

.sibling-chip:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.sibling-chip:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

.completeness-empty {
  padding: 0.75rem;
  text-align: center;
  font-size: 0.85rem;
  color: var(--p-text-muted-color);
}

.season-rows {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.season-row {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: start;
  gap: 0.5rem;
  padding: 0.5rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
}

@media (width < 576px) {
  .season-row {
    grid-template-columns: minmax(0, 1fr) auto;
  }

  .episode-grid {
    grid-column: 1 / -1;
    order: 3;
  }
}

.season-row-meta {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  flex-shrink: 0;
}

.season-label-btn {
  min-width: 2.75rem;
  min-height: 1.65rem;
  padding: 0.2rem 0.5rem;
  border-radius: 0.4rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  font-size: 0.78rem;
  font-weight: 800;
  font-variant-numeric: tabular-nums;
  cursor: pointer;
}

.season-label-btn.is-complete {
  color: var(--color-primary);
  border-color: color-mix(in srgb, var(--color-primary) 50%, var(--color-border));
}

.season-label-btn.is-season_pack {
  color: var(--p-amber-500);
  border-color: color-mix(in srgb, var(--p-amber-500) 50%, var(--color-border));
}

.season-label-btn.is-missing {
  color: var(--p-red-500);
  border-color: color-mix(in srgb, var(--p-red-500) 45%, var(--color-border));
}

.season-label-btn.is-active {
  background-color: color-mix(in srgb, var(--color-primary) 18%, var(--color-background-secondary));
  border-color: var(--color-primary);
}

.season-label-btn:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

.pack-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 1.65rem;
  min-height: 1.65rem;
  padding: 0.15rem;
  border-radius: 0.4rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  cursor: pointer;
}

.pack-icon-btn:disabled {
  opacity: 0.45;
  cursor: default;
}

.pack-icon-btn.has-pack {
  border-color: color-mix(in srgb, var(--p-amber-500) 60%, var(--color-border));
  background-color: color-mix(in srgb, var(--p-amber-500) 14%, var(--color-background-secondary));
  color: var(--p-amber-500);
}

.pack-icon-btn:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

.episode-grid {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem;
}

.ep-slot-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 1.65rem;
  min-height: 1.65rem;
  padding: 0.1rem 0.3rem;
  border-radius: 0.35rem;
  border: 1px solid var(--color-border);
  font-size: 0.75rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  line-height: 1;
  cursor: pointer;
}

.ep-slot-btn.is-covered {
  border-color: color-mix(in srgb, var(--color-primary) 55%, var(--color-border));
  background-color: color-mix(in srgb, var(--color-primary) 16%, var(--color-background-secondary));
  color: var(--color-primary);
}

.ep-slot-btn.is-season_pack {
  border-color: color-mix(in srgb, var(--p-amber-500) 55%, var(--color-border));
  background-color: color-mix(in srgb, var(--p-amber-500) 16%, var(--color-background-secondary));
  color: var(--p-amber-500);
}

.ep-slot-btn.is-missing {
  border-color: color-mix(in srgb, var(--p-red-500) 45%, var(--color-border));
  background-color: color-mix(in srgb, var(--p-red-500) 12%, var(--color-background-secondary));
  color: var(--p-red-500);
}

.ep-slot-btn.is-active {
  outline: 2px solid var(--color-primary);
  outline-offset: 1px;
}

.ep-slot-btn:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 2px;
}

@media (pointer: coarse) {
  .ep-slot-btn,
  .pack-icon-btn,
  .season-label-btn,
  .active-filter-chip,
  .sibling-chip {
    min-width: 2rem;
    min-height: 2rem;
  }
}

.truncated-badge {
  display: inline-flex;
  align-items: center;
  padding: 0.15rem 0.45rem;
  border-radius: 0.35rem;
  border: 1px dashed var(--color-border);
  font-size: 0.72rem;
  font-weight: 600;
  color: var(--p-text-muted-color);
  font-variant-numeric: tabular-nums;
}

.season-counter {
  font-size: 0.8rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  color: var(--p-text-color);
  white-space: nowrap;
  padding-top: 0.25rem;
}

.completeness-footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding-top: 0.5rem;
  border-top: 1px solid var(--color-border);
  font-size: 0.74rem;
  color: var(--p-text-muted-color);
}

.footer-source {
  font-weight: 600;
  white-space: nowrap;
}
</style>
