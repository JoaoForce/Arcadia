<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import defaultCover from '@/assets/default_cover'
import { bytesToReadable } from '@/services/helpers'
import { getCards, matchesAnime, localDay, type CatalogCardEntry } from '@/services/animeFeed'
import { listAnimeWatchlist, upsertAnimeWatchlist, searchNzbReleases, type NzbReleaseSummary, type NzbAnimeWatchlistRow } from '@/services/api/nzbService'
import { searchTorrentRequests, type TorrentRequestWithTitleGroupLite } from '@/services/api-schema'
const fulfilled = ref<TorrentRequestWithTitleGroupLite[]>([])
const requestError = ref(false)
const requestsLoading = ref(true)
const recentFailed = ref(false)
const catalogFailed = ref(false)
import { useNotificationsStore } from '@/stores/notifications'
const notifications = useNotificationsStore()
const { locale, t } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const cards = shallowRef<CatalogCardEntry[]>([]),
  recent = ref<NzbReleaseSummary[]>([]),
  list = ref<NzbAnimeWatchlistRow[]>([])
const slide = ref(0),
  loading = ref(true),
  saving = ref(false),
  failed = ref(false),
  saveError = ref(false),
  listFailed = ref(false)
const lookup = (c: CatalogCardEntry) => list.value.find((w) => matchesAnime(w, c.title, c.anilistId))
import { genres, highlights, recommendations } from '@/services/discovery'
const broken = ref<string[]>([])
const featured = computed(() => highlights(cards.value.slice(0, 500).filter((c) => !broken.value.includes(c.key))))
function skipBanner(key: string) {
  broken.value.push(key)
  slide.value = 0
}
const nzbLabel = (count: number) => count + (count === 1 ? ' NZB' : ' NZBs')
const hero = computed(() => featured.value[slide.value] ?? featured.value[0] ?? cards.value.find((c) => c.nzbCount))
const following = computed(() => cards.value.filter((c) => c.nzbCount && lookup(c)))
const enabled = computed(() => hero.value && lookup(hero.value)?.notify_new_releases)
const picks = computed(() => recommendations(cards.value, following.value))
const personal = computed(() => (pt.value ? 'Para você' : 'For you'))
const rails = computed(() =>
  [
    { label: personal.value, items: picks.value.map((x) => x.card) },
    { label: pt.value ? 'Novidades da minha lista' : 'From my list', items: following.value },
    { label: pt.value ? 'Pacotes de temporada' : 'Season packs', items: cards.value.filter((c) => c.hasPack) },
    {
      label: pt.value ? 'Em alta entre as novidades da semana' : 'Trending releases this week',
      items: cards.value.filter((c) => c.popularity > 0).sort((a, b) => b.popularity - a.popularity),
    },
  ].filter((r, i) => r.items.length >= (i === 3 ? 3 : 1)),
)
const todayCount = computed(() => recent.value.filter((r) => localDay(new Date(r.created_at)) === localDay()).length)
let generation = 0
onUnmounted(() => {
  generation++
  requestGeneration++
})
let requestGeneration = 0
function loadRequests() {
  const run = ++requestGeneration
  requestError.value = false
  requestsLoading.value = true
  fulfilled.value = []
  return searchTorrentRequests({ order_by: 'filled_at', order_by_direction: 'desc', include_filled: true, page: 1, page_size: 25 })
    .then((res) => {
      if (run !== requestGeneration) return
      fulfilled.value = res.results.filter((r) => r.torrent_request.torrent_request.filled_by_nzb_id).slice(0, 5)
    })
    .catch(() => {
      if (run === requestGeneration) requestError.value = true
    })
    .finally(() => {
      if (run === requestGeneration) requestsLoading.value = false
    })
}
function load() {
  const run = ++generation
  loading.value = true
  failed.value = false
  listFailed.value = false
  slide.value = 0
  broken.value = []
  saveError.value = false
  loadRequests()
  return Promise.allSettled([getCards(0, true), searchNzbReleases({ category_id: 5070, status: 'approved', limit: 30, offset: 0 }), listAnimeWatchlist()])
    .then(([a, b, c]) => {
      if (run !== generation) return
      cards.value = a.status === 'fulfilled' ? a.value : []
      recent.value = b.status === 'fulfilled' ? b.value.items : []
      list.value = c.status === 'fulfilled' ? c.value : []
      catalogFailed.value = a.status === 'rejected'
      recentFailed.value = b.status === 'rejected'
      listFailed.value = c.status === 'rejected'
      failed.value = catalogFailed.value || recentFailed.value || listFailed.value
    })
    .finally(() => {
      if (run === generation) loading.value = false
    })
}
function toggle(c: CatalogCardEntry) {
  if (saving.value) return
  const old = lookup(c)
  saving.value = true
  saveError.value = false
  return upsertAnimeWatchlist({
    title: old?.title ?? c.title,
    anilist_id: old?.anilist_id ?? c.anilistId,
    status: old?.status,
    watched_episodes: old?.watched_episodes,
    total_episodes: old?.total_episodes,
    notify_new_releases: !old?.notify_new_releases,
  })
    .then((saved) => {
      list.value = [saved, ...list.value.filter((w) => w.id !== saved.id)]
    })
    .catch(() => {
      saveError.value = true
    })
    .finally(() => {
      saving.value = false
    })
}
function fallback(e: Event) {
  const el = e.currentTarget
  if (!(el instanceof HTMLImageElement)) return
  if (el.getAttribute('src') !== defaultCover) el.src = defaultCover
}
onMounted(load)
</script>
<template>
  <div class="discovery">
    <div v-if="loading" role="status" class="loading">{{ pt ? 'Carregando novidades…' : 'Loading…' }}</div>
    <template v-else>
      <p role="alert" v-if="failed">
        {{ pt ? 'Parte dos dados está indisponível.' : 'Some data is unavailable.' }} <button @click="load">{{ pt ? 'Tentar novamente' : 'Retry' }}</button>
      </p>
      <section class="feature" v-if="hero">
        <img v-if="hero.banner && !broken.includes(hero.key)" :key="hero.key" :src="hero.banner" alt="" fetchpriority="high" @error="skipBanner(hero.key)" />
        <div class="copy">
          <small><i class="pi pi-sparkles" /> {{ pt ? 'Destaque do catálogo' : 'Spotlight' }}</small>
          <h1>{{ hero.title }}</h1>
          <div class="genres" v-if="genres(hero.tags).length">{{ genres(hero.tags).slice(0, 3).join(' · ') }}</div>
          <p>{{ [hero.year, hero.formatLabel, ...hero.resolutions.slice(0, 2), nzbLabel(hero.nzbCount)].filter(Boolean).join('  ·  ') }}</p>
          <div class="actions">
            <RouterLink class="primary" :to="hero.href">{{ pt ? 'Ver detalhes' : 'View details' }} <i class="pi pi-arrow-right" /></RouterLink>
            <button :disabled="saving || listFailed" :aria-pressed="!!enabled" @click="toggle(hero)">
              <i :class="enabled ? 'pi pi-check' : 'pi pi-bell'" />
              {{ enabled ? (pt ? 'Alertas ativos' : 'Alerts on') : pt ? 'Ativar alertas' : 'Enable alerts' }}
            </button>
          </div>
          <p role="alert" v-if="saveError">{{ pt ? 'Não foi possível salvar. Tente novamente.' : 'Could not save. Retry.' }}</p>
        </div>
        <div v-if="featured.length > 1" class="dots">
          <button v-for="(item, i) in featured" :key="item.key" :aria-label="item.title" :aria-pressed="i === slide" @click="slide = i" />
        </div>
      </section>
      <h1 v-else>{{ pt ? 'Novidades' : 'Discover' }}</h1>
      <div class="columns">
        <section>
          <header>
            <h2>{{ pt ? 'Últimos NZBs' : 'Latest NZBs' }}</h2>
            <RouterLink to="/nzb">{{ pt ? 'Ver todos' : 'View all' }} ↗</RouterLink>
          </header>
          <RouterLink class="release" v-for="r in recent.slice(0, 6)" :key="r.id" :to="'/nzb/' + r.id">
            <img :src="r.cover_url || cards.find((c) => c.titleGroupId === r.title_group_id)?.cover || defaultCover" alt="" @error="fallback" />
            <div>
              <strong>{{ r.title_group_name || r.clean_title || r.release_name }}</strong>
              <span>{{
                [
                  r.is_batch
                    ? pt
                      ? 'Pacote'
                      : 'Pack'
                    : r.episode != null
                      ? 'E' + String(r.episode).padStart(2, '0')
                      : pt && r.special_kind?.toLowerCase() === 'special'
                        ? 'Especial'
                        : r.special_kind,
                  r.release_group,
                  r.source,
                  r.video_codec,
                ]
                  .filter(Boolean)
                  .join(' · ')
              }}</span>
            </div>
            <span>{{ r.resolution }}</span><span>{{ bytesToReadable(r.total_size_bytes) }}</span
            ><i class="pi pi-angle-right" />
          </RouterLink>
          <p v-if="recentFailed">{{ pt ? 'Não foi possível carregar os últimos NZBs.' : 'Latest releases unavailable.' }}</p>
          <p v-else-if="!recent.length">{{ pt ? 'Nenhum NZB aprovado ainda.' : 'No approved NZBs yet.' }}</p>
        </section>
        <aside>
          <RouterLink class="announcement" v-if="notifications.announcements > 0" to="/forum/sub-category/1"
            ><i class="pi pi-megaphone" /> {{ t('user.announcements', [notifications.announcements]) }} →</RouterLink
          >
          <header>
            <h2>{{ pt ? 'Hoje em Brasília' : 'Today in Brasília' }}</h2>
            <i class="pi pi-calendar" />
          </header>
          <p>
            {{
              todayCount
                ? pt
                  ? 'Há novidades de hoje entre os últimos NZBs.'
                  : 'New releases today.'
                : pt
                  ? 'Consulte as indexações por data.'
                  : 'Browse by date.'
            }}
          </p>
          <RouterLink to="/calendar">{{ pt ? 'Abrir calendário' : 'Calendar' }} →</RouterLink>
          <header>
            <h2>{{ pt ? 'Meus alertas' : 'My alerts' }}</h2>
          </header>
          <button
            v-for="c in following.slice(0, 4)"
            :key="c.key"
            class="alert-row"
            :disabled="saving || listFailed"
            :aria-pressed="!!lookup(c)?.notify_new_releases"
            @click="toggle(c)"
          >
            {{ c.title }}<i :class="lookup(c)?.notify_new_releases ? 'pi pi-bell' : 'pi pi-bell-slash'" />
          </button>
          <p v-if="listFailed || catalogFailed">{{ pt ? 'Não foi possível consultar os alertas.' : 'Could not load alerts.' }}</p>
          <p v-else-if="!list.length">
            {{ pt ? 'Salve um anime no catálogo para acompanhar novidades.' : 'Save a title to follow new releases.' }}
          </p>
          <p v-else-if="!following.length">{{ pt ? 'Nenhuma novidade da sua lista entre os destaques recentes.' : 'No recent highlights from your list.' }}</p>
          <RouterLink to="/anime">{{ pt ? 'Explorar catálogo' : 'Explore catalog' }} →</RouterLink>
        </aside>
      </div>
      <section v-for="rail in rails" :key="rail.label">
        <header>
          <div>
            <h2>{{ rail.label }}</h2>
            <span v-if="rail.label === personal">{{ pt ? 'Gêneros ou formatos em comum com a sua lista' : 'Genres or formats shared with your list' }}</span>
          </div>
        </header>
        <div class="strip">
          <RouterLink v-for="c in rail.items.slice(0, 14)" :key="c.key" :to="c.href"
            ><img loading="lazy" :src="c.cover || defaultCover" alt="" @error="fallback" /><strong>{{ c.title }}</strong
            ><span v-if="rail.label === personal" class="reason">{{ picks.find((x) => x.card.key === c.key)?.reason }}</span
            ><span>{{ [c.year, nzbLabel(c.nzbCount)].filter(Boolean).join(' · ') }}</span></RouterLink
          >
        </div>
      </section>
      <section>
        <header>
          <h2>{{ pt ? 'Pedidos atendidos' : 'Filled requests' }}</h2>
          <RouterLink to="/requests">{{ pt ? 'Ver pedidos' : 'View requests' }} →</RouterLink>
        </header>
        <p v-if="requestsLoading" role="status">{{ pt ? 'Carregando pedidos…' : 'Loading requests…' }}</p>
        <p v-else-if="requestError" role="alert">
          {{ pt ? 'Pedidos indisponíveis.' : 'Requests unavailable.' }} <button @click="loadRequests">{{ pt ? 'Tentar novamente' : 'Retry' }}</button>
        </p>
        <p v-else-if="!fulfilled.length">{{ pt ? 'Nenhum pedido atendido nesta consulta.' : 'No filled requests in these results.' }}</p>
        <RouterLink
          v-for="item in fulfilled"
          :key="item.torrent_request.torrent_request.id"
          :to="'/requests/' + item.torrent_request.torrent_request.id"
          class="alert-row"
          >{{ item.title_group.name }}<i class="pi pi-check-circle"
        /></RouterLink>
      </section>
    </template>
  </div>
</template>
<style scoped>
.discovery {
  display: grid;
  gap: 2rem;
  max-width: 100rem;
  margin: auto;
  grid-template-columns: minmax(0, 1fr);
  padding-bottom: 3rem;
}
.feature,
.loading {
  position: relative;
  isolation: isolate;
  display: flex;
  align-items: center;
  min-height: clamp(18rem, 27vw, 26rem);
  border-radius: 1.2rem;
  overflow: hidden;
  background: var(--p-surface-950);
  color: var(--p-surface-0);
}
.genres,
.reason {
  display: block;
  color: var(--color-primary);
  font-size: 0.9rem;
  margin-top: 0.5rem;
}
.feature img {
  object-position: center 38%;
}
.feature img,
.feature::after {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  z-index: -2;
}
.feature::after {
  content: '';
  background:
    linear-gradient(
      90deg,
      color-mix(in srgb, var(--p-surface-950) 97%, transparent),
      color-mix(in srgb, var(--p-surface-950) 72%, transparent) 31%,
      transparent 80%
    ),
    linear-gradient(0deg, color-mix(in srgb, var(--p-surface-950) 24%, transparent), transparent);
  z-index: -1;
}
.copy,
.loading {
  padding: clamp(1.4rem, 4vw, 4rem);
}
.copy {
  max-width: 60%;
}
small {
  letter-spacing: 0.15em;
  text-transform: uppercase;
  font-weight: 800;
  color: var(--color-primary);
}
h1 {
  font-size: clamp(2rem, 3.6vw, 3.9rem);
  letter-spacing: -0.04em;
  font-weight: 800;
  line-height: 1.06;
  margin: 1rem 0;
  overflow-wrap: anywhere;
}
.actions,
.dots,
header,
.alert-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.actions {
  flex-wrap: wrap;
  margin-top: 1.5rem;
}
button,
.primary {
  border: 1px solid color-mix(in srgb, var(--p-surface-0) 25%, transparent);
  border-radius: 0.65rem;
  padding: 0.75rem 1rem;
  background: color-mix(in srgb, var(--p-surface-950) 75%, transparent);
  color: var(--p-surface-0);
  font: inherit;
  font-weight: 650;
  cursor: pointer;
}
.primary {
  background: var(--color-primary);
  color: var(--p-primary-contrast-color);
}
.actions i {
  margin-inline: 0.25rem;
}
.dots {
  position: absolute;
  right: 2rem;
  bottom: 1rem;
  gap: 0;
}
.dots button {
  border: 0;
  background: transparent;
  padding: 0.6rem 0.28rem;
}
.dots button::before {
  content: '';
  display: block;
  background: color-mix(in srgb, var(--p-surface-0) 60%, transparent);
  width: 0.6rem;
  height: 0.6rem;
  border-radius: 1rem;
  box-shadow: 0 1px 4px color-mix(in srgb, var(--p-surface-950) 40%, transparent);
}
.dots button[aria-pressed='true']::before {
  width: 1.8rem;
  background: var(--color-primary);
}
.columns {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(17rem, 28%);
  gap: 2rem;
}
header,
.alert-row {
  justify-content: space-between;
}
header {
  margin-bottom: 1rem;
}
h2 {
  margin: 0;
  font-weight: 720;
  letter-spacing: -0.025em;
}
.release {
  display: grid;
  grid-template-columns: 2.6rem minmax(0, 1fr) auto 6rem auto;
  align-items: center;
  gap: 1rem;
  border-top: 1px solid var(--color-border);
  padding: 0.65rem 0.2rem;
  color: inherit;
}
.release img {
  width: 100%;
  height: 3.35rem;
  object-fit: cover;
  border-radius: 0.35rem;
}
strong,
span {
  display: block;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
span,
aside p {
  font-size: 0.88rem;
  opacity: 0.77;
}
aside {
  background: var(--color-background-secondary);
  padding: 1.4rem;
  border-radius: 1rem;
  align-self: start;
}
.announcement {
  display: block;
  margin-bottom: 1rem;
  font-size: 0.9rem;
}
aside header:not(:first-of-type) {
  margin-top: 1.5rem;
  border-top: 1px solid var(--color-border);
  padding-top: 1.5rem;
}
.alert-row {
  background: none;
  border: none;
  padding: 0.65rem 0;
  width: 100%;
  color: inherit;
  text-align: left;
}
.alert-row[aria-pressed='true'] i,
.release:hover,
.strip a:hover {
  color: var(--color-primary);
}
.strip {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: clamp(9rem, 13%, 14rem);
  gap: 1rem;
  overflow-x: auto;
  padding-bottom: 1rem;
  scroll-snap-type: x proximity;
}
.strip a {
  color: inherit;
  scroll-snap-align: start;
}
.strip img {
  display: block;
  width: 100%;
  aspect-ratio: 2/3;
  object-fit: cover;
  border-radius: 0.8rem;
  margin-bottom: 0.5rem;
}
@media (width<992px) {
  .columns {
    grid-template-columns: minmax(0, 1fr);
  }
  .copy {
    max-width: 100%;
    padding-top: 11rem;
    padding-bottom: 3rem;
  }
  .feature::after {
    background: linear-gradient(0deg, var(--p-surface-950), color-mix(in srgb, var(--p-surface-950) 76%, transparent) 45%, transparent);
  }
}
@media (width<576px) {
  .release {
    grid-template-columns: 2.4rem minmax(0, 1fr) auto;
    gap: 0.5rem;
  }
  .release > span:last-of-type,
  .release > i {
    display: none;
  }
  .actions {
    gap: 0.5rem;
  }
  .actions > * {
    font-size: 0.84rem;
    padding: 0.65rem;
  }
  .feature h1 {
    font-size: 1.9rem;
  }
}
@media (width<576px) {
  .feature {
    align-items: flex-end;
  }
  .feature img {
    height: clamp(11rem, 52vw, 19rem);
    object-fit: cover;
    object-position: 54% center;
    mask-image: linear-gradient(to bottom, var(--p-surface-950) 68%, transparent);
  }
  .feature::after {
    background: linear-gradient(0deg, var(--p-surface-950) 43%, transparent 75%);
  }
  .feature .copy {
    padding-top: clamp(9rem, 43vw, 15rem);
    width: 100%;
  }
}
</style>
