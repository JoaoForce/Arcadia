<template>
  <section class="inbox">
    <header>
      <h1>{{ t('notification.notification', 2) }}</h1>
      <p>{{ t('notification.subtitle') }}</p>
    </header>
    <div class="layout">
      <nav :aria-label="t('notification.categories')">
        <section v-for="group in visibleGroups" :key="group.label">
          <h3>{{ t('notification.' + group.label) }}</h3>
          <RouterLink
            v-for="tab in group.items"
            :key="tab"
            :to="{ query: { ...router.currentRoute.value.query, tab } }"
            :aria-current="currentTab === tab ? 'page' : undefined"
            :class="{ selected: currentTab === tab }"
          >
            <i :class="'pi pi-' + icons[tab]" aria-hidden="true" />{{ t('notification.' + tab) }}
            <Badge v-if="unreadCounts[tab]" :value="unreadCounts[tab]" />
          </RouterLink>
        </section>
      </nav>
      <select
        :aria-label="t('notification.categories')"
        :value="currentTab"
        @change="router.push({ query: { ...router.currentRoute.value.query, tab: ($event.target as HTMLSelectElement).value } })"
      >
        <optgroup v-for="group in visibleGroups" :key="group.label" :label="t('notification.' + group.label)">
          <option v-for="tab in group.items" :key="tab" :value="tab">
            {{ t('notification.' + tab) }}{{ unreadCounts[tab] ? ' (' + unreadCounts[tab] + ')' : '' }}
          </option>
        </optgroup>
      </select>
      <section class="panel" aria-labelledby="category">
        <div class="toolbar">
          <h2 id="category"><i :class="'pi pi-' + icons[currentTab]" aria-hidden="true" />{{ t('notification.' + currentTab) }}</h2>
          <Button
            v-if="isPageReady && currentTab !== 'announce_errors'"
            :label="t('notification.mark_all_as_read')"
            icon="pi pi-check"
            size="small"
            outlined
            :disabled="!unreadCounts[currentTab]"
            @click="markAllAsRead(currentTab)"
          />
        </div>
        <div class="results">
          <div v-if="loadFailed" role="alert">{{ t('notification.failed') }} <Button :label="t('notification.retry')" @click="load" /></div>
          <SkeletonList v-else-if="!isPageReady" :count="5" height="2rem" class="gap-2" />
          <div v-else-if="!notifications[currentTab].length" class="empty" role="status">
            <div class="symbol"><i :class="'pi pi-' + icons[currentTab]" aria-hidden="true" /><i class="pi pi-check-circle" aria-hidden="true" /></div>
            <h3>{{ t(currentTab === 'mentions' ? 'notification.empty_mentions' : 'notification.no_notification') }}</h3>
            <p v-if="currentTab === 'mentions'">{{ t('notification.mentions_hint') }}</p>
            <RouterLink v-if="currentTab === 'mentions'" to="/forum"
              >{{ t('notification.open_forum') }} <i class="pi pi-arrow-right" aria-hidden="true"
            /></RouterLink>
          </div>
          <template v-else
            ><MentionsNotifications v-if="currentTab === 'mentions'" :notifications="notifications.mentions" />
            <ForumSubCategoryThreadsNotifications
              v-else-if="currentTab === 'forum_sub_category_threads'"
              :notifications="notifications.forum_sub_category_threads" />
            <ForumThreadPostsNotifications v-else-if="currentTab === 'forum_thread_posts'" :notifications="notifications.forum_thread_posts" />
            <TitleGroupCommentsNotifications v-else-if="currentTab === 'title_group_comments'" :notifications="notifications.title_group_comments" />
            <TitleGroupTorrentsNotifications v-else-if="currentTab === 'title_group_torrents'" :notifications="notifications.title_group_torrents" />
            <ReseedRequestsNotifications v-else-if="currentTab === 'reseed_requests'" :notifications="notifications.reseed_requests" />
            <ArtistTitleGroupsNotifications v-else-if="currentTab === 'artist_title_groups'" :notifications="notifications.artist_title_groups" />
            <CollagesNotifications v-else-if="currentTab === 'collages'" :notifications="notifications.collages" />
            <TorrentRequestCommentsNotifications
              v-else-if="currentTab === 'torrent_request_comments'"
              :notifications="notifications.torrent_request_comments" />
            <TorrentDeletionsNotifications v-else-if="currentTab === 'torrent_deletions'" :notifications="notifications.torrent_deletions" />
            <HitAndRunsNotifications v-else-if="currentTab === 'hit_and_runs'" :notifications="notifications.hit_and_runs" />
            <AnnounceErrorsNotifications v-else-if="currentTab === 'announce_errors'" :notifications="notifications.announce_errors"
          /></template>
        </div>
      </section>
    </div>
  </section>
</template>
<script setup lang="ts">
import { Badge, Button } from 'primevue'
import MentionsNotifications from '@/components/notification/MentionsNotifications.vue'
import ForumSubCategoryThreadsNotifications from '@/components/notification/ForumSubCategoryThreadsNotifications.vue'
import ForumThreadPostsNotifications from '@/components/notification/ForumThreadPostsNotifications.vue'
import TitleGroupCommentsNotifications from '@/components/notification/TitleGroupCommentsNotifications.vue'
import TitleGroupTorrentsNotifications from '@/components/notification/TitleGroupTorrentsNotifications.vue'
import ReseedRequestsNotifications from '@/components/notification/ReseedRequestsNotifications.vue'
import ArtistTitleGroupsNotifications from '@/components/notification/ArtistTitleGroupsNotifications.vue'
import CollagesNotifications from '@/components/notification/CollagesNotifications.vue'
import TorrentRequestCommentsNotifications from '@/components/notification/TorrentRequestCommentsNotifications.vue'
import TorrentDeletionsNotifications from '@/components/notification/TorrentDeletionsNotifications.vue'
import HitAndRunsNotifications from '@/components/notification/HitAndRunsNotifications.vue'
import AnnounceErrorsNotifications from '@/components/notification/AnnounceErrorsNotifications.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import { useI18n } from 'vue-i18n'
import { onMounted, computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { getNotifications, markAllNotificationsAsRead, type NotificationKind, type Notifications } from '@/services/api-schema'
import { useNotificationsStore } from '@/stores/notifications'

const { t } = useI18n()
const router = useRouter()

import { legacyTracker } from '@/services/legacy'
const groups = [
  { label: 'community', items: ['mentions', 'forum_sub_category_threads', 'forum_thread_posts'] },
  { label: 'catalog', items: ['title_group_comments', 'artist_title_groups', 'collages', 'torrent_request_comments'] },
  { label: 'tracker', items: ['title_group_torrents', 'reseed_requests', 'torrent_deletions', 'hit_and_runs', 'announce_errors'] },
] as const
const tabs = groups.flatMap((group) => [...group.items])
const isPageReady = ref(false)
type Tab = (typeof tabs)[number]
const currentTab = computed(() => tabs.find((tab) => tab === router.currentRoute.value.query.tab) ?? 'mentions')
const icons: Record<Tab, string> = {
  mentions: 'at',
  forum_sub_category_threads: 'comments',
  forum_thread_posts: 'comment',
  title_group_comments: 'star',
  title_group_torrents: 'folder-open',
  reseed_requests: 'refresh',
  artist_title_groups: 'users',
  collages: 'th-large',
  torrent_request_comments: 'inbox',
  torrent_deletions: 'trash',
  hit_and_runs: 'exclamation-triangle',
  announce_errors: 'server',
}
const loadFailed = ref(false)
function load() {
  loadFailed.value = false
  getNotifications(false)
    .then((data) => {
      notifications.value = data
      isPageReady.value = true
    })
    .catch(() => {
      loadFailed.value = true
    })
}
onMounted(load)

const notifications = ref<Notifications>({
  forum_sub_category_threads: [],
  forum_thread_posts: [],
  title_group_comments: [],
  title_group_torrents: [],
  reseed_requests: [],
  artist_title_groups: [],
  torrent_request_comments: [],
  staff_pm_messages: [],
  torrent_deletions: [],
  collages: [],
  announce_errors: [],
  mentions: [],
  hit_and_runs: [],
})

const unreadCounts = computed(() => ({
  mentions: notifications.value.mentions.filter((n) => !n.read_status).length,
  forum_sub_category_threads: notifications.value.forum_sub_category_threads.filter((n) => !n.read_status).length,
  forum_thread_posts: notifications.value.forum_thread_posts.filter((n) => !n.read_status).length,
  title_group_comments: notifications.value.title_group_comments.filter((n) => !n.read_status).length,
  title_group_torrents: notifications.value.title_group_torrents.filter((n) => !n.read_status).length,
  reseed_requests: notifications.value.reseed_requests.filter((n) => !n.read_status).length,
  artist_title_groups: notifications.value.artist_title_groups.filter((n) => !n.read_status).length,
  collages: notifications.value.collages.filter((n) => !n.read_status).length,
  torrent_request_comments: notifications.value.torrent_request_comments.filter((n) => !n.read_status).length,
  torrent_deletions: notifications.value.torrent_deletions.filter((n) => !n.read_status).length,
  hit_and_runs: notifications.value.hit_and_runs.filter((n) => !n.read_status).length,
  // announce errors have no read status, they are removed once resolved
  announce_errors: notifications.value.announce_errors.length,
}))

// Keep existing events reachable without advertising inactive tracker features.
const visibleGroups = computed(() =>
  groups
    .map((group) => ({
      label: group.label,
      items: tabs.filter(
        (tab) =>
          group.items.some((item) => item === tab) && (legacyTracker || group.label !== 'tracker' || unreadCounts.value[tab] > 0 || currentTab.value === tab),
      ),
    }))
    .filter((group) => group.items.length > 0),
)

const notificationsStore = useNotificationsStore()

// the page only lists unread notifications, so the marked ones are removed from it
const markAllAsRead = (kind: NotificationKind) => {
  markAllNotificationsAsRead(kind).then(() => {
    notifications.value[kind] = []
    notificationsStore[kind] = 0
  })
}
</script>
<style scoped>
.inbox {
  margin: 1rem 0 2rem;
}
h1,
h2,
h3,
p {
  margin: 0;
}
h1 {
  font-size: 1.85rem;
  color: var(--color-primary);
}
p {
  color: var(--p-text-muted-color);
  margin-top: 0.5rem;
  line-height: 1.55;
}
.layout {
  display: grid;
  grid-template-columns: 18rem minmax(0, 1fr);
  gap: 1rem;
  margin-top: 1.5rem;
}
nav,
.panel,
select {
  background: var(--color-background-secondary);
  border: 1px solid var(--color-border);
  border-radius: 1rem;
}
nav {
  padding: 1rem;
}
nav section + section {
  margin-top: 1rem;
  padding-top: 0.85rem;
  border-top: 1px solid var(--color-border);
}
nav h3 {
  font-size: 0.74rem;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--p-text-muted-color);
  padding: 0.3rem 0.75rem 0.6rem;
}
nav a,
h2,
.toolbar,
.empty a {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
nav a {
  padding: 0.75rem;
  color: var(--p-text-color);
  border-radius: 0.55rem;
  font-size: 0.94rem;
  text-decoration: none;
}
nav a:hover {
  background: var(--color-background-inset);
}
nav a.selected {
  background: color-mix(in srgb, var(--color-primary) 13%, transparent);
  color: var(--color-primary);
  font-weight: 700;
}
nav :deep(.p-badge) {
  margin-left: auto;
}
.toolbar {
  justify-content: space-between;
  flex-wrap: wrap;
  border-bottom: 1px solid var(--color-border);
  padding: 1.25rem 1.5rem;
}
h2 {
  font-size: 1.35rem;
}
h2 i {
  font-size: 1.3rem;
  color: var(--color-primary);
}
.results {
  padding: 1.25rem;
  overflow: auto;
}
.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: clamp(3rem, 10vh, 7rem) 0;
}
.empty h3 {
  font-size: 1.3rem;
}
.empty p {
  max-width: 25rem;
}
.empty a {
  margin-top: 1.5rem;
  font-weight: 600;
  color: var(--p-purple-300);
}
.symbol {
  position: relative;
  display: grid;
  place-items: center;
  border-radius: 50%;
  width: 5rem;
  height: 5rem;
  margin-bottom: 1.5rem;
  background: color-mix(in srgb, var(--color-primary) 10%, transparent);
  color: var(--color-primary);
}
.symbol i:first-child {
  font-size: 2.5rem;
}
.symbol i:last-child {
  position: absolute;
  bottom: 0;
  right: 0;
  background: var(--color-background-secondary);
  border-radius: 50%;
  padding: 0.2rem;
  font-size: 1.35rem;
}
select {
  display: none;
}
@media (width < 768px) {
  .empty {
    padding: 1rem 0;
  }
  .layout {
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
  }
  nav {
    display: none;
  }
  select {
    display: block;
    padding: 0.85rem;
    color: inherit;
    width: 100%;
  }
  .toolbar {
    padding: 1rem;
  }
}
</style>
