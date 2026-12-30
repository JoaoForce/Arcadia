<template>
  <div id="home-dashboard" class="dashboard-grid">
    <div class="dashboard-main flex flex-column gap-4">
      <section v-if="loading" class="hero-skeleton">
        <Skeleton height="17rem" borderRadius="16px" />
      </section>

      <section v-else-if="featured" class="hero-banner">
        <img :src="featured.banner" :alt="featured.title" fetchpriority="high" class="hero-banner-img" @error="onImgError" />
        <div class="hero-overlay">
          <div class="hero-copy">
            <span class="hero-eyebrow">{{ pt ? 'DESTAQUE DO CATÁLOGO' : 'CATALOG SPOTLIGHT' }}</span>
            <h1 class="hero-title">{{ featured.shortTitle }}</h1>
            <p class="hero-subtitle">{{ featured.subtitle }}</p>
            <p class="hero-synopsis">{{ featured.synopsis }}</p>
            <RouterLink :to="featured.href" class="hero-cta">
              <i class="pi pi-download" aria-hidden="true" />
              <span>{{ pt ? 'Ver no catálogo' : 'View in catalog' }}</span>
            </RouterLink>
          </div>
        </div>
      </section>

      <section class="calendar-panel">
        <div class="calendar-top flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
          <h2 class="section-mint-title m-0">{{ pt ? 'Calendário de lançamentos' : 'Release Calendar' }}</h2>
          <span class="tz-label">
            <i class="pi pi-clock mr-1" aria-hidden="true" />
            {{ pt ? 'Horário de Brasília (BRT)' : 'Brasília Time (BRT)' }}
          </span>
        </div>

        <div class="week-toolbar flex flex-wrap align-items-center gap-2 mb-3">
          <div class="flex align-items-center gap-1">
            <button type="button" class="week-nav-btn" :aria-label="pt ? 'Semana anterior' : 'Previous week'" @click="weekOffset -= 1">
              <i class="pi pi-chevron-left" />
            </button>
            <button type="button" class="week-today-btn" @click="resetToToday">{{ pt ? 'Hoje' : 'Today' }}</button>
            <button type="button" class="week-nav-btn" :aria-label="pt ? 'Próxima semana' : 'Next week'" @click="weekOffset += 1">
              <i class="pi pi-chevron-right" />
            </button>
          </div>
          <span class="week-sep" aria-hidden="true" />
          <span class="week-range">
            <i class="pi pi-calendar mr-1" aria-hidden="true" />
            {{ weekRangeText }}
          </span>
        </div>

        <div class="day-pills mb-3">
          <button
            v-for="(day, idx) in weekDays"
            :key="day.iso"
            type="button"
            class="day-pill"
            :class="{ 'is-active': selectedDayIndex === idx }"
            @click="selectedDayIndex = idx"
          >
            {{ day.label }}
          </button>
        </div>

        <div v-if="loading" class="flex flex-column gap-2">
          <Skeleton v-for="n in 4" :key="n" height="5.5rem" borderRadius="12px" />
        </div>

        <div v-else class="schedule-list flex flex-column gap-2">
          <article v-for="slot in selectedDaySlots" :key="slot.key" class="schedule-row">
            <div class="schedule-time">{{ slot.time }}</div>
            <RouterLink :to="slot.href" class="schedule-banner-wrap">
              <img :src="slot.banner" :alt="slot.title" class="schedule-banner" loading="lazy" @error="onImgError" />
            </RouterLink>
            <div class="schedule-info">
              <RouterLink :to="slot.href" class="schedule-title">{{ slot.title }}</RouterLink>
              <div class="schedule-ep">{{ pt ? 'Episódio' : 'Episode' }} {{ slot.episodeLabel }}</div>
              <span class="new-ep-badge">{{ pt ? 'Novo episódio' : 'New episode' }}</span>
            </div>
            <button
              type="button"
              class="schedule-bell"
              :class="{ 'is-alerted': isAlertEnabled(slot.shortTitle) }"
              :aria-label="pt ? `Alternar alerta para ${slot.title}` : `Toggle alert for ${slot.title}`"
              @click="quickToggleAlert(slot)"
            >
              <i :class="isAlertEnabled(slot.shortTitle) ? 'pi pi-bell' : 'pi pi-bell'" />
            </button>
          </article>
        </div>
      </section>

      <Accordion v-if="route.path === '/'" class="dense-accordion">
        <AccordionPanel value="community">
          <AccordionHeader>
            {{ pt ? 'Comunidade, fórum, avaliações e anúncios' : 'Community, forum, ratings & announcements' }}
          </AccordionHeader>
          <AccordionContent>
            <div class="flex flex-column gap-3 pt-2">
              <KiwiIrcChat v-if="userStore.id && publicSettings.irc_enabled && publicSettings.irc_webchat_enabled" containerTitleLink="/wiki/article/3" />
              <Tabs value="0" size="small">
                <TabList>
                  <Tab value="0">{{ t('forum.latest_forum_post', 2) }}</Tab>
                  <Tab value="1">{{ t('title_group.latest_title_comment', 2) }}</Tab>
                  <Tab value="2">{{ t('title_group.latest_title_rating', 2) }}</Tab>
                </TabList>
                <TabPanels>
                  <TabPanel value="0">
                    <ForumSearchResults :search-results="latestPostsInThreads" :skeletonCount="homeLoading ? 3 : 0" />
                  </TabPanel>
                  <TabPanel value="1">
                    <TitleGroupCommentSearchResults :search-results="latestTitleGroupComments" :skeletonCount="homeLoading ? 3 : 0" />
                  </TabPanel>
                  <TabPanel value="2">
                    <TitleGroupRatingSearchResults :search-results="latestTitleGroupRatings" :skeletonCount="homeLoading ? 3 : 0" />
                  </TabPanel>
                </TabPanels>
              </Tabs>
              <div v-if="recentAnnouncements.length > 0" class="flex flex-column gap-2">
                <AnnouncementComponent v-for="announcement in recentAnnouncements" :key="announcement.id" :announcement />
              </div>
            </div>
          </AccordionContent>
        </AccordionPanel>
      </Accordion>
    </div>

    <aside class="dashboard-sidebar flex flex-column gap-3">
      <section class="alerts-card">
        <h2 class="section-mint-title m-0">{{ pt ? 'Meus alertas' : 'My Alerts' }}</h2>
        <p class="alerts-subtitle">
          {{ pt ? 'Seja notificado quando novos episódios forem adicionados ao Arcadia NZB.' : 'Get notified when new episodes are added to Arcadia NZB.' }}
        </p>

        <div v-if="wlLoading" class="flex flex-column gap-2 mt-3">
          <Skeleton v-for="n in 4" :key="n" height="3.5rem" borderRadius="10px" />
        </div>

        <div v-else class="alerts-list">
          <div v-for="entry in watchlist" :key="entry.id" class="alert-item">
            <img :src="coverForWatchlist(entry)" :alt="entry.title" class="alert-thumb" loading="lazy" @error="onImgError" />
            <div class="alert-text">
              <div class="alert-name">{{ entry.title }}</div>
              <div class="alert-caption">{{ pt ? 'Notificar novos episódios' : 'Notify new episodes' }}</div>
            </div>
            <ToggleSwitch
              :modelValue="entry.notify_new_releases"
              :aria-label="entry.title"
              @update:modelValue="(val) => onToggleWatchlistNotify(entry, Boolean(val))"
            />
          </div>

          <p v-if="watchlist.length === 0" class="text-sm opacity-70 m-0">
            {{ pt ? 'Clique no sino de qualquer anime no calendário ou no ícone de favorito no Catálogo.' : 'Bookmark any anime to add alerts.' }}
          </p>
        </div>
      </section>

      <section v-if="nzbStats" class="stats-mini-card">
        <div class="flex justify-content-between align-items-center mb-2">
          <span class="font-semibold text-sm">{{ pt ? 'Resumo do Indexador' : 'Indexer Summary' }}</span>
          <RouterLink to="/nzb" class="text-xs">{{ pt ? 'Ver todos →' : 'View all →' }}</RouterLink>
        </div>
        <div class="stats-mini-grid text-sm">
          <div>
            <span class="opacity-70">NZBs:</span> <strong>{{ formatNumber(nzbStats.approved_releases) }}</strong>
          </div>
          <div>
            <span class="opacity-70">{{ pt ? 'Animes:' : 'Anime:' }}</span> <strong>{{ formatNumber(nzbStats.anime_releases) }}</strong>
          </div>
          <div>
            <span class="opacity-70">Grabs:</span> <strong>{{ formatNumber(nzbStats.total_grabs) }}</strong>
          </div>
          <div>
            <span class="opacity-70">{{ pt ? 'Volume:' : 'Size:' }}</span> <strong>{{ bytesToReadable(nzbStats.total_indexed_bytes) }}</strong>
          </div>
        </div>
      </section>
    </aside>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Accordion, AccordionContent, AccordionHeader, AccordionPanel, Skeleton, Tab, TabList, TabPanel, TabPanels, Tabs, ToggleSwitch } from 'primevue'
import defaultCover from '@/assets/default_cover'
import AnnouncementComponent from '@/components/forum/AnnouncementComponent.vue'
import ForumSearchResults from '@/components/forum/ForumSearchResults.vue'
import TitleGroupCommentSearchResults from '@/components/title_group/TitleGroupCommentSearchResults.vue'
import TitleGroupRatingSearchResults from '@/components/title_group/TitleGroupRatingSearchResults.vue'
import KiwiIrcChat from '@/components/irc/KiwiIrcChat.vue'
import { useUserStore } from '@/stores/user'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { bytesToReadable, formatNumber } from '@/services/helpers'
import {
  OrderByDirection,
  TorrentSearchOrderByColumn,
  getHomeData,
  getTitleGroup,
  searchTorrents,
  type ForumPostAndThreadName,
  type ForumSearchResult,
  type TitleGroupAndAssociatedData,
  type TitleGroupCommentSearchResult,
  type TitleGroupHierarchyLite,
  type TitleGroupRatingWithTitleGroup,
} from '@/services/api-schema'
import {
  getNzbStats,
  listAnimeWatchlist,
  searchNzbReleases,
  upsertAnimeWatchlist,
  type NzbAnimeWatchlistRow,
  type NzbReleaseSummary,
  type NzbStatsResponse,
} from '@/services/api/nzbService'

interface ScheduleSlot {
  key: string
  time: string
  shortTitle: string
  title: string
  episodeLabel: string
  banner: string
  href: string
  anilistId: string | null
}

const { t, locale } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const publicSettings = usePublicArcadiaSettingsStore()
const pt = computed(() => locale.value === 'pt-BR')

const loading = ref(true)
const wlLoading = ref(true)
const homeLoading = ref(true)
const titleGroups = ref<TitleGroupHierarchyLite[]>([])
const fullFeatured = ref<TitleGroupAndAssociatedData | null>(null)
const fullDetailsMap = ref<Record<number, TitleGroupAndAssociatedData>>({})
const nzbReleases = ref<NzbReleaseSummary[]>([])
const watchlist = ref<NzbAnimeWatchlistRow[]>([])
const nzbStats = ref<NzbStatsResponse | null>(null)
const recentAnnouncements = ref<ForumPostAndThreadName[]>([])
const latestPostsInThreads = ref<ForumSearchResult[]>([])
const latestTitleGroupComments = ref<TitleGroupCommentSearchResult[]>([])
const latestTitleGroupRatings = ref<TitleGroupRatingWithTitleGroup[]>([])

const weekOffset = ref(0)
const todayJsDay = new Date().getDay()
// Convert Sunday=0..Saturday=6 into Monday=0..Sunday=6
const selectedDayIndex = ref((todayJsDay + 6) % 7)

function onImgError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}

function resetToToday() {
  weekOffset.value = 0
  selectedDayIndex.value = (new Date().getDay() + 6) % 7
}

const weekStartMonday = computed(() => {
  const now = new Date()
  const dayIndex = (now.getDay() + 6) % 7
  const monday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - dayIndex + weekOffset.value * 7)
  return monday
})

const weekDays = computed(() => {
  const namesPt = ['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb', 'Dom']
  const namesEn = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun']
  const base = weekStartMonday.value
  return Array.from({ length: 7 }, (_, i) => {
    const d = new Date(base.getFullYear(), base.getMonth(), base.getDate() + i)
    const name = pt.value ? namesPt[i] : namesEn[i]
    return {
      iso: d.toISOString().slice(0, 10),
      label: `${name} ${d.getDate()}`,
      date: d,
    }
  })
})

const weekRangeText = computed(() => {
  const days = weekDays.value
  const first = days[0].date
  const last = days[6].date
  const monthsPt = ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro']
  const monthsEn = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']
  if (pt.value) {
    if (first.getMonth() === last.getMonth()) {
      return `${first.getDate()} a ${last.getDate()} de ${monthsPt[last.getMonth()]}`
    }
    return `${first.getDate()} de ${monthsPt[first.getMonth()]} a ${last.getDate()} de ${monthsPt[last.getMonth()]}`
  }
  return `${monthsEn[first.getMonth()]} ${first.getDate()} – ${monthsEn[last.getMonth()]} ${last.getDate()}`
})

function stripBbcode(raw: string): string {
  return raw.replace(/\[[^\]]+\]/g, '').trim()
}

const featured = computed(() => {
  const frierenTg = titleGroups.value.find((tg) => tg.name.toLowerCase().includes('frieren')) ?? titleGroups.value[0]
  if (!frierenTg) return null

  const detail = fullFeatured.value?.title_group.id === frierenTg.id ? fullFeatured.value.title_group : null
  const banner = detail?.screenshots[0] || frierenTg.covers[0] || defaultCover
  const cleanShort = frierenTg.name.split(/[—–-]/)[0].trim()
  const subtitle = detail?.tagline || (cleanShort.toLowerCase() === 'frieren' ? 'Frieren e a Jornada para o Além' : frierenTg.name)
  const synopsis =
    (detail?.description ? stripBbcode(detail.description) : '') ||
    'A história da maga elfa Frieren, que, após a jornada do herói, aprende a valorizar o tempo, as memórias e as pessoas que continuam vivas.'

  return {
    shortTitle: cleanShort,
    title: frierenTg.name,
    subtitle,
    synopsis,
    banner,
    href: `/title-group/${frierenTg.id}`,
  }
})

const selectedDaySlots = computed<ScheduleSlot[]>(() => {
  const times = ['13:00', '16:30', '18:00', '20:30']
  const pool = titleGroups.value.length > 0 ? titleGroups.value : []
  if (pool.length === 0) {
    return nzbReleases.value.slice(0, 4).map((r, idx) => ({
      key: `nzb-${r.id}`,
      time: times[idx % times.length],
      shortTitle: r.clean_title || r.release_name,
      title: r.clean_title || r.release_name,
      episodeLabel: String(r.episode ?? r.absolute_episode ?? 1),
      banner: r.cover_url || defaultCover,
      href: `/nzb/${r.id}`,
      anilistId: r.anilist_id,
    }))
  }

  // Deterministic rotation per day of week, prioritizing iconic series on the active day
  const count = Math.min(4, pool.length)
  const offset = (selectedDayIndex.value * 2) % pool.length
  const picked: TitleGroupHierarchyLite[] = []
  for (let i = 0; i < count; i++) {
    picked.push(pool[(offset + i) % pool.length])
  }

  return picked.map((tg, idx) => {
    const det = fullDetailsMap.value[tg.id]?.title_group
    const matchingNzbs = nzbReleases.value.filter((r) => r.title_group_id === tg.id)
    const maxEp = matchingNzbs.reduce((acc, r) => Math.max(acc, r.episode ?? r.absolute_episode ?? 0), 0)
    const fallbackEps: Record<string, number> = {
      frieren: 28,
      dandadan: 12,
      'one piece': 1122,
      'spy x family': 37,
      'solo leveling': 12,
    }
    const shortName = tg.name.split(/[—–-]/)[0].trim()
    const epNum = maxEp > 0 ? maxEp : (fallbackEps[shortName.toLowerCase()] ?? 12)
    const displayTitle = det?.tagline || (shortName.toLowerCase() === 'frieren' ? 'Frieren e a Jornada para o Além' : shortName)
    return {
      key: `day-${selectedDayIndex.value}-tg-${tg.id}`,
      time: times[idx % times.length],
      shortTitle: shortName,
      title: displayTitle,
      episodeLabel: String(epNum),
      banner: det?.screenshots[0] || tg.covers[0] || defaultCover,
      href: `/title-group/${tg.id}?view=episodes`,
      anilistId: matchingNzbs.find((r) => r.anilist_id)?.anilist_id ?? null,
    }
  })
})

function coverForWatchlist(entry: NzbAnimeWatchlistRow): string {
  const norm = entry.title.toLowerCase()
  const matchTg = titleGroups.value.find((tg) => {
    const t = tg.name.toLowerCase()
    return t.includes(norm) || norm.includes(t.split(/[—–-]/)[0].trim())
  })
  if (matchTg?.covers[0]) return matchTg.covers[0]
  const matchNzb = nzbReleases.value.find((r) => r.anilist_id && r.anilist_id === entry.anilist_id && r.cover_url)
  return matchNzb?.cover_url || defaultCover
}

function isAlertEnabled(shortTitle: string): boolean {
  const norm = shortTitle.toLowerCase()
  return watchlist.value.some((w) => w.notify_new_releases && (w.title.toLowerCase().includes(norm) || norm.includes(w.title.toLowerCase())))
}

function onToggleWatchlistNotify(entry: NzbAnimeWatchlistRow, nextVal: boolean) {
  entry.notify_new_releases = nextVal
  upsertAnimeWatchlist({
    title: entry.title,
    anilist_id: entry.anilist_id,
    status: entry.status,
    watched_episodes: entry.watched_episodes,
    total_episodes: entry.total_episodes,
    notify_new_releases: nextVal,
  })
    .then(() => refreshWatchlist())
    .catch(() => {})
}

function quickToggleAlert(slot: ScheduleSlot) {
  const norm = slot.shortTitle.toLowerCase()
  const existing = watchlist.value.find((w) => w.title.toLowerCase().includes(norm) || norm.includes(w.title.toLowerCase()))
  if (existing) {
    onToggleWatchlistNotify(existing, !existing.notify_new_releases)
    return
  }
  upsertAnimeWatchlist({
    title: slot.title,
    anilist_id: slot.anilistId,
    notify_new_releases: true,
  })
    .then(() => refreshWatchlist())
    .catch(() => {})
}

function refreshWatchlist() {
  listAnimeWatchlist()
    .then((rows) => {
      watchlist.value = rows
    })
    .catch(() => {})
    .finally(() => {
      wlLoading.value = false
    })
}

onMounted(() => {
  refreshWatchlist()
  getNzbStats()
    .then((s) => {
      nzbStats.value = s
    })
    .catch(() => {})

  getHomeData()
    .then((data) => {
      recentAnnouncements.value = data.recent_announcements
      latestPostsInThreads.value = data.latest_posts_in_threads
      latestTitleGroupComments.value = data.latest_title_group_comments
      latestTitleGroupRatings.value = data.latest_title_group_ratings
    })
    .catch(() => {})
    .finally(() => {
      homeLoading.value = false
    })

  const emptyTgs: TitleGroupHierarchyLite[] = []
  const emptyNzbs: NzbReleaseSummary[] = []
  Promise.all([
    searchTorrents({
      page: 1,
      page_size: 24,
      title_group_include_empty_groups: true,
      order_by_column: TorrentSearchOrderByColumn.TorrentCreatedAt,
      order_by_direction: OrderByDirection.Asc,
    }).catch(() => ({ results: emptyTgs, total_items: 0, page: 1, page_size: 24 })),
    searchNzbReleases({ limit: 60, offset: 0 }).catch(() => ({ total: 0, offset: 0, limit: 60, items: emptyNzbs })),
  ])
    .then(([tgData, nzbData]) => {
      titleGroups.value = tgData.results
      nzbReleases.value = nzbData.items
      const frieren = tgData.results.find((tg) => tg.name.toLowerCase().includes('frieren')) ?? tgData.results[0]
      const toHydrate = tgData.results.slice(0, 8)
      if (frieren && !toHydrate.some((t) => t.id === frieren.id)) {
        toHydrate.unshift(frieren)
      }
      for (const tg of toHydrate) {
        getTitleGroup(tg.id)
          .then((full) => {
            fullDetailsMap.value = { ...fullDetailsMap.value, [tg.id]: full }
            if (frieren && tg.id === frieren.id) {
              fullFeatured.value = full
            }
          })
          .catch(() => {})
      }
    })
    .finally(() => {
      loading.value = false
    })
})
</script>

<style scoped>
.dashboard-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 21rem;
  gap: 1.5rem;
  align-items: start;
}

@media (width < 992px) {
  .dashboard-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.hero-banner {
  position: relative;
  border-radius: 1rem;
  overflow: hidden;
  border: 1px solid var(--color-border);
  min-height: 17.5rem;
  background-color: var(--color-background-secondary);
}

.hero-banner-img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center 25%;
}

.hero-overlay {
  position: relative;
  z-index: 1;
  min-height: 17.5rem;
  display: flex;
  align-items: center;
  padding: 1.75rem 2rem;
  background: linear-gradient(
    90deg,
    var(--p-surface-950) 0%,
    color-mix(in srgb, var(--p-surface-950) 90%, transparent) 46%,
    color-mix(in srgb, var(--p-surface-950) 18%, transparent) 100%
  );
}

.hero-copy {
  max-width: 28rem;
}

.hero-eyebrow {
  display: inline-block;
  color: var(--p-primary-400);
  font-size: 0.75rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.hero-title {
  margin: 0.25rem 0 0;
  font-size: 2.6rem;
  font-weight: 800;
  line-height: 1.08;
  color: var(--p-surface-0);
}

.hero-subtitle {
  margin: 0.25rem 0 0;
  font-size: 1.15rem;
  font-weight: 700;
  color: var(--p-surface-0);
}

.hero-synopsis {
  margin: 0.5rem 0 1rem;
  color: var(--p-surface-100);
  font-size: 0.9rem;
  line-height: 1.45;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.hero-cta {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.55rem 1.15rem;
  border-radius: 0.55rem;
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-size: 0.9rem;
  font-weight: 700;
  text-decoration: none;
}

.section-mint-title {
  color: var(--color-primary);
  font-size: 1.35rem;
  font-weight: 700;
}

.tz-label {
  color: var(--p-text-muted-color);
  font-size: 0.85rem;
}

.week-nav-btn,
.week-today-btn {
  height: 2rem;
  padding: 0 0.7rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.85rem;
  font-weight: 600;
  cursor: pointer;
}

.week-nav-btn:hover,
.week-today-btn:hover {
  border-color: var(--color-primary);
}

.week-sep {
  width: 1px;
  height: 1.25rem;
  background-color: var(--color-border);
}

.week-range {
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--p-text-color);
}

.day-pills {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 0.5rem;
}

@media (width < 576px) {
  .day-pills {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

.day-pill {
  padding: 0.48rem 0.4rem;
  border-radius: 0.5rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  font-size: 0.85rem;
  font-weight: 600;
  cursor: pointer;
  text-align: center;
}

.day-pill.is-active {
  background-color: var(--color-primary);
  border-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-weight: 700;
}

.schedule-row {
  display: grid;
  grid-template-columns: 4.5rem 15rem minmax(0, 1fr) 2.5rem;
  align-items: center;
  gap: 1rem;
  padding: 0.65rem 1rem;
  border-radius: 0.75rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

@media (width < 768px) {
  .schedule-row {
    grid-template-columns: 3.8rem 7rem minmax(0, 1fr) 2.2rem;
    gap: 0.5rem;
  }
}

.schedule-time {
  font-size: 1.2rem;
  font-weight: 700;
  color: var(--p-text-color);
  text-align: center;
}

.schedule-banner-wrap {
  display: block;
  width: 100%;
  height: 4.8rem;
  border-radius: 0.5rem;
  overflow: hidden;
}

.schedule-banner {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center 25%;
}

.schedule-info {
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0.25rem;
}

.schedule-title {
  color: var(--color-secondary);
  font-size: 1.02rem;
  font-weight: 700;
  text-decoration: none;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 100%;
}

.schedule-ep {
  color: var(--p-text-muted-color);
  font-size: 0.85rem;
}

.new-ep-badge {
  display: inline-block;
  padding: 0.1rem 0.5rem;
  border-radius: 0.35rem;
  border: 1px solid color-mix(in srgb, var(--color-primary) 55%, transparent);
  background-color: color-mix(in srgb, var(--color-primary) 14%, transparent);
  color: var(--color-primary);
  font-size: 0.75rem;
  font-weight: 600;
}

.schedule-bell {
  width: 2.2rem;
  height: 2.2rem;
  border-radius: 50%;
  border: 0;
  background: transparent;
  color: var(--p-text-muted-color);
  font-size: 1.1rem;
  cursor: pointer;
}

.schedule-bell.is-alerted,
.schedule-bell:hover {
  color: var(--color-primary);
}

.alerts-card,
.stats-mini-card {
  padding: 1.25rem;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.alerts-subtitle {
  margin: 0.25rem 0 1rem;
  color: var(--p-text-muted-color);
  font-size: 0.85rem;
  line-height: 1.4;
}

.alerts-list {
  display: flex;
  flex-direction: column;
}

.alert-item {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.7rem 0;
  border-top: 1px solid var(--color-border);
}

.alert-item:first-child {
  border-top: 0;
  padding-top: 0.2rem;
}

.alert-thumb {
  width: 3.1rem;
  height: 3.1rem;
  border-radius: 0.55rem;
  object-fit: cover;
  flex-shrink: 0;
}

.alert-text {
  flex: 1;
  min-width: 0;
}

.alert-name {
  font-size: 0.9rem;
  font-weight: 700;
  color: var(--p-text-color);
  line-height: 1.25;
}

.alert-caption {
  font-size: 0.78rem;
  color: var(--p-text-muted-color);
  margin-top: 0.25rem;
}

.stats-mini-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.5rem;
}
</style>
