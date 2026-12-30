<template>
  <section class="category-card">
    <div class="category-head">
      <div class="category-title-wrap">
        <i class="pi pi-folder-open" aria-hidden="true" />
        <h2 class="category-title">{{ forumCategory.name }}</h2>
      </div>
      <div class="category-actions">
        <RouterLink
          v-if="userStore.permissions.includes('edit_forum_category')"
          v-tooltip.top="t('forum.edit_category')"
          :to="`/forum/category/${forumCategory.id}/edit`"
          class="cat-icon-btn"
        >
          <i class="pi pi-pen-to-square" />
        </RouterLink>
        <RouterLink
          v-if="userStore.permissions.includes('create_forum_sub_category')"
          v-tooltip.top="t('forum.create_sub_category')"
          :to="{ path: '/forum/sub-category/new', query: { categoryId: forumCategory.id, categoryName: forumCategory.name } }"
          class="cat-icon-btn"
        >
          <i class="pi pi-plus" />
        </RouterLink>
        <button
          v-if="userStore.permissions.includes('edit_forum_sub_category')"
          v-tooltip.top="t('forum.reorder_subcategories')"
          type="button"
          class="cat-icon-btn"
          @click="reorderSubCategoriesDialogVisible = true"
        >
          <i class="pi pi-arrow-right-arrow-left" />
        </button>
        <button
          v-if="userStore.permissions.includes('delete_forum_category')"
          v-tooltip.top="t('forum.delete_category')"
          type="button"
          class="cat-icon-btn"
          @click="deleteCategoryDialogVisible = true"
        >
          <i class="pi pi-trash" />
        </button>
      </div>
    </div>

    <div class="category-table-wrap">
      <DataTable :value="forumCategory.sub_categories" :sortField :sortOrder tableStyle="table-layout: fixed" @sort="onSort">
        <Column style="width: 34%" field="name" :header="t('general.name')" sortable>
          <template #body="slotProps">
            <RouterLink :to="'/forum/sub-category/' + slotProps.data.id" class="subcat-link">
              {{ slotProps.data.name }}
            </RouterLink>
            <div class="md:hidden muted text-xs mt-1">
              <template v-if="slotProps.data.latest_post_in_thread">
                <RouterLink :to="'/forum/thread/' + slotProps.data.latest_post_in_thread.thread_id">
                  {{ slotProps.data.latest_post_in_thread.name }}
                </RouterLink>
                ·
                <span class="white-space-nowrap">
                  <TimeAgo :date="slotProps.data.latest_post_in_thread.created_at" /> {{ t('general.by') }}
                  <RouterLink :to="'/user/' + slotProps.data.latest_post_in_thread.created_by.id">
                    {{ slotProps.data.latest_post_in_thread.created_by.username }}
                  </RouterLink>
                </span>
                ·
              </template>
              <i v-tooltip.top="t('forum.thread', 2)" class="pi pi-align-left" /> {{ formatNumber(slotProps.data.threads_amount) }}
              <i v-tooltip.top="t('forum.posts')" class="pi pi-comment ml-1" /> {{ formatNumber(slotProps.data.posts_amount) }}
            </div>
          </template>
        </Column>
        <Column class="desktop-only" field="latest_post_in_thread.name" sortField="latest_post_in_thread.created_at" :header="t('forum.latest_post')" sortable>
          <template #body="slotProps">
            <RouterLink v-if="slotProps.data.latest_post_in_thread" :to="'/forum/thread/' + slotProps.data.latest_post_in_thread.thread_id" class="latest-link">
              {{ slotProps.data.latest_post_in_thread.name }}
            </RouterLink>
            <span v-else class="opacity-60">—</span>
          </template>
        </Column>
        <Column class="desktop-only" style="width: 17rem" field="latest_post_in_thread.created_at" :header="t('general.time')">
          <template #body="slotProps">
            <span v-if="slotProps.data.latest_post_in_thread" class="text-sm opacity-80">
              <TimeAgo :date="slotProps.data.latest_post_in_thread.created_at" /> {{ t('general.by') }}
              <RouterLink :to="'/user/' + slotProps.data.latest_post_in_thread.created_by.id" class="author-link">
                {{ slotProps.data.latest_post_in_thread.created_by.username }}
              </RouterLink>
            </span>
          </template>
        </Column>
        <Column class="desktop-only" style="width: 7rem" field="threads_amount" :header="t('forum.thread', 2)" sortable>
          <template #body="slotProps">
            <span class="count-pill">{{ formatNumber(slotProps.data.threads_amount) }}</span>
          </template>
        </Column>
        <Column class="desktop-only" style="width: 7rem" field="posts_amount" :header="t('forum.posts')" sortable>
          <template #body="slotProps">
            <span class="count-pill">{{ formatNumber(slotProps.data.posts_amount) }}</span>
          </template>
        </Column>
      </DataTable>
    </div>

    <Dialog v-model:visible="deleteCategoryDialogVisible" closeOnEscape modal :header="t('forum.delete_category')">
      <DeleteDialog
        :message="t('forum.confirm_delete_category')"
        :action="() => deleteForumCategory(forumCategory.id)"
        :successMessage="t('forum.category_deleted_success')"
        @deleted="onCategoryDeleted"
      />
    </Dialog>
    <Dialog v-model:visible="deleteSubCategoryDialogVisible" closeOnEscape modal :header="t('forum.delete_subcategory')">
      <DeleteDialog
        v-if="subCategoryToDelete"
        :message="t('forum.confirm_delete_subcategory')"
        :action="() => deleteForumSubCategory(subCategoryToDelete!)"
        :successMessage="t('forum.subcategory_deleted_success')"
        @deleted="onSubCategoryDeleted"
      />
    </Dialog>
    <Dialog v-model:visible="reorderSubCategoriesDialogVisible" closeOnEscape modal :header="t('forum.reorder_subcategories')">
      <ReorderForumCategoryOrSubCategoryDialog
        v-if="reorderSubCategoriesDialogVisible"
        mode="sub-categories"
        :category-id="forumCategory.id"
        :initial-items="forumCategory.sub_categories.map((s) => ({ id: s.id, name: s.name }))"
        @reordered="onSubCategoriesReordered"
      />
    </Dialog>
  </section>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { useI18n } from 'vue-i18n'
import DataTable from 'primevue/datatable'
import Column from 'primevue/column'
import { formatNumber } from '@/services/helpers'
import { RouterLink, useRouter } from 'vue-router'
import { deleteForumCategory, deleteForumSubCategory, OrderByDirection, type ForumCategoryHierarchy } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { useUserStore } from '@/stores/user'
import { Dialog } from 'primevue'
import { ref } from 'vue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import ReorderForumCategoryOrSubCategoryDialog from './ReorderForumCategoryOrSubCategoryDialog.vue'

defineProps<{
  forumCategory: ForumCategoryHierarchy
}>()

const userStore = useUserStore()
const router = useRouter()
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['name', 'latest_post_in_thread.created_at', 'threads_amount', 'posts_amount'] as const,
  null,
  OrderByDirection.Asc,
  'sub_categories_',
)

const deleteCategoryDialogVisible = ref(false)
const deleteSubCategoryDialogVisible = ref(false)
const reorderSubCategoriesDialogVisible = ref(false)
const subCategoryToDelete = ref<number | null>(null)

const onCategoryDeleted = () => {
  deleteCategoryDialogVisible.value = false
  router.go(0)
}

const onSubCategoryDeleted = () => {
  deleteSubCategoryDialogVisible.value = false
  router.go(0)
}

const onSubCategoriesReordered = () => {
  reorderSubCategoriesDialogVisible.value = false
  router.go(0)
}
</script>

<style scoped>
.category-card {
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  overflow: hidden;
}

.category-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.15rem;
  background-color: var(--color-background-secondary);
  border-bottom: 1px solid var(--color-border);
}

.category-title-wrap {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--color-primary);
}

.category-title {
  margin: 0;
  font-size: 1.12rem;
  font-weight: 700;
}

.category-actions {
  display: flex;
  align-items: center;
  gap: 0.25rem;
}

.cat-icon-btn {
  width: 2rem;
  height: 2rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  text-decoration: none;
  cursor: pointer;
}

.cat-icon-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.category-table-wrap {
  padding: 0.35rem 0.5rem;
}

.subcat-link {
  color: var(--p-text-color);
  font-weight: 700;
  text-decoration: none;
}

.subcat-link:hover {
  color: var(--color-primary);
}

.latest-link {
  color: var(--color-secondary);
  font-weight: 600;
  text-decoration: none;
}

.latest-link:hover {
  text-decoration: underline;
}

.author-link {
  color: var(--p-text-color);
  font-weight: 600;
  text-decoration: none;
}

.count-pill {
  display: inline-block;
  min-width: 2.1rem;
  padding: 0.15rem 0.5rem;
  border-radius: 0.4rem;
  background-color: var(--color-background-secondary);
  border: 1px solid var(--color-border);
  text-align: center;
  font-size: 0.82rem;
  font-weight: 700;
}
</style>
