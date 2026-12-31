<template>
  <div class="user-badges-table">
    <Tabs :value="innerTab" @update:value="(t) => (innerTab = t as string)">
      <TabList>
        <Tab value="badges">{{ t('user_badge.user_badge', 2) }}</Tab>
        <Tab value="categories">{{ t('user_badge.user_badge_category', 2) }}</Tab>
      </TabList>
      <TabPanels>
        <TabPanel value="badges">
          <div class="actions" v-if="canCreateBadge">
            <button type="button" class="staff-create" @click="openBadgeDialog()">
              <i class="pi pi-plus" aria-hidden="true" /> {{ t('user_badge.create_user_badge') }}
            </button>
          </div>
          <StaffFilter v-model="visibleBadgesQuery" :count="badgesPage.total.value" />
          <button v-if="badgesPage.failed.value" @click="badgesPage.load()">{{ locale === 'pt-BR' ? 'Tentar novamente' : 'Retry' }}</button>
          <DataTable
            lazy
            :first="badgesPage.first.value"
            :totalRecords="badgesPage.total.value"
            @page="badgesPage.page"
            :loading="badgesPage.loading.value"
            v-bind="pageProps"
            :paginator="badgesPage.total.value > 20"
            :value="visibleBadges"
            size="small"
            :sortField="badgesSort.sortField.value === 'category' ? categoryNameOf : badgesSort.sortField.value"
            :sortOrder="badgesSort.sortOrder.value"
            @sort="(event) => badgesSort.onSort({ ...event, sortField: event.sortField === categoryNameOf ? 'category' : event.sortField })"
            tableStyle="table-layout: fixed"
          >
            <template #empty>{{ t('stats.no_data') }}</template>
            <Column :pt="{ bodyCell: { 'data-label': t('user_badge.image_url') } }" :header="t('user_badge.image_url')" style="width: 80px">
              <template #body="{ data }">
                <img v-if="data.image_url" :src="data.image_url" class="badge-thumb" :alt="data.name" />
              </template>
            </Column>
            <Column :pt="{ bodyCell: { 'data-label': t('general.name') } }" field="name" :header="t('general.name')" sortable class="badge-name">
              <template #body="{ data }">
                {{ data.name }}
                <div class="md:hidden muted">
                  {{ categoryNameOf(data) }} · {{ t(`user_badge.type_${data.badge_type}`) }}
                  <i v-if="data.is_secret" class="pi pi-eye-slash" v-tooltip.top="t('user_badge.is_secret')" />
                  <div>{{ data.description }}</div>
                </div>
              </template>
            </Column>
            <Column
              :pt="{ bodyCell: { 'data-label': t('general.description') } }"
              class="desktop-only"
              field="description"
              :header="t('general.description')"
              sortable
            />
            <Column
              :pt="{ bodyCell: { 'data-label': t('user_badge.category') } }"
              class="desktop-only"
              :header="t('user_badge.category')"
              :sortField="categoryNameOf"
              sortable
              style="width: 10em"
            >
              <template #body="{ data }">
                {{ categoryNameOf(data) }}
              </template>
            </Column>
            <Column
              :pt="{ bodyCell: { 'data-label': t('user_badge.badge_type') } }"
              class="desktop-only"
              :header="t('user_badge.badge_type')"
              field="badge_type"
              sortable
              style="width: 8em"
            >
              <template #body="{ data }">
                {{ t(`user_badge.type_${data.badge_type}`) }}
              </template>
            </Column>
            <Column
              :pt="{ bodyCell: { 'data-label': t('user_badge.is_secret') } }"
              class="desktop-only"
              :header="t('user_badge.is_secret')"
              field="is_secret"
              sortable
              style="width: 80px"
            >
              <template #body="{ data }">
                <i v-if="data.is_secret" class="pi pi-check" style="color: var(--color-success)" />
                <i v-else class="pi pi-times" style="color: var(--color-danger)" />
              </template>
            </Column>
            <Column style="width: 80px">
              <template #body="{ data }">
                <i v-if="canEditBadge" v-tooltip.top="t('general.edit')" class="action pi pi-pen-to-square cursor-pointer" @click="openBadgeDialog(data)" />
                <i
                  v-if="canDeleteBadge"
                  v-tooltip.top="t('general.delete')"
                  class="action pi pi-trash cursor-pointer ml-2"
                  style="color: var(--color-danger)"
                  @click="confirmDeleteBadge(data)"
                />
              </template>
            </Column>
          </DataTable>
        </TabPanel>

        <TabPanel value="categories">
          <div class="actions" v-if="canCreateCategory">
            <button type="button" class="staff-create" @click="openCategoryDialog()">
              <i class="pi pi-plus" aria-hidden="true" /> {{ t('user_badge.create_user_badge_category') }}
            </button>
          </div>
          <StaffFilter v-model="categoriesQuery" :count="categoriesPage.total.value" />
          <button v-if="categoriesPage.failed.value" @click="categoriesPage.load()">{{ locale === 'pt-BR' ? 'Tentar novamente' : 'Retry' }}</button>
          <DataTable
            lazy
            :first="categoriesPage.first.value"
            :totalRecords="categoriesPage.total.value"
            @page="categoriesPage.page"
            :loading="categoriesPage.loading.value"
            v-bind="pageProps"
            :paginator="categoriesPage.total.value > 20"
            :value="categories"
            size="small"
            stripedRows
            :sortField="categoriesSort.sortField.value"
            :sortOrder="categoriesSort.sortOrder.value"
            @sort="categoriesSort.onSort"
            tableStyle="table-layout: fixed"
            ><template #empty>{{ t('stats.no_data') }}</template>
            <Column :pt="{ bodyCell: { 'data-label': t('general.name') } }" field="name" :header="t('general.name')" sortable />
            <Column
              :pt="{ bodyCell: { 'data-label': t('general.created_at') } }"
              field="created_at"
              :header="t('general.created_at')"
              sortable
              style="width: 8em"
            >
              <template #body="{ data }"><TimeAgo :date="data.created_at" /></template>
            </Column>
            <Column style="width: 80px">
              <template #body="{ data }">
                <i
                  v-if="canEditCategory"
                  v-tooltip.top="t('general.edit')"
                  class="action pi pi-pen-to-square cursor-pointer"
                  @click="openCategoryDialog(data)"
                />
                <i
                  v-if="canDeleteCategory"
                  v-tooltip.top="t('general.delete')"
                  class="action pi pi-trash cursor-pointer ml-2"
                  style="color: var(--color-danger)"
                  @click="confirmDeleteCategory(data)"
                />
              </template>
            </Column>
          </DataTable>
        </TabPanel>
      </TabPanels>
    </Tabs>

    <Dialog
      closeOnEscape
      modal
      :header="badgeBeingEdited ? t('user_badge.edit_user_badge') : t('user_badge.create_user_badge')"
      v-model:visible="badgeDialogVisible"
    >
      <CreateOrEditUserBadgeDialog v-if="badgeDialogVisible" :categories="options" :initialBadge="badgeBeingEdited" @done="onBadgeSaved" />
    </Dialog>

    <Dialog
      closeOnEscape
      modal
      :header="categoryBeingEdited ? t('user_badge.edit_user_badge_category') : t('user_badge.create_user_badge_category')"
      v-model:visible="categoryDialogVisible"
    >
      <CreateOrEditUserBadgeCategoryDialog v-if="categoryDialogVisible" :initialCategory="categoryBeingEdited" @done="onCategorySaved" />
    </Dialog>

    <Dialog closeOnEscape modal :header="t('user_badge.delete_user_badge')" v-model:visible="deleteBadgeDialogVisible">
      <div class="delete-dialog">
        <p>{{ t('user_badge.confirm_delete_user_badge') }}</p>
        <Button :label="t('general.delete')" severity="danger" size="small" :loading="deletingBadge" @click="deleteBadge" />
      </div>
    </Dialog>

    <Dialog closeOnEscape modal :header="t('user_badge.delete_user_badge_category')" v-model:visible="deleteCategoryDialogVisible">
      <div class="delete-dialog">
        <p>{{ t('user_badge.confirm_delete_user_badge_category') }}</p>
        <Button :label="t('general.delete')" severity="danger" size="small" :loading="deletingCategory" @click="deleteCategory" />
      </div>
    </Dialog>
  </div>
</template>

<script setup lang="ts">
import StaffFilter from './StaffFilter.vue'
import { useStaffPage } from './useStaffPage'
import { pageProps } from './tableSearch'
import TimeAgo from '@/components/TimeAgo.vue'
import { ref, computed } from 'vue'
import { legacyTracker } from '@/services/legacy'
import { useI18n } from 'vue-i18n'
import { Column, DataTable, Dialog, Button, Tabs, TabList, Tab, TabPanels, TabPanel } from 'primevue'
import {
  listUserBadgeCategories,
  deleteUserBadge as deleteUserBadgeApi,
  deleteUserBadgeCategory as deleteUserBadgeCategoryApi,
  type UserBadge,
  type UserBadgeCategory,
  type UserBadgeListItem,
  OrderByDirection,
} from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { useUserStore } from '@/stores/user'
import { showToast } from '@/main'
import CreateOrEditUserBadgeDialog from '@/components/user/CreateOrEditUserBadgeDialog.vue'
import CreateOrEditUserBadgeCategoryDialog from '@/components/user/CreateOrEditUserBadgeCategoryDialog.vue'

const { t, locale } = useI18n()
const userStore = useUserStore()

const innerTab = ref('badges')

const badgesSort = useSortQuery(['name', 'description', 'category', 'badge_type', 'is_secret'] as const, null, OrderByDirection.Asc, 'badges_')
const categoriesSort = useSortQuery(['name', 'created_at'] as const, null, OrderByDirection.Asc, 'badge_categories_')

const badges = ref<UserBadgeListItem[]>([])
const categories = ref<UserBadgeCategory[]>([])
const options = ref<UserBadgeCategory[]>([])
const badgesPage = useStaffPage(
  'badges',
  badges,
  () => badgesSort.sortColumn.value,
  () => badgesSort.sortOrder.value === -1,
)
const categoriesPage = useStaffPage(
  'categories',
  categories,
  () => categoriesSort.sortColumn.value,
  () => categoriesSort.sortOrder.value === -1,
)
const visibleBadgesQuery = badgesPage.filter
const categoriesQuery = categoriesPage.filter

const badgeDialogVisible = ref(false)
const categoryDialogVisible = ref(false)
const badgeBeingEdited = ref<UserBadge | undefined>()
const categoryBeingEdited = ref<UserBadgeCategory | undefined>()

const deleteBadgeDialogVisible = ref(false)
const deleteCategoryDialogVisible = ref(false)
const badgeBeingDeleted = ref<UserBadge | null>(null)
const categoryBeingDeleted = ref<UserBadgeCategory | null>(null)
const deletingBadge = ref(false)
const deletingCategory = ref(false)

const isFullBadge = (b: UserBadgeListItem): b is UserBadge => 'name' in b
const visibleBadges = computed(() => badges.value.filter(isFullBadge).filter((badge) => legacyTracker || badge.badge_type !== 'torrents_uploaded'))
// the category name is not part of the badge, so its column sorts with `categoryNameOf`, which stands for `category` in the url
const categoryNameOf = (badge: UserBadge) => ('category' in badge ? String(badge.category) : '')

const canCreateBadge = computed(() => userStore.permissions.includes('create_user_badge'))
const canEditBadge = computed(() => userStore.permissions.includes('edit_user_badge'))
const canDeleteBadge = computed(() => userStore.permissions.includes('delete_user_badge'))
const canCreateCategory = computed(() => userStore.permissions.includes('create_user_badge_category'))
const canEditCategory = computed(() => userStore.permissions.includes('edit_user_badge_category'))
const canDeleteCategory = computed(() => userStore.permissions.includes('delete_user_badge_category'))

const openBadgeDialog = (badge?: UserBadge) => {
  badgeBeingEdited.value = badge
  listUserBadgeCategories()
    .then((data) => {
      options.value = data
      badgeDialogVisible.value = true
    })
    .catch(() => {})
}

const openCategoryDialog = (category?: UserBadgeCategory) => {
  categoryBeingEdited.value = category
  categoryDialogVisible.value = true
}

const onBadgeSaved = (saved: UserBadge) => {
  if (badgeBeingEdited.value) {
    const idx = badges.value.findIndex((b) => b.id === saved.id)
    if (idx !== -1) badges.value[idx] = saved
  } else {
    badges.value.push(saved)
  }
  void badgesPage.load()
  badgeDialogVisible.value = false
}

const onCategorySaved = (saved: UserBadgeCategory) => {
  if (categoryBeingEdited.value) {
    const idx = categories.value.findIndex((c) => c.id === saved.id)
    if (idx !== -1) categories.value[idx] = saved
  } else {
    categories.value.push(saved)
  }
  void categoriesPage.load()
  void badgesPage.load()
  categoryDialogVisible.value = false
}

const confirmDeleteBadge = (badge: UserBadge) => {
  badgeBeingDeleted.value = badge
  deleteBadgeDialogVisible.value = true
}
const confirmDeleteCategory = (category: UserBadgeCategory) => {
  categoryBeingDeleted.value = category
  deleteCategoryDialogVisible.value = true
}

const deleteBadge = () => {
  if (!badgeBeingDeleted.value) return
  deletingBadge.value = true
  const id = badgeBeingDeleted.value.id
  deleteUserBadgeApi(id)
    .then(() => {
      badges.value = badges.value.filter((b) => b.id !== id)
      showToast('', t('user_badge.user_badge_deleted_success'), 'success', 2000)
      void badgesPage.load()
      deleteBadgeDialogVisible.value = false
    })
    .finally(() => {
      deletingBadge.value = false
    })
}

const deleteCategory = () => {
  if (!categoryBeingDeleted.value) return
  deletingCategory.value = true
  const id = categoryBeingDeleted.value.id
  deleteUserBadgeCategoryApi(id)
    .then(() => {
      categories.value = categories.value.filter((c) => c.id !== id)
      showToast('', t('user_badge.user_badge_category_deleted_success'), 'success', 2000)
      void categoriesPage.load()
      deleteCategoryDialogVisible.value = false
    })
    .finally(() => {
      deletingCategory.value = false
    })
}
</script>

<style scoped>
/* fixed only on desktop, on mobile it takes the space of the hidden columns */
@media (width >= 768px) {
  :deep(.badge-name) {
    width: 14em;
  }
}
.user-badges-table {
  margin-top: 1rem;
}
.actions {
  color: var(--p-text-color);
  margin-bottom: 1rem;
  display: flex;
  justify-content: center;
}
.badge-thumb {
  width: 48px;
  height: 48px;
  object-fit: contain;
  border-radius: 6px;
}
.delete-dialog {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1rem;
}
</style>
