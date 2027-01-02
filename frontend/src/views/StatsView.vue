<template>
  <div id="stats">
    <Tabs :value="currentTab" @update:value="tabChanged">
      <TabList>
        <Tab v-if="legacyTracker && details" value="torrents">{{ t('stats.torrents') }}</Tab><Tab value="nzb">Usenet / NZB</Tab>
        <Tab v-if="details" value="forum">{{ t('stats.forum') }}</Tab>
        <Tab v-if="details" value="users">{{ t('stats.users') }}</Tab>
      </TabList>
      <TabPanels>
        <TabPanel v-if="currentTab === 'torrents'" value="torrents"><TorrentStats /></TabPanel
        ><TabPanel value="nzb" v-if="currentTab === 'nzb'">
          <div v-if="stats" class="metrics">
            <article v-for="metric in metrics" :key="metric">
              <span>{{ t('indexStats.' + metric) }}</span><strong>{{
                metric === 'total_indexed_bytes' ? bytesToReadable(stats[metric]) : formatNumber(stats[metric])
              }}</strong>
            </article>
          </div>
          <p v-else-if="failed" role="alert">{{ t('communityUi.load_error') }}</p>
          <p v-else>{{ t('general.loading') }}</p>
        </TabPanel>
        <TabPanel value="forum" v-if="currentTab === 'forum'">
          <ForumStats />
        </TabPanel>
        <TabPanel value="users" v-if="currentTab === 'users'">
          <UserStats />
        </TabPanel>
      </TabPanels>
    </Tabs>
  </div>
</template>

<script setup lang="ts">
import { defineAsyncComponent, onMounted, ref, computed } from 'vue'
import Tabs from 'primevue/tabs'
import TabList from 'primevue/tablist'
import Tab from 'primevue/tab'
import TabPanels from 'primevue/tabpanels'
import TabPanel from 'primevue/tabpanel'
import { getNzbStats, type NzbStatsResponse } from '@/services/api/nzbService'
import { useUserStore } from '@/stores/user'
import { legacyTracker } from '@/services/legacy'
const TorrentStats = defineAsyncComponent(() => import('@/components/stats/TorrentStats.vue'))
const ForumStats = defineAsyncComponent(() => import('@/components/stats/ForumStats.vue'))
const UserStats = defineAsyncComponent(() => import('@/components/stats/UserStats.vue'))
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { bytesToReadable, formatNumber } from '@/services/helpers'

const { t } = useI18n()
const router = useRouter()

const stats = ref<NzbStatsResponse>()
const failed = ref(false)
const user = useUserStore()
const details = computed(() => user.permissions.includes('view_stats_details'))
const metrics = ['approved_releases', 'anime_releases', 'total_grabs', 'total_indexed_bytes', 'total_files', 'total_segments'] as const
const currentTab = computed(() => {
  const tab = router.currentRoute.value.query.tab
  return details.value && (tab === 'forum' || tab === 'users' || (tab === 'torrents' && legacyTracker)) ? tab : 'nzb'
})
const tabChanged = (tab: string | number) => router.push({ query: { tab } })
onMounted(() => {
  getNzbStats()
    .then((data) => {
      stats.value = data
    })
    .catch(() => {
      failed.value = true
    })
})
</script>

<style scoped>
.metrics {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
  gap: 1rem;
}
article {
  padding: 1.5rem;
  border: 1px solid var(--color-border);
  border-radius: 0.85rem;
  background: var(--color-background-inset);
}
strong {
  display: block;
  color: var(--color-primary);
  font-size: 1.65rem;
  margin-top: 0.5rem;
}
</style>
