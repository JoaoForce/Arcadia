<template>
  <div class="user-sidebar-stack flex flex-column gap-3">
    <div class="profile-avatar-card">
      <img v-if="user.avatar && user.avatar.trim()" :src="user.avatar" :alt="user.username" class="profile-avatar-img" />
      <div v-else class="profile-avatar-placeholder" aria-hidden="true">
        <svg viewBox="0 0 64 64" fill="none">
          <circle cx="32" cy="32" r="30" fill="currentColor" opacity="0.18" />
          <path d="M16 25L20 12l9.5 7.5h5L44 12l4 13c2.5 3.6 3.5 7.5 3.5 11.5C51.5 46 43 52 32 52S12.5 46 12.5 36.5c0-4 1-7.9 3.5-11.5Z" fill="currentColor" />
          <ellipse cx="25" cy="34.5" rx="3" ry="2.4" class="cat-eye" />
          <ellipse cx="39" cy="34.5" rx="3" ry="2.4" class="cat-eye" />
        </svg>
      </div>
      <div class="avatar-card-caption">
        <span class="class-pill">{{ user.class_name }}</span>
      </div>
    </div>

    <section class="sidebar-stat-card">
      <h2 class="sidebar-mint-title">{{ t('community.statistics') }}</h2>
      <dl class="stat-dl">
        <div v-for="row in statistics" :key="row.label" class="stat-row">
          <dt class="stat-dt">{{ row.label }}</dt>
          <dd class="stat-dd">
            <span v-if="row.tooltip" v-tooltip.top="row.tooltip">{{ row.text }}</span>
            <template v-else>{{ row.text }}</template>
            <RouterLink v-if="row.link" :to="row.link" class="ml-1 stat-list-link">
              <i v-tooltip.top="t('general.see_the_list')" class="pi pi-arrow-up-right" />
            </RouterLink>
          </dd>
        </div>
      </dl>
    </section>

    <section class="sidebar-stat-card">
      <h2 class="sidebar-mint-title">{{ t('community.community') }}</h2>
      <dl class="stat-dl">
        <div v-for="row in communityStatistics" :key="row.label" class="stat-row">
          <dt class="stat-dt">{{ row.label }}</dt>
          <dd class="stat-dd">
            {{ row.text }}
            <RouterLink v-if="row.link" :to="row.link" class="ml-1 stat-list-link">
              <i v-tooltip.top="t('general.see_the_list')" class="pi pi-arrow-up-right" />
            </RouterLink>
          </dd>
        </div>
      </dl>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { formatBp, formatDate, formatNumber, timeAgo } from '@/services/helpers'
import { DisplayableUserStats, HideableUserList, type PublicUser, type User } from '@/services/api-schema'
import { useUserStatLabel } from '@/composables/useUserStatLabel'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { useUserStore } from '@/stores/user'

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
const userStore = useUserStore()
const userStatLabel = useUserStatLabel()

const props = defineProps<{
  user: User | PublicUser
  nzbUploadCount?: number
  nzbGrabCount?: number
}>()

interface UserStatisticRow {
  label: string
  text: string
  tooltip?: string
  link?: string
}

const shouldStatBeDisplayed = (stat: DisplayableUserStats) => publicArcadiaSettings.displayable_user_stats.includes(stat)

const amountRow = (stat: DisplayableUserStats, amount: number | null | undefined, format: (amount: number) => string = formatNumber) =>
  shouldStatBeDisplayed(stat) && amount != null ? { label: userStatLabel(stat), text: format(amount) } : null

const dateRow = (stat: DisplayableUserStats, date: string | null | undefined) =>
  shouldStatBeDisplayed(stat) && date != null ? { label: userStatLabel(stat), text: timeAgo(date, locale.value), tooltip: formatDate(date) } : null

const canSeeList = (list: HideableUserList) =>
  userStore.id === props.user.id ||
  userStore.permissions.includes('see_paranoia_hidden_user_info') ||
  !('paranoia_hidden_lists' in props.user) ||
  !props.user.paranoia_hidden_lists.includes(list)

const listRow = (stat: DisplayableUserStats, amount: number | null | undefined, list: HideableUserList, link: string): UserStatisticRow | null => {
  const row = amountRow(stat, amount)
  if (row === null || !canSeeList(list)) {
    return row
  }
  return { ...row, link }
}

const displayedRows = (rows: (UserStatisticRow | null)[]) => rows.filter((row) => row !== null)

const statistics = computed(() => {
  const user = props.user
  const isSelf = userStore.id === user.id
  return displayedRows([
    dateRow(DisplayableUserStats.JoinedAt, user.created_at),
    dateRow(DisplayableUserStats.LastSeen, user.last_seen),
    { label: t('user.class'), text: user.class_name },
    {
      label: pt.value ? 'Releases NZB' : 'NZB Releases',
      text: formatNumber(props.nzbUploadCount ?? 0),
      link: isSelf ? '/nzb/history' : '/nzb',
    },
    isSelf && props.nzbGrabCount !== undefined
      ? {
          label: pt.value ? 'Downloads NZB' : 'NZB Downloads',
          text: formatNumber(props.nzbGrabCount),
          link: '/nzb/history',
        }
      : null,
    amountRow(DisplayableUserStats.BonusPoints, user.bonus_points, (amount) => formatBp(amount, publicArcadiaSettings.bonus_points_decimal_places)),
    amountRow(DisplayableUserStats.CurrentStreak, 'current_streak' in user ? user.current_streak : null),
    amountRow(DisplayableUserStats.HighestStreak, 'highest_streak' in user ? user.highest_streak : null),
  ])
})

const communityStatistics = computed(() => {
  const user = props.user
  return displayedRows([
    amountRow(DisplayableUserStats.TitleGroups, user.title_groups),
    amountRow(DisplayableUserStats.EditionGroups, user.edition_groups),
    amountRow(DisplayableUserStats.ForumThreads, user.forum_threads),
    listRow(DisplayableUserStats.ForumPosts, user.forum_posts, HideableUserList.ForumPosts, `/forum/posts?created_by_id=${user.id}`),
    amountRow(DisplayableUserStats.CollagesStarted, user.collages_started),
    listRow(
      DisplayableUserStats.TitleGroupComments,
      user.title_group_comments,
      HideableUserList.TitleGroupComments,
      `/title-group-comments?created_by_id=${user.id}`,
    ),
    listRow(DisplayableUserStats.TitleGroupRatings, user.title_group_ratings, HideableUserList.TitleGroupRatings, `/user/${user.id}/title-group-ratings`),
    listRow(DisplayableUserStats.RequestComments, user.request_comments, HideableUserList.RequestComments, `/request-comments?created_by_id=${user.id}`),
    amountRow(DisplayableUserStats.RequestsVoted, user.requests_voted),
    amountRow(DisplayableUserStats.RequestsFilled, user.requests_filled),
    amountRow(DisplayableUserStats.Invited, user.invited),
    amountRow(DisplayableUserStats.Invitations, user.invitations),
  ])
})
</script>

<style scoped>
.profile-avatar-card,
.sidebar-stat-card {
  padding: 1.15rem;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.profile-avatar-img {
  width: 100%;
  aspect-ratio: 1;
  object-fit: cover;
  border-radius: 0.7rem;
  display: block;
}

.profile-avatar-placeholder {
  width: 100%;
  aspect-ratio: 1;
  border-radius: 0.7rem;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: color-mix(in srgb, var(--color-secondary) 22%, var(--color-background-secondary));
  color: var(--p-text-color);
}

.profile-avatar-placeholder svg {
  width: 68%;
  height: 68%;
}

.cat-eye {
  fill: var(--color-primary);
}

.avatar-card-caption {
  margin-top: 0.5rem;
  display: flex;
  justify-content: center;
}

.class-pill {
  display: inline-block;
  padding: 0.22rem 0.75rem;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--color-primary) 50%, transparent);
  background-color: color-mix(in srgb, var(--color-primary) 14%, transparent);
  color: var(--color-primary);
  font-size: 0.8rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.sidebar-mint-title {
  margin: 0 0 0.5rem;
  color: var(--color-primary);
  font-size: 1.1rem;
  font-weight: 700;
}

.stat-dl {
  margin: 0;
}

.stat-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.45rem 0;
  border-top: 1px solid var(--color-border);
  font-size: 0.88rem;
}

.stat-row:first-child {
  border-top: 0;
  padding-top: 0;
}

.stat-dt {
  color: var(--p-text-muted-color);
}

.stat-dd {
  margin: 0;
  color: var(--p-text-color);
  font-weight: 600;
  text-align: right;
}

.stat-list-link {
  color: var(--color-secondary);
  font-size: 0.78rem;
}
</style>
