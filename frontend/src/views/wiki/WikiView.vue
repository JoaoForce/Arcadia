<template>
  <div class="wiki-page flex flex-column gap-3">
    <header class="wiki-hero-bar">
      <div>
        <h1 class="wiki-mint-heading">{{ pt ? 'Wiki & Documentação' : 'Wiki & Guides' }}</h1>
        <p class="wiki-subtitle">
          {{
            pt
              ? 'Guias rápidos de configuração Newznab, Prowlarr, Sonarr, SABnzbd e diretrizes da comunidade Arcadia NZB.'
              : 'Quick guides for Newznab, Prowlarr, Sonarr, SABnzbd, and Arcadia NZB community guidelines.'
          }}
        </p>
      </div>
      <div class="wiki-actions">
        <RouterLink to="/wiki/article/2" class="wiki-btn" :class="{ 'is-active': route.params.id === '2' }">
          <i class="pi pi-bolt" aria-hidden="true" />
          <span>{{ pt ? 'Guia Rápido' : 'Quick Start' }}</span>
        </RouterLink>
        <RouterLink to="/wiki/article/1" class="wiki-btn" :class="{ 'is-active': route.params.id === '1' }">
          <i class="pi pi-book" aria-hidden="true" />
          <span>{{ t('nav.rules') }}</span>
        </RouterLink>
        <RouterLink to="/wiki/search" class="wiki-btn">
          <i class="pi pi-search" aria-hidden="true" />
          <span>{{ pt ? 'Buscar' : 'Search' }}</span>
        </RouterLink>
        <RouterLink v-if="userStore.permissions.includes('create_wiki_article')" to="/wiki/create-article" class="wiki-btn is-mint">
          <i class="pi pi-plus" aria-hidden="true" />
          <span>{{ t('wiki.create_article') }}</span>
        </RouterLink>
      </div>
    </header>

    <div v-if="loading" class="my-2">
      <Skeleton height="18rem" borderRadius="14px" aria-hidden="true" />
    </div>

    <div v-else-if="notFound" class="wiki-empty-card">
      <h2 class="wiki-empty-title">{{ pt ? 'Artigo ainda não publicado' : 'Article not published yet' }}</h2>
      <p class="wiki-empty-desc">
        {{
          pt
            ? 'Este artigo da Wiki não foi encontrado. Acesse o Guia Rápido ou crie um novo artigo abaixo.'
            : 'This Wiki article was not found. Open the Quick Start guide or create a new article.'
        }}
      </p>
      <div class="flex flex-wrap gap-2 justify-content-center">
        <RouterLink to="/wiki/article/2" class="wiki-btn is-mint">{{ pt ? 'Abrir Guia Rápido' : 'Open Quick Start' }}</RouterLink>
        <RouterLink v-if="userStore.permissions.includes('create_wiki_article')" to="/wiki/create-article" class="wiki-btn">
          {{ t('wiki.create_article') }}
        </RouterLink>
      </div>
    </div>

    <div v-else-if="wikiArticle" class="wiki-layout">
      <article class="wiki-article-card">
        <div class="wiki-article-head">
          <h2 class="wiki-article-title">{{ wikiArticle.title }}</h2>
          <RouterLink v-if="userStore.permissions.includes('edit_wiki_article')" :to="`/wiki/article/${wikiArticle.id}/edit`" class="wiki-btn">
            <i class="pi pi-pen-to-square" aria-hidden="true" />
            <span>{{ t('wiki.edit_article') }}</span>
          </RouterLink>
        </div>
        <div class="wiki-article-body">
          <BBCodeRenderer :content="wikiArticle.body" />
        </div>
      </article>

      <aside class="wiki-sidebar-card">
        <div class="flex justify-content-between align-items-center mb-2">
          <h3 class="wiki-side-title m-0">{{ t('wiki.similar_articles') }}</h3>
          <button
            v-if="canLinkSimilarArticles"
            v-tooltip.top="t('wiki.link_similar_article')"
            type="button"
            class="side-icon-btn"
            @click="linkDialogVisible = true"
          >
            <i class="pi pi-plus" />
          </button>
        </div>

        <ul v-if="wikiArticle.similar_wiki_articles.length > 0" class="similar-list">
          <li v-for="similar in wikiArticle.similar_wiki_articles" :key="similar.id" class="similar-item">
            <RouterLink :to="`/wiki/article/${similar.id}`" class="similar-link">{{ similar.title }}</RouterLink>
            <i
              v-if="canLinkSimilarArticles"
              v-tooltip.top="t('wiki.unlink_similar_article')"
              class="pi pi-times-circle cursor-pointer"
              @click="confirmAction(t('wiki.unlink_similar_article'), () => unlinkArticle(similar.id))"
            />
          </li>
        </ul>
        <p v-else class="text-sm opacity-70 m-0">
          {{ pt ? 'Nenhum artigo relacionado vinculado.' : 'No linked articles.' }}
        </p>

        <hr class="side-sep" />
        <h3 class="wiki-side-title">{{ pt ? 'Atalhos Úteis' : 'Useful Shortcuts' }}</h3>
        <div class="flex flex-column gap-2">
          <RouterLink to="/nzb/integrations" class="shortcut-link">
            <i class="pi pi-link" aria-hidden="true" />
            <span>{{ pt ? 'Integrações & API Newznab' : 'Integrations & Newznab API' }}</span>
          </RouterLink>
          <RouterLink to="/anime" class="shortcut-link">
            <i class="pi pi-play-circle" aria-hidden="true" />
            <span>{{ pt ? 'Catálogo de Animes' : 'Anime Catalog' }}</span>
          </RouterLink>
          <RouterLink to="/nzb/upload" class="shortcut-link">
            <i class="pi pi-upload" aria-hidden="true" />
            <span>{{ pt ? 'Publicar NZB' : 'Upload NZB' }}</span>
          </RouterLink>
        </div>
      </aside>
    </div>

    <LinkSimilarWikiArticleDialog
      v-if="wikiArticle"
      v-model:visible="linkDialogVisible"
      :articleId="wikiArticle.id"
      :linkedArticleIds="wikiArticle.similar_wiki_articles.map((s) => s.id)"
      @linked="onArticleLinked"
    />
  </div>
</template>

<script setup lang="ts">
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import { Skeleton } from 'primevue'
import LinkSimilarWikiArticleDialog from '@/components/wiki/LinkSimilarWikiArticleDialog.vue'
import { computed, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useUserStore } from '@/stores/user'
import { useI18n } from 'vue-i18n'
import { useConfirmAction } from '@/composables/useConfirmAction'
import { getWikiArticle, unlinkSimilarWikiArticles, type WikiArticleHierarchy, type WikiSearchResult } from '@/services/api-schema'
import { showToast } from '@/main'
import { routeValue } from '@/services/helpers'

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const confirmAction = useConfirmAction()
const route = useRoute()
const userStore = useUserStore()

const wikiArticle = ref<WikiArticleHierarchy>()
const loading = ref(true)
const notFound = ref(false)
const linkDialogVisible = ref(false)

const canLinkSimilarArticles = computed(() => userStore.permissions.includes('link_similar_wiki_articles'))

const fetchWikiArticle = () => {
  loading.value = true
  notFound.value = false
  wikiArticle.value = undefined
  getWikiArticle(parseInt(routeValue(route.params.id)))
    .then((article) => {
      wikiArticle.value = article
    })
    .catch(() => {
      notFound.value = true
    })
    .finally(() => {
      loading.value = false
    })
}

const onArticleLinked = (linked: WikiSearchResult) => {
  if (!wikiArticle.value) return
  wikiArticle.value.similar_wiki_articles.push({ id: linked.id, title: linked.title })
  wikiArticle.value.similar_wiki_articles.sort((a, b) => a.title.localeCompare(b.title))
}

const unlinkArticle = (similarId: number) => {
  if (!wikiArticle.value) return
  const currentArticle = wikiArticle.value
  unlinkSimilarWikiArticles({
    wiki_article_id_1: currentArticle.id,
    wiki_article_id_2: similarId,
  }).then(() => {
    currentArticle.similar_wiki_articles = currentArticle.similar_wiki_articles.filter((s) => s.id !== similarId)
    showToast('Success', t('wiki.similar_article_unlinked'), 'success', 4000)
  })
}

watch(() => route.params.id, fetchWikiArticle, { immediate: true })
</script>

<style scoped>
.wiki-hero-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 1rem;
}

.wiki-mint-heading {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.wiki-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
}

.wiki-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.wiki-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.48rem 0.9rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.85rem;
  font-weight: 600;
  text-decoration: none;
}

.wiki-btn.is-active {
  border-color: var(--color-secondary);
  background-color: color-mix(in srgb, var(--color-secondary) 18%, var(--color-background-secondary));
}

.wiki-btn.is-mint {
  background-color: var(--color-primary);
  border-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-weight: 700;
}

.wiki-layout {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 19rem;
  gap: 1.5rem;
  align-items: start;
}

@media (width < 992px) {
  .wiki-layout {
    grid-template-columns: minmax(0, 1fr);
  }
}

.wiki-article-card,
.wiki-sidebar-card,
.wiki-empty-card {
  padding: 1.5rem;
  border-radius: 0.95rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.wiki-empty-card {
  text-align: center;
  padding: 2.5rem 1.5rem;
}

.wiki-empty-title {
  margin: 0 0 0.5rem;
  color: var(--color-primary);
  font-size: 1.35rem;
}

.wiki-empty-desc {
  margin: 0 0 1.5rem;
  color: var(--p-text-muted-color);
}

.wiki-article-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding-bottom: 1rem;
  margin-bottom: 1rem;
  border-bottom: 1px solid var(--color-border);
}

.wiki-article-title {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.5rem;
  font-weight: 800;
}

.wiki-article-body {
  line-height: 1.65;
  font-size: 0.96rem;
}

.wiki-side-title {
  margin: 0 0 0.5rem;
  color: var(--color-primary);
  font-size: 1.05rem;
  font-weight: 700;
}

.side-icon-btn {
  width: 1.9rem;
  height: 1.9rem;
  border-radius: 0.4rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  cursor: pointer;
}

.similar-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.similar-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.similar-link,
.shortcut-link {
  color: var(--color-secondary);
  font-size: 0.9rem;
  font-weight: 600;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
}

.similar-link:hover,
.shortcut-link:hover {
  color: var(--color-primary);
}

.side-sep {
  border: 0;
  border-top: 1px solid var(--color-border);
  margin: 1rem 0;
}
</style>
