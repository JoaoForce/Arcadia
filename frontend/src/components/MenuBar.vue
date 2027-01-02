<template>
  <nav class="primary-nav" :aria-label="locale === 'pt-BR' ? 'Principal' : 'Primary'">
    <RouterLink v-for="item in navLinks" :key="item.to" :to="item.to" class="nav-link" :class="{ 'is-active': item.isActive }">
      {{ item.label }}
    </RouterLink>
  </nav>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'

const { locale } = useI18n()
const route = useRoute()

const navLinks = computed(() => {
  const pt = locale.value === 'pt-BR'
  const p = route.path
  return [
    { label: pt ? 'Início' : 'Home', to: '/', isActive: p === '/' },
    {
      label: pt ? 'Catálogo' : 'Catalog',
      to: '/anime',
      isActive:
        p === '/catalog' ||
        p === '/torrents' ||
        p.startsWith('/anime') ||
        p.startsWith('/title-group') ||
        p === '/nzb' ||
        (p.startsWith('/nzb/') && p !== '/nzb/upload'),
    },
    {
      label: pt ? 'Calendário' : 'Calendar',
      to: '/calendar',
      isActive: p.startsWith('/calendar'),
    },
    {
      label: pt ? 'Pedidos' : 'Requests',
      to: '/requests',
      isActive: p.startsWith('/requests') || p.startsWith('/torrent-request') || p === '/new-torrent-request',
    },
    {
      label: pt ? 'Fórum' : 'Forum',
      to: '/forum',
      isActive: p.startsWith('/forum'),
    },
  ]
})
</script>

<style scoped>
.primary-nav {
  align-items: center;
  gap: 1.5rem;
}

.nav-link {
  position: relative;
  padding: 0.5rem 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
  font-weight: 500;
  text-decoration: none;
  transition: color 0.15s ease;
}

.nav-link:hover,
.nav-link.is-active {
  color: var(--p-text-color);
}

.nav-link.is-active::after {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  bottom: -0.65rem;
  height: 2px;
  border-radius: 2px;
  background-color: var(--color-secondary);
}
</style>
