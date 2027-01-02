<template>
  <header id="top-bar">
    <div class="top-bar-inner">
      <div class="brand-and-nav">
        <RouterLink to="/" class="brand-link" :aria-label="locale === 'pt-BR' ? 'Arcadia NZB — Início' : 'Arcadia NZB Home'">
          <svg class="brand-mark" viewBox="0 0 32 32" fill="none" aria-hidden="true">
            <path d="M16 3L2 28h7.2L16 15.4 22.8 28H30L16 3Z" fill="currentColor" />
            <path d="M12.6 22.5h6.8L16 16.2l-3.4 6.3Z" fill="currentColor" opacity="0.45" />
          </svg>
          <span class="brand-word">Arcadia</span>
          <span class="brand-suffix">NZB</span>
        </RouterLink>

        <span class="brand-divider hidden md:inline-block" aria-hidden="true" />

        <MenuBar class="hidden md:flex" />
      </div>

      <div class="right-controls">
        <form class="top-search hidden md:flex" @submit.prevent="submitSearch">
          <i class="pi pi-search top-search-icon" aria-hidden="true" />
          <input
            v-model="searchQuery"
            type="search"
            class="top-search-input"
            :placeholder="locale === 'pt-BR' ? 'Buscar anime...' : 'Search anime...'"
            :aria-label="locale === 'pt-BR' ? 'Buscar anime' : 'Search anime'"
          />
        </form>

        <NavMenu />
      </div>
    </div>
  </header>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import MenuBar from './MenuBar.vue'
import NavMenu from './nav_menu/NavMenu.vue'

const { locale } = useI18n()
const router = useRouter()
const route = useRoute()
const searchQuery = ref('')

function submitSearch() {
  const q = searchQuery.value.trim()
  const targetPath = route.path === '/nzb' ? '/nzb' : '/anime'
  router.push({ path: targetPath, query: q ? { q } : {} })
}
</script>

<style scoped>
#top-bar {
  width: 100%;
  background-color: var(--color-header);
  border-bottom: 1px solid var(--color-border);
  margin-bottom: 1.5rem;
}

.top-bar-inner {
  width: 95%;
  max-width: 1480px;
  margin: 0 auto;
  min-height: 4rem;
  padding: 0.5rem 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

@media (width >= 1200px) {
  .top-bar-inner {
    width: 90%;
  }
}

.brand-and-nav {
  display: flex;
  align-items: center;
  gap: 1.5rem;
  min-width: 0;
}

.brand-link {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  text-decoration: none;
  flex-shrink: 0;
}

.brand-mark {
  width: 1.75rem;
  height: 1.75rem;
  color: var(--color-primary);
}

.brand-word {
  color: var(--p-text-color);
  font-size: 1.25rem;
  font-weight: 700;
  letter-spacing: -0.02em;
}

.brand-suffix {
  color: var(--color-secondary);
  font-size: 1.25rem;
  font-weight: 700;
  letter-spacing: -0.01em;
}

.brand-divider {
  width: 1px;
  height: 1.35rem;
  background-color: var(--color-border);
}

.right-controls {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.top-search {
  align-items: center;
  gap: 0.5rem;
  background-color: var(--color-background-secondary);
  border: 1px solid var(--color-border);
  border-radius: 0.6rem;
  padding: 0.42rem 0.85rem;
  width: 16rem;
}

.top-search:focus-within {
  border-color: var(--color-primary);
}

.top-search-icon {
  color: var(--p-text-muted-color);
  font-size: 0.875rem;
}

.top-search-input {
  width: 100%;
  border: 0;
  outline: none;
  background: transparent;
  color: var(--p-text-color);
  font-size: 0.875rem;
}

.top-search-input::placeholder {
  color: var(--p-text-muted-color);
}
</style>
