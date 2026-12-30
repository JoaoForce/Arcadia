<template>
  <div class="subcat-page flex flex-column gap-3">
    <div v-if="forumSubCategory" class="subcat-header-card">
      <div>
        <nav class="forum-crumbs">
          <RouterLink to="/forum" class="crumb-link">{{ t('nav.forum') }}</RouterLink>
          <span class="crumb-sep">/</span>
          <RouterLink to="/forum" class="crumb-link">{{ forumSubCategory.category.name }}</RouterLink>
          <span class="crumb-sep">/</span>
          <span>{{ forumSubCategory.name }}</span>
        </nav>
        <h1 class="subcat-heading">{{ forumSubCategory.name }}</h1>
      </div>
      <div class="actions">
        <RouterLink
          v-if="userStore.permissions.includes('create_forum_thread') && (!forumSubCategory.new_threads_restricted || forumSubCategory.is_allowed_poster)"
          :to="`/forum/thread/new?subCategoryId=${route.params.id}`"
          class="new-thread-btn"
        >
          <i class="pi pi-plus" aria-hidden="true" />
          <span>{{ t('forum.new_thread') }}</span>
        </RouterLink>
        <RouterLink v-if="userStore.permissions.includes('edit_forum_sub_category')" :to="`/forum/sub-category/${route.params.id}/edit`">
          <i v-tooltip.top="t('forum.edit_subcategory')" class="pi pi-pen-to-square cursor-pointer" />
        </RouterLink>
        <i
          v-if="forumSubCategory.new_threads_restricted && userStore.permissions.includes('edit_forum_sub_category')"
          v-tooltip.top="t('forum.manage_allowed_posters')"
          class="pi pi-users cursor-pointer"
          @click="manageAllowedPostersDialogVisible = true"
        />
        <i v-if="togglingSubscription" class="pi pi-hourglass" />
        <i
          v-else
          v-tooltip.top="t(`general.${forumSubCategory.is_subscribed ? 'un' : ''}subscribe`)"
          :class="`pi pi-bell${forumSubCategory.is_subscribed ? '-slash' : ''} cursor-pointer`"
          @click="toggleSubscription"
        />
        <i
          v-if="userStore.permissions.includes('delete_forum_sub_category')"
          v-tooltip.top="t('forum.delete_subcategory')"
          class="pi pi-trash cursor-pointer"
          @click="deleteSubCategoryDialogVisible = true"
        />
      </div>
    </div>
    <PaginatedResults :totalPages :initialPage="page" :totalItems="forumSubCategory?.threads_amount ?? 0" :pageSize @changePage="onPageChange($event.page)">
      <DataTable
        :value="forumSubCategory?.threads ?? []"
        lazy
        :sortField="highlightedSortField"
        :sortOrder="highlightedSortOrder"
        @sort="onSort"
        tableStyle="table-layout: fixed"
      >
        <template #empty>
          <SkeletonList v-if="!forumSubCategory" :count="10" height="2.4rem" class="gap-2" />
        </template>
        <Column style="width: 3.5em">
          <template #body="slotProps">
            <div class="left-icon" v-tooltip.top="threadTooltip(slotProps.data)">
              <i
                :class="[
                  slotProps.data.locked ? 'pi pi-lock' : slotProps.data.pinned ? 'pi pi-thumbtack' : 'pi pi-align-left',
                  { unread: slotProps.data.has_new_posts },
                ]"
              />
              <i class="pi pi-sparkles" v-if="!slotProps.data.ever_opened" />
            </div>
          </template>
        </Column>
        <Column field="name" :header="t('general.name')" sortable>
          <template #body="slotProps">
            <RouterLink :to="`/forum/thread/${slotProps.data.id}`" @click="onThreadClick(slotProps.data)">
              {{ slotProps.data.name }}
            </RouterLink>
            <div class="md:hidden muted">
              <span class="white-space-nowrap"
                ><TimeAgo :date="slotProps.data.latest_post.created_at" /> {{ t('general.by') }}
                <UsernameEnriched :user="slotProps.data.latest_post.created_by"
              /></span>
              · <i class="pi pi-comment" v-tooltip.top="t('forum.posts')" /> {{ formatNumber(slotProps.data.posts_amount) }}
              <i class="pi pi-eye ml-1" v-tooltip.top="t('forum.views')" /> {{ formatNumber(slotProps.data.views_count) }}
            </div>
          </template>
        </Column>
        <Column class="desktop-only" field="created_at" :header="t('general.created_at')" sortable style="width: 10em">
          <template #body="slotProps"><TimeAgo :date="slotProps.data.created_at" /></template>
        </Column>
        <Column class="desktop-only" field="latest_post" :header="t('forum.latest_post')" sortable style="width: 19em">
          <template #body="slotProps">
            <TimeAgo :date="slotProps.data.latest_post.created_at" /> {{ t('general.by') }}
            <UsernameEnriched :user="slotProps.data.latest_post.created_by" />
          </template>
        </Column>
        <Column class="desktop-only" field="posts_amount" :header="t('forum.posts')" sortable style="width: 6em">
          <template #body="slotProps">{{ formatNumber(slotProps.data.posts_amount) }}</template>
        </Column>
        <Column class="desktop-only" field="views_count" :header="t('forum.views')" sortable style="width: 6em">
          <template #body="slotProps">{{ formatNumber(slotProps.data.views_count) }}</template>
        </Column>
      </DataTable>
    </PaginatedResults>
  </div>
  <Dialog closeOnEscape modal :header="t('forum.delete_subcategory')" v-model:visible="deleteSubCategoryDialogVisible">
    <DeleteDialog
      :message="t('forum.confirm_delete_subcategory')"
      :action="() => deleteForumSubCategory(parseInt(routeValue(route.params.id)))"
      :successMessage="t('forum.subcategory_deleted_success')"
      @deleted="onSubCategoryDeleted"
    />
  </Dialog>
  <Dialog closeOnEscape modal :header="t('forum.manage_allowed_posters')" v-model:visible="manageAllowedPostersDialogVisible">
    <ManageAllowedPostersDialog :subCategoryId="parseInt(routeValue(route.params.id))" />
  </Dialog>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { config } from '@/config'
import { useI18n } from 'vue-i18n'
import DataTable from 'primevue/datatable'
import Column from 'primevue/column'
import { formatNumber, routeValue } from '@/services/helpers'
import { RouterLink, useRouter } from 'vue-router'
import { useRoute } from 'vue-router'
import { computed, ref, watch } from 'vue'
import {
  deleteForumSubCategory,
  getForumSubCategoryThreads,
  createForumSubCategoryThreadsSubscription,
  removeForumSubCategoryThreadsSubscription,
  type ForumSubCategoryHierarchy,
  type ForumThreadHierarchy,
  ForumThreadSortDirection,
  OrderByDirection,
} from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { useUserStore } from '@/stores/user'
import { useNotificationsStore } from '@/stores/notifications'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import { Dialog } from 'primevue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import ManageAllowedPostersDialog from '@/components/forum/ManageAllowedPostersDialog.vue'
import { showToast } from '@/main'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const notificationsStore = useNotificationsStore()

const forumSubCategory = ref<null | ForumSubCategoryHierarchy>(null)
const siteName = config.site_name
const deleteSubCategoryDialogVisible = ref(false)
const manageAllowedPostersDialogVisible = ref(false)
const togglingSubscription = ref(false)

const { sortColumn, sortDirection, sortField, sortOrder, onSort } = useSortQuery(
  ['name', 'created_at', 'latest_post', 'posts_amount', 'views_count'] as const,
  null,
  OrderByDirection.Desc,
)
// without a sort picked by the user, the threads keep the staff-defined order, which is highlighted
const highlightedSortField = computed(() => sortField.value ?? forumSubCategory.value?.thread_sort_by)
const highlightedSortOrder = computed(() => {
  if (sortColumn.value) return sortOrder.value
  return forumSubCategory.value?.thread_sort_direction === ForumThreadSortDirection.Ascending ? 1 : -1
})
// the page size can only be changed through the url
const page = computed(() => parseInt(routeValue(route.query.page)) || 1)
const pageSize = computed(() => parseInt(routeValue(route.query.page_size)) || 50)
const totalPages = computed(() => Math.ceil((forumSubCategory.value?.threads_amount ?? 0) / pageSize.value))

const fetchThreads = () => {
  getForumSubCategoryThreads({
    id: parseInt(routeValue(route.params.id)),
    page: page.value,
    page_size: pageSize.value,
    order_by_column: sortColumn.value,
    order_by_direction: sortDirection.value,
  }).then((data) => {
    forumSubCategory.value = data
    document.title = `${data.name} - ${siteName}`
  })
}

const onPageChange = (newPage: number) => {
  router.push({ query: { ...route.query, page: String(newPage) } })
}

watch(() => route.query, fetchThreads, { deep: true, immediate: true })

const threadTooltip = (thread: ForumThreadHierarchy) =>
  [
    thread.pinned && t('forum.pinned'),
    thread.locked && t('forum.locked'),
    !thread.ever_opened && t('forum.new'),
    thread.has_new_posts && t('forum.unread'),
    !thread.has_new_posts && t('forum.read'),
  ]
    .filter(Boolean)
    .join(', ')

const onThreadClick = (thread: ForumThreadHierarchy) => {
  if (!thread.ever_opened && route.params.id === '1' && notificationsStore.announcements > 0) {
    notificationsStore.announcements--
  }
}

const toggleSubscription = () => {
  if (!forumSubCategory.value) return
  togglingSubscription.value = true
  const subCategoryId = parseInt(routeValue(route.params.id))
  const action = forumSubCategory.value.is_subscribed
    ? removeForumSubCategoryThreadsSubscription(subCategoryId)
    : createForumSubCategoryThreadsSubscription(subCategoryId)
  action
    .then(() => {
      forumSubCategory.value!.is_subscribed = !forumSubCategory.value!.is_subscribed
      showToast('', t(`title_group.${forumSubCategory.value!.is_subscribed ? 'subscription_successful' : 'unsubscription_successful'}`), 'success', 3000)
    })
    .finally(() => (togglingSubscription.value = false))
}

const onSubCategoryDeleted = () => {
  deleteSubCategoryDialogVisible.value = false
  router.push('/forum')
}
</script>

<style scoped>
.subcat-header-card {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: center;
  gap: 1rem;
  padding: 1.15rem 1.35rem;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}
.forum-crumbs {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.86rem;
  color: var(--p-text-muted-color);
}
.crumb-link {
  color: var(--color-secondary);
  font-weight: 600;
  text-decoration: none;
}
.subcat-heading {
  margin: 0.25rem 0 0;
  color: var(--color-primary);
  font-size: 1.55rem;
  font-weight: 700;
}
.actions {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  i {
    color: var(--p-text-color);
    margin-left: 0.25rem;
  }
}
.new-thread-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.45rem 0.95rem;
  border-radius: 0.55rem;
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-size: 0.86rem;
  font-weight: 700;
  text-decoration: none;
  i {
    color: var(--p-primary-contrast-color);
    margin: 0;
  }
}
.unread {
  color: var(--p-primary-color);
}
.left-icon {
  display: flex;
  .pi-sparkles {
    font-size: 0.95em;
    /* stylelint-disable declaration-property-value-allowed-list -- nudges the sparkles onto the icon's corner, relative to its font size */
    margin-left: -0.5em;
    margin-top: -0.4em;
    /* stylelint-enable declaration-property-value-allowed-list */
  }
}
</style>
