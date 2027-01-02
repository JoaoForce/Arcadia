<template>
  <div class="forum-overview-page flex flex-column gap-4">
    <header class="forum-hero-bar">
      <div>
        <h1 class="forum-mint-heading">{{ pt ? 'Fórum da Comunidade' : 'Community Forum' }}</h1>
        <p class="forum-subtitle">
          {{
            pt
              ? 'Anúncios oficiais, curadoria de releases NZB, recomendações de animes e automação Usenet.'
              : 'Official announcements, curated NZB releases, anime discussions, and Usenet automation.'
          }}
        </p>
      </div>
      <div class="forum-header-actions">
        <RouterLink to="/forum/search" class="forum-btn">
          <i class="pi pi-search" aria-hidden="true" />
          <span>{{ t('forum.search') }}</span>
        </RouterLink>
        <RouterLink v-if="userStore.permissions.includes('create_forum_category')" to="/forum/category/new" class="forum-btn is-mint">
          <i class="pi pi-plus" aria-hidden="true" />
          <span>{{ t('forum.create_category') }}</span>
        </RouterLink>
        <button v-if="userStore.permissions.includes('edit_forum_category')" type="button" class="forum-btn" @click="reorderCategoriesDialogVisible = true">
          <i class="pi pi-arrow-right-arrow-left" aria-hidden="true" />
          <span>{{ t('forum.reorder_categories') }}</span>
        </button>
      </div>
    </header>

    <section class="forum-card">
      <div class="forum-card-header">
        <i class="pi pi-comments" aria-hidden="true" />
        <h2 class="forum-card-title">{{ t('forum.latest_post', 2) }}</h2>
      </div>
      <div class="forum-card-body">
        <ForumSearchResults :search-results="forumOverview?.latest_posts_in_threads ?? []" :skeletonCount="forumOverview ? 0 : 4" />
      </div>
    </section>

    <div class="flex flex-column gap-3">
      <ForumCategoryOverview v-for="category in forumOverview?.forum_categories" :key="category.id" :forum-category="category" />
    </div>

    <Dialog v-model:visible="reorderCategoriesDialogVisible" closeOnEscape modal :header="t('forum.reorder_categories')">
      <ReorderForumCategoryOrSubCategoryDialog
        v-if="reorderCategoriesDialogVisible && forumOverview"
        mode="categories"
        :initial-items="forumOverview.forum_categories.map((c) => ({ id: c.id, name: c.name }))"
        @reordered="onCategoriesReordered"
      />
    </Dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import ForumCategoryOverview from '@/components/forum/ForumCategoryOverview.vue'
import ForumSearchResults from '@/components/forum/ForumSearchResults.vue'
import ReorderForumCategoryOrSubCategoryDialog from '@/components/forum/ReorderForumCategoryOrSubCategoryDialog.vue'
import { useI18n } from 'vue-i18n'
import { RouterLink, useRouter } from 'vue-router'
import { Dialog } from 'primevue'
import { getForum, type ForumOverview } from '@/services/api-schema'
import { useUserStore } from '@/stores/user'

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const userStore = useUserStore()
const router = useRouter()

const forumOverview = ref<null | ForumOverview>(null)
const reorderCategoriesDialogVisible = ref(false)

onMounted(() => {
  getForum().then((data) => {
    forumOverview.value = data
  })
})

const onCategoriesReordered = () => {
  reorderCategoriesDialogVisible.value = false
  router.go(0)
}
</script>

<style scoped>
.forum-hero-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 1rem;
}

.forum-mint-heading {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.forum-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
}

.forum-header-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.forum-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.95rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.86rem;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
}

.forum-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.forum-btn.is-mint {
  background-color: var(--color-primary);
  border-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-weight: 700;
}

.forum-card {
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  overflow: hidden;
}

.forum-card-header {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.8rem 1.15rem;
  background-color: color-mix(in srgb, var(--color-primary) 15%, var(--color-background-secondary));
  border-bottom: 1px solid var(--color-border);
  color: var(--color-primary);
}

.forum-card-title {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 700;
}

.forum-card-body {
  padding: 0.35rem 0.5rem;
}
</style>
